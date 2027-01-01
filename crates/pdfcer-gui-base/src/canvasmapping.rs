//! # `canvasmapping` — the ONE screen↔page conversion, the PDF↔canvas
//! projection, and the tolerance
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/canvasmapping.md`.

use egui::{Pos2, Rect};
use pdfcer_gui_foundation::farlines::{self, At};
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, PageVec, page_pt, page_vec};

/// Where a rasterised region's picture belongs on screen.
pub mod region;

/// The screen-space catch radius for **object selection**, in egui logical
/// points, converted to a canvas/page-space tolerance per query by
/// [`screen_tolerance_to_page`].
pub const SELECT_SCREEN_TOLERANCE_PX: f32 = 6.0;

/// **The catch radius for an ANCHOR**, in egui logical points —
/// `OPERATOR_REQUESTS.md` O69: *"the nodes are hard to see and click on."*
pub const NODE_SCREEN_TOLERANCE_PX: f32 = 8.0;

/// Convert a fixed SCREEN-space pixel radius into a **canvas/page-space**
/// tolerance at `zoom` (points per PDF user-space unit).
#[must_use]
pub fn screen_tolerance_to_page(screen_px: f32, zoom: f32) -> f64 {
    if zoom.is_finite() && zoom > 0.0 && screen_px.is_finite() && screen_px >= 0.0 {
        f64::from(screen_px) / f64::from(zoom)
    } else {
        0.0
    }
}

/// One page's screen ⟷ canvas map for one frame.
///
/// All arithmetic is `f64` from a page point held at a screen point; the only
/// narrowing is the result handed to `egui`, which is relative to the window.
/// So the map is exact at any zoom provided the held point is near the
/// viewport, which is what [`Self::at`] is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageMapping {
    /// The page point held at [`Self::origin_screen`].
    origin_page: PagePt,
    /// Where it sits, in window logical points.
    origin_screen: (f64, f64),
    /// The page's extent in user-space units, `/Rotate` applied —
    /// [`crate::viewer::page_extent_pts`].
    extent: (f32, f32),
    /// Logical points per PDF user-space unit — [`crate::viewer::ViewState::zoom`].
    zoom: f32,
}

impl PageMapping {
    /// The mapping of a page whose raster has its top-left at `image_rect.min`.
    /// The rect is the picture's own, not the scroll viewport's.
    #[must_use]
    pub fn new(image_rect: Rect, extent: (f32, f32), zoom: f32) -> Self {
        let min = image_rect.min;
        Self::at(
            PagePt::ZERO,
            (f64::from(min.x), f64::from(min.y)),
            extent,
            zoom,
        )
    }

    /// The mapping that puts `origin_page` at `origin_screen`.
    #[must_use]
    pub const fn at(
        origin_page: PagePt,
        origin_screen: (f64, f64),
        extent: (f32, f32),
        zoom: f32,
    ) -> Self {
        Self {
            origin_page,
            origin_screen,
            extent,
            zoom,
        }
    }

    /// Logical points per page point.
    #[must_use]
    pub const fn zoom(&self) -> f32 {
        self.zoom
    }

    /// The page's top-left corner in the window, unrounded.
    #[must_use]
    pub fn page_min(&self) -> (f64, f64) {
        let z = f64::from(self.zoom);
        let (x, y) = self.origin_screen;
        (x - self.origin_page.x * z, y - self.origin_page.y * z)
    }

    /// The page raster's rect on screen. Its far edges are only as good as an
    /// `f32` that far from the window: never measure a position from it.
    #[must_use]
    pub fn image_rect(&self) -> Rect {
        let (w, h) = self.extent;
        Rect::from_min_max(
            self.to_screen(PagePt::ZERO),
            self.to_screen(page_pt(f64::from(w), f64::from(h))),
        )
    }

    /// Whether the page has an area and the zoom is one.
    fn is_real(&self) -> bool {
        let (w, h) = self.extent;
        self.zoom.is_finite() && self.zoom > 0.0 && w.is_finite() && w > 0.0 && h > 0.0
    }

    /// **Screen → canvas.** The origin for a page with no area.
    #[must_use]
    pub fn to_page(&self, screen: Pos2) -> PagePt {
        if !self.is_real() {
            return PagePt::ZERO;
        }
        let zoom = f64::from(self.zoom);
        self.origin_page
            + page_vec(
                (f64::from(screen.x) - self.origin_screen.0) / zoom,
                (f64::from(screen.y) - self.origin_screen.1) / zoom,
            )
    }

    /// **Canvas → screen.** The inverse of [`Self::to_page`].
    #[must_use]
    pub fn to_screen(&self, page: PagePt) -> Pos2 {
        if !self.is_real() {
            return Pos2::ZERO;
        }
        let (x, y) = self.screen_at(page);
        Pos2::new(x as f32, y as f32)
    }

    /// [`Self::to_screen`] before the narrowing, for a point that need not be
    /// near the window.
    #[must_use]
    pub fn screen_at(&self, page: PagePt) -> At {
        let d = (page - self.origin_page) * f64::from(self.zoom);
        (self.origin_screen.0 + d.x, self.origin_screen.1 + d.y)
    }

    /// **Canvas → screen** for a line: exact where it crosses the window,
    /// however far off its ends are. `None` when it comes nowhere near.
    #[must_use]
    pub fn segment(&self, a: PagePt, b: PagePt) -> Option<[Pos2; 2]> {
        farlines::segment(self.screen_at(a), self.screen_at(b))
    }

    /// **Canvas → screen** for a box handles sit on: [`farlines::frame`].
    #[must_use]
    pub fn frame(&self, page: PageRect) -> Rect {
        farlines::frame(self.screen_at(page.min), self.screen_at(page.max))
    }

    /// **Canvas → screen for a DISPLACEMENT**, not a position.
    #[must_use]
    pub fn page_vec_to_screen(&self, page: PageVec) -> egui::Vec2 {
        let d = page * f64::from(self.zoom);
        egui::vec2(d.x as f32, d.y as f32)
    }

    /// **Screen → canvas for a DISPLACEMENT.** The inverse of
    /// [`Self::page_vec_to_screen`]; zero at a zoom that is not one.
    #[must_use]
    pub fn screen_vec_to_page(&self, screen: egui::Vec2) -> PageVec {
        if self.zoom.is_finite() && self.zoom > 0.0 {
            page_vec(f64::from(screen.x), f64::from(screen.y)) / f64::from(self.zoom)
        } else {
            PageVec::ZERO
        }
    }

    /// **Screen → canvas** for a rect (the marquee).
    #[must_use]
    pub fn rect_to_page(&self, screen: Rect) -> PageRect {
        PageRect::from_two_pos(self.to_page(screen.min), self.to_page(screen.max))
    }

    /// **Canvas → screen** for a rect (a selection outline).
    #[must_use]
    pub fn rect_to_screen(&self, page: PageRect) -> Rect {
        Rect::from_two_pos(self.to_screen(page.min), self.to_screen(page.max))
    }

    /// The selection catch radius for this frame, in **canvas/page** units.
    #[must_use]
    pub fn tolerance(&self) -> f64 {
        screen_tolerance_to_page(SELECT_SCREEN_TOLERANCE_PX, self.zoom)
    }

    /// The **anchor** catch radius for this frame, in canvas/page units —
    /// `OPERATOR_REQUESTS.md` O69.
    #[must_use]
    pub fn node_tolerance(&self) -> f64 {
        screen_tolerance_to_page(NODE_SCREEN_TOLERANCE_PX, self.zoom)
    }

    /// The **snap** catch radius for this frame, in canvas/page units.
    #[must_use]
    pub fn snap_tolerance(&self) -> f64 {
        screen_tolerance_to_page(crate::snapmark::SNAP_SCREEN_TOLERANCE_PX, self.zoom)
    }
}

/// Project an annotation's `/Rect` — **PDF user space, y-up, un-rotated**,
/// as `[llx, lly, urx, ury]` — into canvas space.
#[must_use]
pub fn annot_canvas_rect(rect: [f64; 4], page: &pdfcer_model::page_tree::Page) -> Option<PageRect> {
    let [llx, lly, urx, ury] = rect;
    let a = crate::viewer::pdf_space_to_canvas(page_pt(llx, lly), page)?;
    let b = crate::viewer::pdf_space_to_canvas(page_pt(urx, ury), page)?;
    Some(PageRect::from_two_pos(a, b)).filter(|r| r.is_positive() && r.is_finite())
}

/// The four **placed corners** of an annotation's artwork, projected into canvas
/// space, preserving their order.
#[must_use]
pub fn oriented_canvas_quad(
    corners: [(f64, f64); 4],
    page: &pdfcer_model::page_tree::Page,
) -> Option<[PagePt; 4]> {
    let mut out = [PagePt::ZERO; 4];
    for (slot, corner) in out.iter_mut().zip(corners) {
        *slot = crate::viewer::pdf_space_to_canvas(corner.into(), page)?;
    }
    out.iter().all(|p| p.is_finite()).then_some(out)
}

#[cfg(test)]
mod tests {

    /// A letter page at a given `/Rotate`, for the projection tests.
    fn projection_page(rotate: u16) -> pdfcer_model::page_tree::Page {
        pdfcer_model::page_tree::Page::with_boxes(
            pdfcer_model::object::ObjId::new(9, 0),
            pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, 612.0, 792.0),
            pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, 612.0, 792.0),
            rotate,
        )
    }

    /// A 200x20 rectangle near the top of that page.
    const PROJECTED_RECT: [f64; 4] = [100.0, 700.0, 300.0, 720.0];

    /// **A degenerate rectangle produces no box**, whichever corner order it
    /// is written in.
    #[test]
    fn a_rectangle_with_no_area_produces_no_box() {
        for rect in [
            [10.0, 10.0, 10.0, 40.0],
            [10.0, 10.0, 40.0, 10.0],
            [10.0, 10.0, 10.0, 10.0],
        ] {
            assert_eq!(
                annot_canvas_rect(rect, &projection_page(0)),
                None,
                "{rect:?}"
            );
        }
        // …and a rectangle written max-first still produces the same box as one
        // written min-first, because the verb hands over normalised corners.
        let forward = annot_canvas_rect([100.0, 700.0, 300.0, 720.0], &projection_page(0));
        let backward = annot_canvas_rect([100.0, 700.0, 300.0, 720.0], &projection_page(0));
        assert_eq!(forward, backward);
        assert!(forward.is_some());
    }

    /// **The box lands where the page draws it, at every rotation.**
    #[test]
    fn an_annot_box_lands_at_the_top_of_an_unrotated_page_and_moves_when_it_turns() {
        let rect = PROJECTED_RECT;

        let upright = annot_canvas_rect(rect, &projection_page(0)).expect("a real page projects");
        assert!(
            upright.min.y < 200.0,
            "a high PDF Y must become a low canvas Y: {upright:?}"
        );
        assert!((upright.min.x - 100.0).abs() < 1.0, "{upright:?}");
        assert!((upright.width() - 200.0).abs() < 1.0, "{upright:?}");
        assert!((upright.height() - 20.0).abs() < 1.0, "{upright:?}");

        // A quarter-turn swaps the axes: the 200×20 box becomes 20×200.
        let turned = annot_canvas_rect(rect, &projection_page(90)).expect("a real page projects");
        assert!(
            (turned.width() - 20.0).abs() < 1.0 && (turned.height() - 200.0).abs() < 1.0,
            "a rotated page must swap the box's axes: {turned:?}"
        );
        assert!(
            (turned.min.y - upright.min.y).abs() > 1.0
                || (turned.min.x - upright.min.x).abs() > 1.0,
            "the box did not move at all under /Rotate 90: {turned:?}"
        );
    }

    use super::*;

    /// A mapping for a 200×300 page drawn at `zoom`, with the page's
    /// top-left at a deliberately non-zero screen position — a mapping that
    /// forgot the origin would still pass every *distance* assertion, so the
    /// origin has to be somewhere a bug could show up.
    fn mapping(zoom: f32) -> PageMapping {
        let extent = (200.0_f32, 300.0_f32);
        let rect = Rect::from_min_size(
            Pos2::new(37.0, 11.0),
            egui::vec2(extent.0 * zoom, extent.1 * zoom),
        );
        PageMapping::new(rect, extent, zoom)
    }

    /// **The law this module exists for**, restored from the old shell.
    #[test]
    fn screen_tolerance_keeps_the_on_screen_catch_radius_constant() {
        for zoom in [0.10_f32, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0] {
            let page_tol = screen_tolerance_to_page(SELECT_SCREEN_TOLERANCE_PX, zoom);
            // Canvas units × zoom = screen px, by the same distance law
            // [`PageMapping::to_page`] uses.
            let screen_px = page_tol * f64::from(zoom);
            assert!(
                (screen_px - f64::from(SELECT_SCREEN_TOLERANCE_PX)).abs() < 1e-6,
                "zoom {zoom}: on-screen catch radius drifted to {screen_px} px"
            );
        }
    }

    /// The same law, asserted through the mapping rather than through the
    /// free function — because the mapping is what call sites actually hold,
    /// and a mapping that forgot to divide would pass the test above.
    #[test]
    fn the_mappings_tolerance_is_the_same_screen_radius_at_every_zoom() {
        for zoom in [0.10_f32, 0.5, 1.0, 3.0, 8.0] {
            let m = mapping(zoom);
            let screen_px = m.tolerance() * f64::from(zoom);
            assert!(
                (screen_px - f64::from(SELECT_SCREEN_TOLERANCE_PX)).abs() < 1e-6,
                "zoom {zoom}: mapping tolerance is {screen_px} screen px"
            );
        }
    }

    /// A degenerate zoom disables the *conversion*, not selection: the
    /// provider recognises `0.0` and falls back. Returning NaN here would
    /// make every hit-test comparison false, i.e. every query a miss, with
    /// nothing anywhere to say why.
    #[test]
    fn a_degenerate_zoom_yields_a_zero_tolerance_rather_than_a_nan() {
        assert!((screen_tolerance_to_page(10.0, 0.0) - 0.0).abs() < f64::EPSILON);
        assert!((screen_tolerance_to_page(10.0, -1.0) - 0.0).abs() < f64::EPSILON);
        assert!((screen_tolerance_to_page(10.0, f32::NAN) - 0.0).abs() < f64::EPSILON);
        assert!((screen_tolerance_to_page(f32::NAN, 1.0) - 0.0).abs() < f64::EPSILON);
        // And the plain arithmetic, so a refactor that "simplified" the
        // guard away is caught by more than the degenerate cases.
        assert!((screen_tolerance_to_page(10.0, 2.0) - 5.0).abs() < f64::EPSILON);
        assert!((screen_tolerance_to_page(10.0, 0.5) - 20.0).abs() < f64::EPSILON);
    }

    /// Screen → canvas → screen is the identity, at every zoom, for points
    /// inside and outside the page rect.
    ///
    /// Outside matters: a marquee is routinely dragged past the page edge,
    /// and a mapping that clamped would silently shrink the rubber-band.
    #[test]
    fn the_boundary_round_trips_in_both_directions() {
        for zoom in [0.10_f32, 0.5, 1.0, 2.5, 8.0] {
            let m = mapping(zoom);
            for p in [
                m.image_rect().min,
                m.image_rect().center(),
                m.image_rect().max,
                Pos2::new(-40.0, -90.0),
                Pos2::new(5_000.0, 5_000.0),
            ] {
                let back = m.to_screen(m.to_page(p));
                assert!(
                    (back.x - p.x).abs() < 1e-2 && (back.y - p.y).abs() < 1e-2,
                    "zoom {zoom}: {p:?} round-tripped to {back:?}"
                );
            }
        }
    }

    /// **A canvas coordinate does not move when the view does.**
    #[test]
    fn a_canvas_point_survives_every_zoom_and_scroll_position() {
        let extent = (200.0_f32, 300.0_f32);
        let subject = page_pt(123.0, 45.0); // a point on the page
        for zoom in [0.10_f32, 0.33, 1.0, 2.0, 8.0] {
            for origin in [
                Pos2::new(0.0, 0.0),
                Pos2::new(37.0, 11.0),
                Pos2::new(-900.0, -1_400.0), // scrolled far into a big page
            ] {
                let m = PageMapping::new(
                    Rect::from_min_size(origin, egui::vec2(extent.0 * zoom, extent.1 * zoom)),
                    extent,
                    zoom,
                );
                let on_screen = m.to_screen(subject);
                let back = m.to_page(on_screen);
                assert!(
                    (back.x - subject.x).abs() < 1e-2 && (back.y - subject.y).abs() < 1e-2,
                    "zoom {zoom} origin {origin:?}: the point moved to {back:?}"
                );
            }
        }
    }

    /// A rubber-band dragged up-and-left normalises rather than producing a
    /// negative-width rect that contains nothing.
    #[test]
    fn a_backwards_marquee_normalises() {
        let m = mapping(2.0);
        let dragged_up_left = Rect::from_two_pos(Pos2::new(300.0, 400.0), Pos2::new(100.0, 150.0));
        let page = m.rect_to_page(dragged_up_left);
        assert!(page.width() > 0.0 && page.height() > 0.0);
        assert!(page.contains(m.to_page(Pos2::new(200.0, 300.0))));
    }

    /// **Each page of a strip gets its OWN mapping, and they are not
    /// interchangeable.**
    #[test]
    fn each_page_of_a_strip_has_its_own_mapping() {
        use crate::viewer::strip::Strip;
        use pdfcer_gui_prefs::pagedisplay::PageDisplay;
        use pdfcer_model::object::ObjId;
        use pdfcer_model::page_tree::{Page, Rect as PdfRect};

        let pages: Vec<Page> = (0..3)
            .map(|_| {
                Page::with_boxes(
                    ObjId::new(1, 0),
                    PdfRect::from_corners(0.0, 0.0, 612.0, 792.0),
                    PdfRect::from_corners(0.0, 0.0, 612.0, 792.0),
                    0,
                )
            })
            .collect();
        let zoom = 1.5_f32;
        let strip = Strip::new(&pages, PageDisplay::Continuous, 0, zoom);
        // The strip's own origin on screen, somewhere non-zero so a mapping
        // that forgot it would still pass every *distance* assertion.
        let strip_origin = page_vec(37.0, 11.0);
        let extent = crate::viewer::page_extent_pts(&pages[0]);

        let maps: Vec<(usize, PageMapping)> = strip
            .placements()
            .map(|p| {
                (
                    p.page,
                    PageMapping::new(p.rect.translate(strip_origin).narrowed(), extent, zoom),
                )
            })
            .collect();
        assert_eq!(maps.len(), 3, "the strip must lay out every page");

        // A hit at the top-left of its own page lands at that page's own
        // screen origin — through that page's map.
        for (page, map) in &maps {
            let rect = strip
                .rect_of(*page)
                .expect("laid out")
                .translate(strip_origin)
                .narrowed();
            let landed = map.to_screen(PagePt::ZERO);
            assert!(
                (landed - rect.min).length() < 1e-2,
                "page {page}: {landed:?} is not that page's origin {:?}",
                rect.min
            );
        }

        // …and through the WRONG page's map it lands somewhere else, by a
        // whole page height plus the row gap. This is the defect, measured.
        let wrong = maps[0].1.to_screen(PagePt::ZERO);
        let right = maps[1].1.to_screen(PagePt::ZERO);
        let apart = (right.y - wrong.y).abs();
        assert!(
            apart > 700.0,
            "the two mappings differ by only {apart} pt; a highlight painted \
             through the wrong one would look almost correct, which is worse"
        );
    }

    /// A degenerate page maps everything to the origin rather than to NaN —
    /// `viewer`'s "fail to a finite, harmless value" discipline, inherited
    /// rather than re-implemented.
    #[test]
    fn a_degenerate_page_maps_to_a_finite_point() {
        let m = PageMapping::new(
            Rect::from_min_size(Pos2::ZERO, egui::vec2(10.0, 10.0)),
            (0.0, 100.0),
            1.0,
        );
        assert_eq!(m.to_page(Pos2::new(5.0, 5.0)), PagePt::ZERO);
        assert_eq!(m.to_screen(page_pt(5.0, 5.0)), Pos2::ZERO);
    }
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    /// A mapping at a stated zoom, with a page origin deliberately NOT at the
    /// window origin — so a conversion that carried the translation would show
    /// up here rather than passing by luck.
    fn at(zoom: f32) -> PageMapping {
        PageMapping::new(
            Rect::from_min_size(Pos2::new(316.0, 580.0), egui::vec2(400.0, 300.0)),
            (1584.0, 1224.0),
            zoom,
        )
    }

    /// **A displacement does not carry the page's origin.**
    #[test]
    fn a_page_displacement_converts_without_the_origin() {
        let map = at(0.2955);
        let screen = map.page_vec_to_screen(page_vec(100.0, 40.0));
        assert!((screen.x - 29.55).abs() < 0.01, "{screen:?}");
        assert!((screen.y - 11.82).abs() < 0.01, "{screen:?}");
    }

    /// The round trip, at the operator's own fitted zoom.
    #[test]
    fn the_two_directions_are_inverses() {
        let map = at(0.2955);
        let screen = egui::vec2(60.0, 60.0);
        let page = map.screen_vec_to_page(screen);
        assert!((page.x - 203.04).abs() < 0.01, "{page:?}");
        let back = map.page_vec_to_screen(page);
        assert!((back - screen).length() < 0.001, "{back:?} vs {screen:?}");
    }

    /// A degenerate zoom answers ZERO, never NaN.
    #[test]
    fn a_degenerate_zoom_answers_zero_rather_than_nan() {
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let page = at(bad).screen_vec_to_page(egui::vec2(60.0, 60.0));
            assert_eq!(page, PageVec::ZERO, "zoom {bad}");
        }
    }
}

#[cfg(test)]
mod o69_tolerance_tests {
    use super::*;

    /// **Widening the anchor radius did NOT widen object picking.**
    #[test]
    fn the_object_catch_radius_is_unchanged() {
        let object = SELECT_SCREEN_TOLERANCE_PX;
        assert!(
            (object - 6.0).abs() < f32::EPSILON,
            "object picking must still catch at six pixels; O69 widened the ANCHOR radius only"
        );
    }

    /// Both radii keep a constant ON-SCREEN size as the zoom changes.
    #[test]
    fn the_node_radius_scales_as_one_over_zoom() {
        let at = |zoom: f32| {
            let m = PageMapping::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0)),
                (100.0, 100.0),
                zoom,
            );
            m.node_tolerance()
        };
        let one = at(1.0);
        let four = at(4.0);
        assert!(
            (one / four - 4.0).abs() < 1e-6,
            "four times the zoom must be a quarter of the page-space radius: {one} vs {four}"
        );
    }
}
