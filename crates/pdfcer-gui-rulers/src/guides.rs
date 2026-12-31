//! # `guides` — draggable alignment lines, whose home is a page and whose life is a file
//!
//! The third of `RIBBON_IA.md` §5.2's *"Rulers · Grid · Guides"*, and the one
//! with a condition on it: a guide must be **draggable**, and it must
//! **survive a reopen**, which takes a per-document store. This header answers
//! both, plus the two questions they imply: *what does a guide belong to*, and
//! *where does it live on disk*.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-rulers/guides.md`.

use egui::{Color32, Context, Id, Pos2, Rect, Sense, Stroke, Ui};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::guidemodel::{Guide, GuideAxis};
use pdfcer_gui_base::opendoc::OpenDoc;

use crate::rulers::Gutters;

/// The alpha, out of 255, of a placed guide.
pub const GUIDE_ALPHA: u8 = 170;

/// The alpha of a guide preview that would be **discarded** on release.
pub const DISCARD_ALPHA: u8 = 60;

/// The guide inks, the theme's canvas selection ink at [`GUIDE_ALPHA`] and
/// [`DISCARD_ALPHA`]; the canvas owns the alpha arithmetic.
#[derive(Debug, Clone, Copy)]
pub struct Ink {
    /// A placed guide, or a preview that will land.
    pub guide: Color32,
    /// A preview that would be discarded on release.
    pub discard: Color32,
}

/// What the frame drew, as a drag in flight resolves against it.
#[derive(Clone, Copy)]
pub struct Hover<'a> {
    /// The scroll viewport, in screen coordinates: the region a pointer must
    /// be inside to count as over the canvas, and the extent of a preview.
    pub viewport: Rect,
    /// The page under a screen point and its map.
    pub page_at: &'a dyn Fn(Pos2) -> Option<(usize, PageMapping)>,
}

/// `egui::Memory` key for the in-flight guide drag.
const DRAG_KEY: &str = "pdfcer-canvas-guide-drag"; // ui-text-exempt: internal memory id, never displayed

/// `egui::Id` base for the guides' catch bands.
const BAND_KEY: &str = "pdfcer-canvas-guide-band"; // ui-text-exempt: internal widget id, never displayed

// ---------------------------------------------------------------------------
// The drag
// ---------------------------------------------------------------------------

/// A guide drag in flight.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    /// Which way the line being dragged runs.
    axis: GuideAxis,
    /// The guide being moved, as `(page, index into the collection)`, or
    /// `None` when one is being created from a ruler.
    ///
    /// The index is the identity — see [`Guides::on_page`] — and the page
    /// rides with it so a move that lands on a *different* page can remove the
    /// old entry and add the new one without searching for it.
    moving: Option<(usize, usize)>,
    /// From the press to the guide's line across its axis, screen points, so
    /// the guide moves by the pointer's travel. Zero for a new guide, which
    /// is placed at the pointer.
    grab: f32,
}

impl Drag {
    /// Where the dragged line passes when the pointer is at `p`.
    fn line_at(self, p: Pos2) -> Pos2 {
        match self.axis {
            GuideAxis::Horizontal => Pos2::new(p.x, p.y + self.grab),
            GuideAxis::Vertical => Pos2::new(p.x + self.grab, p.y),
        }
    }

    /// The guide this drag leaves on `page` when the pointer is at `p`.
    fn guide_at(self, page: usize, map: PageMapping, p: Pos2) -> Guide {
        Guide {
            page,
            axis: self.axis,
            at: self.axis.of(map.to_page(self.line_at(p))),
        }
    }
}

/// Plant a drag in flight, for tests in sibling modules.
#[cfg(any(test, feature = "test-hooks"))]
pub fn plant_drag_for_test(ctx: &Context) {
    store(
        ctx,
        Some(Drag {
            axis: GuideAxis::Horizontal,
            moving: None,
            grab: 0.0,
        }),
    );
}

/// Read the in-flight guide drag.
fn load(ctx: &Context) -> Option<Drag> {
    ctx.data(|d| d.get_temp::<Drag>(Id::new(DRAG_KEY)))
}

/// Write the in-flight guide drag, or clear it.
fn store(ctx: &Context, drag: Option<Drag>) {
    let id = Id::new(DRAG_KEY);
    ctx.data_mut(|d| match drag {
        Some(drag) => {
            d.insert_temp(id, drag);
        }
        None => d.remove::<Drag>(id),
    });
}

/// **Abandon a guide drag in flight.** Returns whether there was one.
pub fn cancel_drag(ctx: &Context) -> bool {
    if load(ctx).is_none() {
        return false;
    }
    store(ctx, None);
    true
}

/// Where the pointer is, and which page it is over — the two facts every
/// resolution needs.
fn pointer_page(ctx: &Context, geometry: Hover<'_>) -> Option<(usize, PageMapping, Pos2)> {
    let p = ctx.pointer_latest_pos()?;
    if !geometry.viewport.contains(p) {
        return None;
    }
    let (page, map) = (geometry.page_at)(p)?;
    Some((page, map, p))
}

/// Finish an in-flight drag, if the pointer has come up.
fn release(ctx: &Context, doc: &OpenDoc, geometry: Hover<'_>, actions: &mut Vec<Action>) {
    let Some(drag) = load(ctx) else {
        return;
    };
    if !ctx.input(|i| i.pointer.any_released()) {
        return;
    }
    store(ctx, None);

    let landed = pointer_page(ctx, geometry);
    let mut next = doc.guides.clone();
    match (drag.moving, landed) {
        // A new guide, dropped on a page.
        (None, Some((page, map, p))) => {
            next.add(drag.guide_at(page, map, p));
        }
        // An existing guide, dropped on a page — possibly a different one.
        (Some((_, index)), Some((page, map, p))) => {
            next.replace(index, drag.guide_at(page, map, p));
        }
        // An existing guide, dropped anywhere that is not a page.
        (Some((_, index)), None) => next.remove(index),
        // A new guide that never reached a page. Nothing to do, and
        // deliberately no action: raising one would rewrite `guides.txt` for a
        // gesture that changed nothing.
        (None, None) => return,
    }
    if next != doc.guides {
        actions.push(Action::SetGuides(next));
    }
}

/// The ruler gutters' half of the gesture: **drag out of a ruler to create a
/// guide.**
pub fn ruler_drag(ui: &mut Ui, doc: &OpenDoc, gutters: Gutters) {
    if !doc.view.guides {
        return;
    }
    let (Some(top), Some(left)) = (gutters.top, gutters.left) else {
        return;
    };
    for (rect, axis, salt) in [
        (top, GuideAxis::Horizontal, 0u8),
        (left, GuideAxis::Vertical, 1u8),
    ] {
        let response = ui.interact(rect, Id::new((BAND_KEY, salt)), Sense::click_and_drag());
        if response.hovered() {
            ui.ctx().set_cursor_icon(cursor(axis));
        }
        if response.drag_started() {
            store(
                ui.ctx(),
                Some(Drag {
                    axis,
                    moving: None,
                    grab: 0.0,
                }),
            );
        }
    }
}

/// Draw the in-flight guide, and commit it when the pointer comes up.
pub fn settle(
    ui: &Ui,
    doc: &OpenDoc,
    geometry: Option<Hover<'_>>,
    ink: Ink,
    actions: &mut Vec<Action>,
) {
    let Some(geometry) = geometry else {
        return;
    };
    preview(ui, geometry, ink);
    release(ui.ctx(), doc, geometry, actions);
}

/// The cursor over a guide, or over the ruler that yields one.
fn across(axis: GuideAxis, p: Pos2) -> f32 {
    match axis {
        GuideAxis::Horizontal => p.y,
        GuideAxis::Vertical => p.x,
    }
}

/// The pointer shape over a guide.
fn cursor(axis: GuideAxis) -> egui::CursorIcon {
    match axis {
        GuideAxis::Horizontal => egui::CursorIcon::ResizeVertical,
        GuideAxis::Vertical => egui::CursorIcon::ResizeHorizontal,
    }
}

/// The canvas's half of the gesture: **grab a guide to move it, or
/// double-click it to remove it.**
pub fn canvas_drag(
    ui: &mut Ui,
    doc: &OpenDoc,
    pages: impl IntoIterator<Item = (usize, PageMapping)>,
    actions: &mut Vec<Action>,
) {
    if !doc.view.guides || doc.guides.is_empty() {
        return;
    }
    let mut removed: Option<usize> = None;
    for (page, map) in pages {
        for (index, guide) in doc.guides.on_page(page) {
            let response = ui.interact(
                guide.band(map),
                Id::new((BAND_KEY, page, index)),
                Sense::click_and_drag(),
            );
            if response.hovered() {
                ui.ctx().set_cursor_icon(cursor(guide.axis));
            }
            if response.double_clicked() {
                removed = Some(index);
            } else if response.drag_started() {
                // The press, not the pointer: a drag is recognised only after
                // the pointer has already travelled.
                let line = across(guide.axis, guide.segment(map)[0]);
                let grab = ui
                    .input(|i| i.pointer.press_origin())
                    .map_or(0.0, |press| line - across(guide.axis, press));
                store(
                    ui.ctx(),
                    Some(Drag {
                        axis: guide.axis,
                        moving: Some((page, index)),
                        grab,
                    }),
                );
            }
        }
    }
    // Applied after the loop: removing inside it would renumber the indices
    // the remaining iterations are keyed on, which is the same renumbering
    // hazard `canvas::moving`'s header tabulates for the delete verbs.
    if let Some(index) = removed {
        let mut next = doc.guides.clone();
        next.remove(index);
        // An in-flight drag on the guide that has just gone would resolve
        // against an index that now names a different guide. Cancelled rather
        // than remapped: a double-click is a complete gesture and there is
        // nothing left to drag.
        store(ui.ctx(), None);
        actions.push(Action::SetGuides(next));
    }
}

/// Draw the guide being dragged, if one is.
fn preview(ui: &Ui, geometry: Hover<'_>, ink: Ink) {
    let Some(drag) = load(ui.ctx()) else {
        return;
    };
    let Some(p) = ui.ctx().pointer_latest_pos() else {
        return;
    };
    let painter = ui.painter().with_clip_rect(geometry.viewport);
    match pointer_page(ui.ctx(), geometry) {
        Some((page, map, p)) => {
            let guide = drag.guide_at(page, map, p);
            painter.line_segment(guide.segment(map), Stroke::new(1.0, ink.guide));
        }
        None => {
            let stroke = Stroke::new(1.0, ink.discard);
            let vp = geometry.viewport;
            let p = drag.line_at(p);
            match drag.axis {
                GuideAxis::Horizontal => painter.hline(vp.x_range(), p.y, stroke),
                GuideAxis::Vertical => painter.vline(p.x, vp.y_range(), stroke),
            };
        }
    }
}

/// Draw every guide on every page the frame is showing.
pub fn draw(
    ui: &Ui,
    doc: &OpenDoc,
    pages: impl IntoIterator<Item = (usize, PageMapping)>,
    clip: Rect,
    ink: Color32,
) {
    if !doc.view.guides || doc.guides.is_empty() {
        return;
    }
    let stroke = Stroke::new(1.0, ink);
    let painter = ui.painter().with_clip_rect(clip);
    for (page, map) in pages {
        for (_, guide) in doc.guides.on_page(page) {
            painter.line_segment(guide.segment(map), stroke);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;
    use pdfcer_gui_base::guidemodel::{CATCH_PTS, Guides, MAX_PER_DOCUMENT};

    fn sample() -> Guides {
        let mut g = Guides::default();
        assert!(g.add(Guide {
            page: 0,
            axis: GuideAxis::Horizontal,
            at: 120.5,
        }));
        assert!(g.add(Guide {
            page: 0,
            axis: GuideAxis::Vertical,
            at: 64.0,
        }));
        assert!(g.add(Guide {
            page: 3,
            axis: GuideAxis::Horizontal,
            at: -12.25,
        }));
        g
    }

    /// **Every guide survives a round trip through the on-disk spelling**,
    /// including a negative coordinate.
    #[test]
    fn every_guide_round_trips_through_its_on_disk_spelling() {
        let guides = sample();
        assert_eq!(Guides::decode(&guides.encode()), guides);
    }

    /// Every axis has a spelling and every spelling names an axis.
    ///
    /// Both directions, so a variant added with a colliding or missing id
    /// fails here rather than becoming a guide that cannot be saved.
    #[test]
    fn every_axis_round_trips_through_its_on_disk_spelling() {
        for axis in [GuideAxis::Horizontal, GuideAxis::Vertical] {
            assert_eq!(GuideAxis::from_id(axis.id()), Some(axis));
        }
        assert_eq!(GuideAxis::from_id("x"), None);
        assert_eq!(GuideAxis::from_id(""), None);
        assert_ne!(GuideAxis::Horizontal.id(), GuideAxis::Vertical.id());
    }

    /// **A corrupt payload degrades into fewer guides, never into an
    /// error.**
    #[test]
    fn a_corrupt_payload_drops_only_the_guides_it_breaks() {
        let good = "0:h:10 1:v:20";
        let mixed = "0:h:10 nonsense 2:q:5 3:h: :: 4:v:zz 1:v:20 5:h:1:2";
        assert_eq!(Guides::decode(mixed), Guides::decode(good));
        assert!(Guides::decode("").is_empty());
        assert!(Guides::decode("   ").is_empty());
    }

    /// A non-finite coordinate is refused rather than stored.
    #[test]
    fn a_non_finite_guide_is_refused() {
        let mut g = Guides::default();
        for at in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(!g.add(Guide {
                page: 0,
                axis: GuideAxis::Horizontal,
                at,
            }));
        }
        assert!(g.is_empty());
        assert!(Guides::decode("0:h:NaN 0:v:inf").is_empty());
    }

    /// The per-document ceiling is enforced, and enforcing it does not corrupt
    /// what is already there.
    #[test]
    fn a_document_stops_accepting_guides_at_the_ceiling() {
        let mut g = Guides::default();
        for i in 0..MAX_PER_DOCUMENT {
            assert!(g.add(Guide {
                page: 0,
                axis: GuideAxis::Vertical,
                at: i as f64,
            }));
        }
        assert!(!g.add(Guide {
            page: 0,
            axis: GuideAxis::Vertical,
            at: -1.0,
        }));
        assert_eq!(g.len(), MAX_PER_DOCUMENT);
    }

    /// `on_page` selects one page's guides and reports the index the whole
    /// collection knows them by — which is what a drag names.
    #[test]
    fn on_page_reports_the_index_a_drag_names() {
        let guides = sample();
        let on_zero: Vec<_> = guides.on_page(0).collect();
        assert_eq!(on_zero.len(), 2);
        assert_eq!(on_zero[0].0, 0);
        assert_eq!(on_zero[1].0, 1);
        let on_three: Vec<_> = guides.on_page(3).collect();
        assert_eq!(on_three.len(), 1);
        assert_eq!(on_three[0].0, 2, "the index is into the whole collection");
        assert_eq!(guides.on_page(9).count(), 0);
    }

    /// **A guide is stored against a page in canvas space, so it does not
    /// move when the view does.**
    #[test]
    fn a_guide_holds_still_on_the_page_at_every_zoom() {
        let guide = Guide {
            page: 0,
            axis: GuideAxis::Horizontal,
            at: 100.0,
        };
        let extent = (612.0_f32, 792.0_f32);
        for zoom in [0.25_f32, 1.0, 4.0] {
            let rect = Rect::from_min_size(
                pos2(37.0, 11.0),
                egui::vec2(extent.0 * zoom, extent.1 * zoom),
            );
            let map = PageMapping::new(rect, extent, zoom);
            let [a, b] = guide.segment(map);
            // The line spans the page and sits 100 canvas units down it.
            assert!((a.x - rect.min.x).abs() < 0.01 && (b.x - rect.max.x).abs() < 0.01);
            let expected = rect.min.y + 100.0 * zoom;
            assert!(
                (a.y - expected).abs() < 0.01,
                "at {zoom}× the guide drew at {} rather than {expected}",
                a.y
            );
            // …and reading the screen position back gives the stored value.
            assert!((map.to_page(a).y - guide.at).abs() < 0.01);
        }
    }

    /// **The catch band is the same number of screen points wide at every
    /// zoom.**
    #[test]
    fn the_catch_band_is_the_same_width_at_every_zoom() {
        let guide = Guide {
            page: 0,
            axis: GuideAxis::Vertical,
            at: 300.0,
        };
        let extent = (612.0_f32, 792.0_f32);
        for zoom in [0.1_f32, 0.5, 1.0, 3.0, 8.0] {
            let rect =
                Rect::from_min_size(Pos2::ZERO, egui::vec2(extent.0 * zoom, extent.1 * zoom));
            let band = guide.band(PageMapping::new(rect, extent, zoom));
            assert!(
                (band.width() - CATCH_PTS * 2.0).abs() < 0.01,
                "at {zoom}× the band is {} pt wide",
                band.width()
            );
            assert!(
                (band.height() - rect.height()).abs() < 0.01,
                "the band must not run past its own page"
            );
        }
    }

    const VIEW: Rect = Rect::from_min_max(pos2(20.0, 20.0), pos2(700.0, 700.0));
    const ZOOM: f32 = 2.0;

    /// Page 0 at 200 %, its origin at (40, 30).
    fn page_map() -> PageMapping {
        let extent = (300.0, 300.0);
        PageMapping::new(
            Rect::from_min_size(pos2(40.0, 30.0), egui::vec2(600.0, 600.0)),
            extent,
            ZOOM,
        )
    }

    /// The guides a real press, drag and release from `from` to `to` leaves in
    /// a document that starts with one guide on `axis` at 100.
    fn dragged(axis: GuideAxis, from: Pos2, to: Pos2) -> Vec<Guide> {
        use pdfcer_gui_base::opendoc::fixtures::{FOUR_PAGES, open_fixture};
        let mut doc = open_fixture(FOUR_PAGES);
        doc.view.guides = true;
        assert!(doc.guides.add(Guide {
            page: 0,
            axis,
            at: 100.0
        }));
        let ctx = Context::default();
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut actions = Vec::new();
        for events in [
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(from + (to - from) * 0.5)],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(720.0, 720.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| {
                let gutters = Gutters {
                    outer: Rect::from_min_max(Pos2::ZERO, VIEW.max),
                    content: VIEW,
                    corner: None,
                    top: Some(Rect::from_min_max(pos2(20.0, 0.0), pos2(700.0, 20.0))),
                    left: Some(Rect::from_min_max(pos2(0.0, 20.0), pos2(20.0, 700.0))),
                };
                ruler_drag(ui, &doc, gutters);
                canvas_drag(ui, &doc, [(0, page_map())], &mut actions);
                let page_at = |p: Pos2| {
                    let map = page_map();
                    map.image_rect().contains(p).then_some((0, map))
                };
                let hover = Hover {
                    viewport: VIEW,
                    page_at: &page_at,
                };
                let ink = Ink {
                    guide: ui.visuals().text_color(),
                    discard: ui.visuals().text_color(),
                };
                settle(ui, &doc, Some(hover), ink, &mut actions);
            });
        }
        match actions.as_slice() {
            [Action::SetGuides(next)] => next.iter().collect(),
            other => panic!("one guide change expected, got {}", other.len()),
        }
    }

    /// **A guide moves by exactly the pointer's travel**, wherever in its
    /// catch band it was pressed.
    #[test]
    fn a_guide_moves_by_the_pointers_travel_from_an_off_centre_press() {
        for off in [-3.0_f32, 0.0, 3.0] {
            // The guide's line is at 40 + 100 × 2 across, 30 + 100 × 2 down.
            let from = pos2(240.0 + off, 300.0);
            let moved = dragged(GuideAxis::Vertical, from, from + egui::vec2(60.0, 9.0));
            assert_eq!(moved.len(), 1);
            assert!(
                (moved[0].at - 130.0).abs() < 1e-3,
                "pressed {off} pt off the line, it landed at {} rather than 130",
                moved[0].at
            );
            let from = pos2(300.0, 230.0 + off);
            let moved = dragged(GuideAxis::Horizontal, from, from + egui::vec2(9.0, 60.0));
            assert!((moved[0].at - 130.0).abs() < 1e-3, "{}", moved[0].at);
        }
    }

    /// **A guide pulled out of a ruler lands at the pointer**, whatever part of
    /// the ruler was pressed.
    #[test]
    fn a_guide_pulled_from_a_ruler_lands_at_the_pointer() {
        for pressed_at in [3.0, 17.0] {
            let made = dragged(
                GuideAxis::Vertical,
                pos2(300.0, pressed_at),
                pos2(310.0, 130.0),
            );
            assert_eq!(made.len(), 2);
            assert_eq!(made[1].axis, GuideAxis::Horizontal);
            assert!((made[1].at - 50.0).abs() < 1e-3, "{}", made[1].at);
        }
    }
}
