//! The nine line-up handles drawn around the selection on the canvas.

use egui::{
    Color32, CursorIcon, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, WidgetType,
};
use pdfcer_align::{HANDLE_HIT_RADIUS, HandleSpot, Reference, handle_box, hit_handle};

use crate::host::Host;
use crate::text;

/// Side of a drawn handle, in screen pixels.
const SIDE: f32 = 14.0;

/// Colours for the handles and ghost outlines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandleColors {
    /// Inside of a handle.
    pub fill: Color32,
    /// Outline and mark of a handle.
    pub line: Color32,
    /// Inside of the handle under the pointer.
    pub hover_fill: Color32,
    /// Outline and mark of the handle under the pointer.
    pub hover_line: Color32,
    /// Outlines previewing where objects would go.
    pub ghost: Color32,
}

impl HandleColors {
    /// Handles of inside `fill`, marked and highlighted in `accent`;
    /// `hover_line` reads on `accent`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::HandleColors;
    /// use egui::Color32;
    /// let colors = HandleColors::new(Color32::WHITE, Color32::BLUE, Color32::WHITE);
    /// assert_ne!(colors.fill, colors.hover_fill);
    /// ```
    pub const fn new(fill: Color32, accent: Color32, hover_line: Color32) -> Self {
        Self {
            fill,
            line: accent,
            hover_fill: accent,
            hover_line,
            ghost: accent,
        }
    }
}

/// A handle that was clicked, and whether Shift was down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandleClick {
    /// The handle.
    pub spot: HandleSpot,
    /// Whether Shift was held.
    pub shift: bool,
}

/// What the pointer is doing to the handles this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleOutcome {
    /// The handle under the pointer.
    pub hovered: Option<HandleSpot>,
    /// The handle clicked, if any.
    pub clicked: Option<HandleClick>,
}

/// Draws the nine handles around `selection` (screen space) and reports the
/// pointer's effect.
///
/// Call after drawing the canvas, in the same `ui`, so the handles take the
/// pointer first. Pressing or dragging a handle never reaches the canvas. Feed
/// a click to [`HandleSpot::options`]; show [`crate::handle_hint`] while one is
/// hovered. Each handle is published to `host` as `handle.<name>`. A selection
/// that is not a finite box draws nothing.
///
/// # Examples
///
/// ```
/// use pdfcer_gui_align::{HandleColors, TextHost, show_handles};
/// let ctx = egui::Context::default();
/// let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
///     let colors = HandleColors::new(ui.visuals().window_fill, ui.visuals().hyperlink_color, ui.visuals().window_fill);
///     let at = egui::Rect::from_min_size(egui::pos2(50.0, 50.0), egui::vec2(200.0, 100.0));
///     assert_eq!(show_handles(ui, &mut TextHost, at, &colors).clicked, None);
/// });
/// ```
pub fn show_handles(
    ui: &Ui,
    host: &mut dyn Host,
    selection: Rect,
    colors: &HandleColors,
) -> HandleOutcome {
    let mut outcome = HandleOutcome::default();
    let screen = to_align(selection);
    if !screen.is_valid() {
        return outcome;
    }
    let grown = handle_box(screen);
    for spot in HandleSpot::ALL {
        let at = spot.position(grown);
        let center = Pos2::new(at.x as f32, at.y as f32);
        let area = Rect::from_center_size(center, Vec2::splat(2.0 * HANDLE_HIT_RADIUS as f32));
        let id = ui.id().with(("align-handle", spot));
        let response = ui.interact(area, id, Sense::click_and_drag());
        host.published(publish_id(spot), area);
        let pointer = response.interact_pointer_pos().or(response.hover_pos());
        let over = pointer.is_some_and(|p| hit_handle(screen, point(p)) == Some(spot));
        if over {
            outcome.hovered = Some(spot);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if over && response.clicked() {
            let shift = ui.input(|i| i.modifiers.shift);
            outcome.clicked = Some(HandleClick { spot, shift });
        }
        paint(ui.painter(), center, spot, colors, over);
        response.widget_info(|| {
            let name = text::handle_hint(spot, Reference::First);
            WidgetInfo::labeled(WidgetType::Button, true, name)
        });
    }
    outcome
}

/// Draws dashed outlines (screen space) where objects would end up.
///
/// # Examples
///
/// ```
/// use pdfcer_gui_align::{HandleColors, ghost_outlines};
/// let ctx = egui::Context::default();
/// let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
///     let colors = HandleColors::new(ui.visuals().window_fill, ui.visuals().hyperlink_color, ui.visuals().window_fill);
///     let at = egui::Rect::from_min_size(egui::pos2(5.0, 5.0), egui::vec2(20.0, 10.0));
///     ghost_outlines(ui.painter(), &[at], &colors);
/// });
/// ```
pub fn ghost_outlines(painter: &Painter, boxes: &[Rect], colors: &HandleColors) {
    let stroke = Stroke::new(1.5, colors.ghost);
    for r in boxes.iter().filter(|r| r.is_finite()) {
        let Some(outline) = clipped_outline(*r, painter.clip_rect()) else {
            continue;
        };
        painter.extend(Shape::dashed_line(&outline, stroke, 4.0, 3.0));
    }
}

/// The outline of `r`, held just outside `clip` so huge boxes stay cheap to dash.
fn clipped_outline(r: Rect, clip: Rect) -> Option<[Pos2; 5]> {
    let near = clip.expand(8.0);
    if !r.intersects(near) {
        return None;
    }
    let r = r.intersect(near);
    Some([
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ])
}

fn to_align(r: Rect) -> pdfcer_align::Rect {
    let [x0, y0, x1, y1] = [r.min.x, r.min.y, r.max.x, r.max.y].map(f64::from);
    pdfcer_align::Rect::new(x0, y0, x1, y1)
}

fn point(p: Pos2) -> pdfcer_align::Point {
    pdfcer_align::Point::new(f64::from(p.x), f64::from(p.y))
}

/// A rounded square marked with a bar along each side it lines up, or a plus.
fn paint(painter: &Painter, center: Pos2, spot: HandleSpot, colors: &HandleColors, hover: bool) {
    let (fill, line) = if hover {
        (colors.hover_fill, colors.hover_line)
    } else {
        (colors.fill, colors.line)
    };
    let square = Rect::from_center_size(center, Vec2::splat(SIDE));
    let edge = Stroke::new(1.0, line);
    painter.rect(square, 3.0, fill, edge, StrokeKind::Inside);
    let bar = |from: Vec2, to: Vec2| {
        painter.line_segment([center + from, center + to], Stroke::new(2.0, line));
    };
    let (dx, dy) = direction(spot);
    let plus = (dx, dy) == (0.0, 0.0);
    if dx != 0.0 || plus {
        bar(Vec2::new(3.5 * dx, -4.0), Vec2::new(3.5 * dx, 4.0));
    }
    if dy != 0.0 || plus {
        bar(Vec2::new(-4.0, 3.5 * dy), Vec2::new(4.0, 3.5 * dy));
    }
}

fn direction(spot: HandleSpot) -> (f32, f32) {
    match spot {
        HandleSpot::TopLeft => (-1.0, -1.0),
        HandleSpot::Top => (0.0, -1.0),
        HandleSpot::TopRight => (1.0, -1.0),
        HandleSpot::Right => (1.0, 0.0),
        HandleSpot::BottomRight => (1.0, 1.0),
        HandleSpot::Bottom => (0.0, 1.0),
        HandleSpot::BottomLeft => (-1.0, 1.0),
        HandleSpot::Left => (-1.0, 0.0),
        HandleSpot::Center => (0.0, 0.0),
    }
}

fn publish_id(spot: HandleSpot) -> &'static str {
    match spot {
        HandleSpot::TopLeft => "handle.top-left",
        HandleSpot::Top => "handle.top",
        HandleSpot::TopRight => "handle.top-right",
        HandleSpot::Right => "handle.right",
        HandleSpot::BottomRight => "handle.bottom-right",
        HandleSpot::Bottom => "handle.bottom",
        HandleSpot::BottomLeft => "handle.bottom-left",
        HandleSpot::Left => "handle.left",
        HandleSpot::Center => "handle.center",
    }
}
