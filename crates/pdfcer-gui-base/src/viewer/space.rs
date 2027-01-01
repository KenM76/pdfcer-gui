//! # `viewer::space` — the coordinate spaces a canvas gesture crosses
//!
//! The canvas ⟷ PDF half; the screen ⟷ canvas half is
//! [`crate::canvasmapping::PageMapping`]. Every conversion goes through one of
//! the two: a second formula is a second thing to keep in sync with the
//! renderer.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/viewer/space.md`.

use pdfcer_gui_foundation::pagespace::PagePt;
use pdfcer_model::page_tree::Page;
use pdfcer_render::tiny_skia::Transform;

use pdfcer_gui_render::rasterregion::PageFrame;

/// The page's size and base transform in **canvas space**: default user space
/// units, origin at the crop box's top-left, y down, `/Rotate` applied.
///
/// The engine's device geometry multiplies its scale by the page's
/// `/UserUnit`, so the scale handed over is the reciprocal: canvas space stays
/// in the units `page_extent_pts` measures, on every page.
#[must_use]
pub fn canvas_geometry(page: &Page) -> (u32, u32, Transform) {
    pdfcer_render::page_device_geometry(page, 1.0 / super::page_unit(page))
}

/// Convert a **canvas-space** point into genuine **PDF user space** — the
/// frame every `pdfcer-core` authoring API consumes. `None` for a page whose
/// crop box is not finite.
#[must_use]
pub fn canvas_to_pdf_space(point: PagePt, page: &Page) -> Option<PagePt> {
    let user: PagePt = PageFrame::of(page).canvas_to_user(point.x, point.y).into();
    user.is_finite().then_some(user)
}

/// The exact inverse of [`canvas_to_pdf_space`]: **PDF user space** →
/// **canvas space**.
#[must_use]
pub fn pdf_space_to_canvas(point: PagePt, page: &Page) -> Option<PagePt> {
    let canvas: PagePt = PageFrame::of(page).user_to_canvas(point.x, point.y).into();
    canvas.is_finite().then_some(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

    use pdfcer_model::object::ObjId;
    use pdfcer_model::page_tree::Rect as PageRect;

    /// A minimal page fixture: a `w`×`h` MediaBox/CropBox at the origin
    /// with the given clockwise `/Rotate`. Enough for the geometry
    /// functions, which read only `crop_box` and `rotate`.
    fn test_page(w: f64, h: f64, rotate: u16) -> Page {
        Page::with_boxes(
            ObjId::new(1, 0),
            PageRect::from_corners(0.0, 0.0, w, h),
            PageRect::from_corners(0.0, 0.0, w, h),
            rotate,
        )
    }

    /// Two `PagePt` are equal within `f64` rounding.
    fn near(a: PagePt, b: PagePt) -> bool {
        (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9
    }

    #[test]
    fn a_user_unit_page_maps_in_its_own_units() {
        let mut page = test_page(306.0, 396.0, 0);
        page.user_unit = 2.0;
        let pdf = canvas_to_pdf_space(PagePt::new(18.0, 378.0), &page).unwrap();
        assert!(near(pdf, PagePt::new(18.0, 18.0)), "pdf={pdf:?}"); // ui-text-exempt: test failure message, never displayed
        let (w, h, _) = canvas_geometry(&page);
        assert_eq!((w, h), (306, 396));
    }

    #[test]
    fn canvas_pdf_bridge_round_trips_at_every_rotation() {
        // pdf_space_to_canvas ∘ canvas_to_pdf_space is the identity at each
        // rotation.
        for &rotate in &[0u16, 90, 180, 270] {
            let page = test_page(200.0, 300.0, rotate);
            for &p in &[
                PagePt::new(0.0, 0.0),
                PagePt::new(50.0, 80.0),
                PagePt::new(120.0, 240.0),
            ] {
                let user = canvas_to_pdf_space(p, &page).unwrap();
                let back = pdf_space_to_canvas(user, &page).unwrap();
                assert!(near(back, p), "rotate={rotate} p={p:?} back={back:?}"); // ui-text-exempt: test failure message, never displayed
            }
        }
    }

    #[test]
    fn pdf_space_to_canvas_agrees_with_the_renderer_by_construction() {
        // The forward map must equal `page_device_geometry`'s own
        // (already pixel-tested) transform — this is what proves "agrees
        // with the renderer by construction", not merely self-consistent.
        for &rotate in &[0u16, 90, 180, 270] {
            let page = test_page(200.0, 300.0, rotate);
            let (_, _, ctm) = pdfcer_render::page_device_geometry(&page, 1.0);
            for &p in &[
                PagePt::new(0.0, 0.0),
                PagePt::new(200.0, 0.0),
                PagePt::new(0.0, 300.0),
            ] {
                let via_bridge = pdf_space_to_canvas(p, &page).unwrap();
                let mut via = [pdfcer_render::tiny_skia::Point::from_xy(
                    p.x as f32, p.y as f32,
                )];
                ctm.map_points(&mut via);
                let via_render = PagePt::new(f64::from(via[0].x), f64::from(via[0].y));
                assert!(near(via_bridge, via_render), "rotate={rotate} p={p:?}"); // ui-text-exempt: test failure message, never displayed
            }
        }
    }

    #[test]
    fn pdf_space_bridge_places_the_lower_left_corner_at_the_bottom() {
        // A concrete orientation check, un-rotated: PDF user-space (Y-up)
        // origin (0,0) is the page's lower-left, which in canvas space
        // (Y-down) is the BOTTOM-left — i.e. y == page height.
        let page = test_page(200.0, 300.0, 0);
        let ll = pdf_space_to_canvas(PagePt::new(0.0, 0.0), &page).unwrap();
        assert!(near(ll, PagePt::new(0.0, 300.0)));
        let ul = pdf_space_to_canvas(PagePt::new(0.0, 300.0), &page).unwrap();
        assert!(near(ul, PagePt::new(0.0, 0.0)));
    }
}
