//! # `canvas::snapshot` — the View > Snapshot tool on the canvas
//!
//! A drag with the tool armed lays a [`SnapshotBox`] on the document, in PDF
//! user space; a drag that starts on the box moves it, and one that starts on
//! a grip resizes it. The box lives while the tool is armed and is cleared
//! when the tool is put down. It is a pre-commit affordance: nothing is
//! authored, and the saved document never contains it.
//!
//! Trace: `snapshot-tool armed=` on arming, `snapshot-box page= llx= lly= urx=
//! ury= part=` when a drag is released, `snapshot-cleared reason=` when the box
//! goes, and the screen rect as region `canvas.snapshot` on every painted
//! frame.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/snapshot.md`.

use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, PageVec, page_pt};
use std::time::Duration;

use egui::{CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind};
use pdfcer_gui_base::handles::{Grip, GripSet, grip_at};
use pdfcer_gui_base::snapshotbox::{ANTS_GAP_ROLE, ANTS_INK_ROLE, SnapshotBox};

use crate::tool::CanvasTool;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;
use pdfcer_gui_markuptools::markup::Phase;
use pdfcer_gui_markuptools::markup::band::Preview;

/// The box's screen rect, declared to the trace.
pub const SNAPSHOT_REGION: &str = "canvas.snapshot"; // ui-text-exempt: trace region name, never displayed

/// One dash and one gap of the moving outline, in screen points.
const DASH_PT: f32 = 4.0;
/// How fast the dashes move along the outline, in screen points a second.
const MARCH_PT_PER_S: f64 = 16.0;
/// The repaint interval while a box is drawn, about 15 frames a second.
const MARCH_FRAME: Duration = Duration::from_millis(66);

const GRAB_MEMORY_KEY: &str = "pdfcer-canvas-snapshot-grab"; // ui-text-exempt: internal memory id, never displayed

/// What a drag on the tool is doing, decided once at its first frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grab {
    /// The press point in canvas space; a different one is a new drag.
    from: PagePt,
    /// `None` draws a new box; `Some` moves or resizes `original`.
    grip: Option<Grip>,
    /// The box's canvas rect when the drag began.
    original: PageRect,
}

/// Arm the snapshot tool, or put it down when it is already armed.
pub fn toggle(ctx: &egui::Context) -> CanvasTool {
    let next = if crate::tool::selected(ctx) == CanvasTool::Snapshot {
        CanvasTool::Select
    } else {
        CanvasTool::Snapshot
    };
    crate::tool::select(ctx, next);
    let armed = next == CanvasTool::Snapshot;
    // ui-text-exempt: diagnostic trace, never displayed.
    pdfcer_gui_base::diag::trace(|| format!("snapshot-tool armed={armed}"));
    next
}

/// Clear the box once the tool is no longer armed, whatever put it down.
pub fn settle(ctx: &egui::Context, doc: &mut OpenDoc) {
    if doc.snapshot.is_none() || crate::tool::selected(ctx) == CanvasTool::Snapshot {
        return;
    }
    doc.snapshot = None;
    // ui-text-exempt: diagnostic trace, never displayed.
    pdfcer_gui_base::diag::trace(|| "snapshot-cleared reason=tool".to_owned());
}

/// The rubber band to paint for one frame of a drag on the tool: `Some`
/// while it draws a new box, `None` while it moves or resizes one.
#[must_use]
pub fn band(
    ctx: &egui::Context,
    doc: &OpenDoc,
    map: &PageMapping,
    from: PagePt,
    to: PagePt,
) -> Option<Preview> {
    grab_for(ctx, doc, map, from)
        .grip
        .is_none()
        .then(|| crate::placing::band(from, to))
}

/// Apply one frame of a drag on the tool to the box; called once the frame's
/// object borrow is dropped, after [`band`] has decided the drag.
pub fn dragged(
    ctx: &egui::Context,
    doc: &mut OpenDoc,
    map: &PageMapping,
    from: PagePt,
    to: PagePt,
    phase: Phase,
) {
    let grab = grab_for(ctx, doc, map, from);
    if phase == Phase::Complete {
        ctx.data_mut(|d| d.remove::<Grab>(egui::Id::new(GRAB_MEMORY_KEY)));
    }
    let Some(grip) = grab.grip else {
        if phase == Phase::Complete {
            lay(doc, from, to, "new");
            filled(ctx, doc);
        }
        return;
    };
    let r = reshaped(grip, grab.original, to - from);
    let part = if grip == Grip::Move { "move" } else { "resize" };
    if phase == Phase::Complete {
        lay(doc, r.min, r.max, part);
        filled(ctx, doc);
    } else {
        set(doc, r.min, r.max);
    }
}

/// A settled box fills the selection with what it takes, where the mode
/// edits content; Shift or Ctrl clicks then adjust that selection only.
fn filled(ctx: &egui::Context, doc: &mut OpenDoc) {
    if crate::tool::capabilities(ctx).edit_content {
        crate::region::fill_selection(ctx, doc);
    }
}

/// The drag's [`Grab`], decided on its first frame and remembered after.
fn grab_for(ctx: &egui::Context, doc: &OpenDoc, map: &PageMapping, from: PagePt) -> Grab {
    let id = egui::Id::new(GRAB_MEMORY_KEY);
    if let Some(held) = ctx
        .data(|d| d.get_temp::<Grab>(id))
        .filter(|g| g.from == from)
    {
        return held;
    }
    let fresh = match canvas_rect(doc, doc.view.page_index) {
        Some(original) => Grab {
            from,
            grip: part_at(map.rect_to_screen(original), map.to_screen(from)),
            original,
        },
        None => Grab {
            from,
            grip: None,
            original: PageRect::from_min_size(PagePt::ZERO, PageVec::ZERO),
        },
    };
    ctx.data_mut(|d| d.insert_temp(id, fresh));
    fresh
}

/// The pointer over the box: a grip's resize cursor, a move cursor over the
/// body, `Grabbing` while a move is held; `None` leaves the tool's crosshair.
#[must_use]
pub fn cursor(
    ctx: &egui::Context,
    doc: &OpenDoc,
    map: &PageMapping,
    tool: CanvasTool,
) -> Option<egui::CursorIcon> {
    if tool != CanvasTool::Snapshot {
        return None;
    }
    if let Some(held) = ctx.data(|d| d.get_temp::<Grab>(egui::Id::new(GRAB_MEMORY_KEY))) {
        return held.grip.map(|g| match g {
            Grip::Move => egui::CursorIcon::Grabbing,
            other => other.cursor(),
        });
    }
    let pointer = ctx.pointer_latest_pos()?;
    let screen = screen_rect(doc, doc.view.page_index, map)?;
    part_at(screen, pointer).map(Grip::cursor)
}

/// Which part of a box at `screen` a press at `pointer` takes hold of.
fn part_at(screen: Rect, pointer: Pos2) -> Option<Grip> {
    grip_at(screen, pointer, GripSet::scale_only())
}

/// `original` with the edges `grip` holds moved by `delta`, all in canvas
/// space; a resize past the opposite edge flips rather than inverts.
fn reshaped(grip: Grip, original: PageRect, delta: PageVec) -> PageRect {
    if grip == Grip::Move {
        return original.translate(delta);
    }
    let (mut min, mut max) = (original.min, original.max);
    if matches!(grip, Grip::NorthWest | Grip::North | Grip::NorthEast) {
        min.y += delta.y;
    }
    if matches!(grip, Grip::SouthWest | Grip::South | Grip::SouthEast) {
        max.y += delta.y;
    }
    if matches!(grip, Grip::NorthWest | Grip::West | Grip::SouthWest) {
        min.x += delta.x;
    }
    if matches!(grip, Grip::NorthEast | Grip::East | Grip::SouthEast) {
        max.x += delta.x;
    }
    PageRect::from_two_pos(min, max)
}

/// The box with canvas corners `a`, `b` on the current page, if big enough.
fn boxed(doc: &OpenDoc, a: PagePt, b: PagePt) -> Option<SnapshotBox> {
    let page = doc.current_page()?;
    let (a, b) = pdfcer_gui_markuptools::markup::band::endpoints(a, b, page)?;
    SnapshotBox::from_corners(doc.view.page_index, a, b)
}

/// Follow the pointer mid-drag; a box too small to keep leaves the last one.
fn set(doc: &mut OpenDoc, a: PagePt, b: PagePt) {
    if let Some(next) = boxed(doc, a, b) {
        doc.snapshot = Some(next);
    }
}

/// Settle the box at the drag's release, and trace where it landed.
fn lay(doc: &mut OpenDoc, a: PagePt, b: PagePt, part: &'static str) {
    set(doc, a, b);
    if let Some(laid) = doc.snapshot {
        // ui-text-exempt: diagnostic trace, never displayed.
        pdfcer_gui_base::diag::trace(|| {
            format!("snapshot-box {} part={part}", laid.trace_fields())
        });
    }
}

/// The box's canvas rect on `page_index`; `None` when it is on another page.
fn canvas_rect(doc: &OpenDoc, page_index: usize) -> Option<PageRect> {
    let laid = doc.snapshot.filter(|s| s.page == page_index)?;
    let page = doc.pages.get(page_index)?;
    let r = laid.rect;
    // ui-text-exempt: a clippy lint name, never displayed
    let corner = |x: f64, y: f64| viewer::pdf_space_to_canvas(page_pt(x, y), page);
    Some(PageRect::from_two_pos(
        corner(r.llx, r.lly)?,
        corner(r.urx, r.ury)?,
    ))
}

/// Whether `at` is inside the box drawn on `page_index`.
#[must_use]
pub fn under(doc: &OpenDoc, page_index: usize, map: &PageMapping, at: Option<Pos2>) -> bool {
    at.is_some_and(|p| screen_rect(doc, page_index, map).is_some_and(|r| r.contains(p)))
}

/// The box's screen rect on `page_index` through `map`; `None` when the box is
/// on another page or the page cannot be mapped.
#[must_use]
pub fn screen_rect(doc: &OpenDoc, page_index: usize, map: &PageMapping) -> Option<Rect> {
    canvas_rect(doc, page_index).map(|r| map.frame(r))
}

/// Paint the box on the page being drawn as a marching outline with grips,
/// declare where it landed, and ask for the next frame of the march.
pub fn paint(painter: &Painter, doc: &OpenDoc, page_index: usize, map: &PageMapping) {
    let Some(screen) = screen_rect(doc, page_index, map) else {
        return;
    };
    let ctx = painter.ctx();
    let roles = egui_shell::theme::Overlays::of(ctx);
    let visuals = ctx.global_style().visuals.clone();
    let ink = roles
        .get(ANTS_INK_ROLE)
        .unwrap_or_else(|| egui_shell::theme::Theme::canvas_selection_ink(ctx));
    let gap = roles.get(ANTS_GAP_ROLE).unwrap_or(visuals.extreme_bg_color);
    painter.rect_stroke(
        screen,
        CornerRadius::ZERO,
        Stroke::new(1.0, gap),
        StrokeKind::Middle,
    );
    let ring = [
        screen.left_top(),
        screen.right_top(),
        screen.right_bottom(),
        screen.left_bottom(),
        screen.left_top(),
    ];
    let offset = ants_offset(ctx.input(|i| i.time));
    painter.extend(pdfcer_gui_foundation::farlines::dashes(
        &ring,
        painter.clip_rect(),
        Stroke::new(1.0, ink),
        (DASH_PT, DASH_PT),
        offset,
    ));
    crate::overlay::draw_grips(painter, &visuals, screen, GripSet::scale_only());
    pdfcer_gui_base::diag::ui_rect(SNAPSHOT_REGION, screen);
    ctx.request_repaint_after(MARCH_FRAME);
}

/// How far along one dash-and-gap period the dashes have moved at `time`
/// seconds, in screen points.
#[allow(clippy::cast_possible_truncation)] // ui-text-exempt: a clippy lint name, never displayed
fn ants_offset(time: f64) -> f32 {
    (time * MARCH_PT_PER_S).rem_euclid(f64::from(2.0 * DASH_PT)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r() -> PageRect {
        PageRect::from_min_max(PagePt::new(100.0, 100.0), PagePt::new(300.0, 200.0))
    }

    #[test]
    fn a_press_inside_moves_and_one_outside_draws_a_new_box() {
        assert_eq!(
            part_at(r().narrowed(), egui::Pos2::new(200.0, 150.0)),
            Some(Grip::Move)
        );
        assert_eq!(part_at(r().narrowed(), egui::Pos2::new(500.0, 500.0)), None);
        assert_eq!(
            part_at(r().narrowed(), egui::Pos2::new(300.0, 200.0)),
            Some(Grip::SouthEast)
        );
    }

    #[test]
    fn a_move_keeps_the_size_and_a_side_grip_moves_one_edge() {
        let d = PageVec::new(10.0, 20.0);
        assert_eq!(reshaped(Grip::Move, r(), d), r().translate(d));
        let east = reshaped(Grip::East, r(), d);
        assert_eq!((east.min, east.max), (r().min, PagePt::new(310.0, 200.0)));
        let north = reshaped(Grip::North, r(), d);
        assert_eq!((north.min, north.max), (PagePt::new(100.0, 120.0), r().max));
    }

    #[test]
    fn the_dashes_advance_and_wrap_within_one_period() {
        assert!(ants_offset(0.0).abs() < f32::EPSILON);
        assert!((ants_offset(0.125) - 2.0).abs() < 1e-4);
        assert!(ants_offset(0.5).abs() < 1e-4);
        assert!((0.0..8.0).contains(&ants_offset(1234.567)));
    }

    #[test]
    fn a_corner_dragged_past_its_opposite_flips_the_box() {
        let flipped = reshaped(Grip::SouthEast, r(), PageVec::new(-300.0, 0.0));
        assert_eq!(flipped.min, PagePt::new(0.0, 100.0));
        assert_eq!(flipped.max, PagePt::new(100.0, 200.0));
    }
}
