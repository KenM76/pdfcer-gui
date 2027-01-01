//! Where a rasterised region's picture belongs on screen.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/canvasmapping/region.md`.

use pdfcer_gui_foundation::pagespace::{PageRect, page_pt};
use pdfcer_gui_render::rasterregion::PageFrame;
use pdfcer_model::page_tree::Rect;

use super::PageMapping;

/// Where a region's raster belongs on screen. Pass the [`pdfcer_gui_render::rasterregion::rasterised_region`],
/// not the asked one. The map subtracts before it narrows, so the answer is
/// exact however large the whole page would be.
#[must_use]
pub fn region_on_screen(region: Rect, frame: PageFrame, map: &PageMapping) -> egui::Rect {
    let (x0, y0, x1, y1) = frame.canvas_box_of(region);
    map.rect_to_screen(PageRect::from_min_max(page_pt(x0, y0), page_pt(x1, y1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_render::rasterregion::{page_region, rasterised_region};
    use pdfcer_model::page_tree::Page;

    /// US Letter, which is the page the operator's failure was on.
    const LETTER: (f32, f32) = (612.0, 792.0);

    /// An upright Letter page whose crop box starts at the origin.
    fn letter() -> PageFrame {
        PageFrame::new(Rect::from_corners(0.0, 0.0, 612.0, 792.0), 0)
    }

    /// The operator's own page: 792 × 1224 pt turned a quarter turn, so its
    /// **canvas** extent is 1224 × 792.
    const A591_CROP: (f64, f64) = (792.0, 1224.0);
    const A591_CANVAS: (f32, f32) = (1224.0, 792.0);

    fn a591() -> PageFrame {
        PageFrame::new(Rect::from_corners(0.0, 0.0, A591_CROP.0, A591_CROP.1), 270)
    }

    /// Every rotation the engine distinguishes, plus one it does not, and a
    /// crop box that does **not** start at the origin — because the pre-O174
    /// arithmetic was wrong about that too and nothing would have caught it.
    fn frames() -> Vec<(&'static str, PageFrame, (f32, f32))> {
        let letter_box = Rect::from_corners(0.0, 0.0, 612.0, 792.0);
        // A crop box offset from the MediaBox origin, as a trimmed press sheet
        // carries.
        let offset_box = Rect::from_corners(20.0, 35.0, 632.0, 827.0);
        vec![
            ("upright", PageFrame::new(letter_box, 0), (612.0, 792.0)),
            ("90", PageFrame::new(letter_box, 90), (792.0, 612.0)),
            ("180", PageFrame::new(letter_box, 180), (612.0, 792.0)),
            ("270", PageFrame::new(letter_box, 270), (792.0, 612.0)),
            (
                "offset crop, upright",
                PageFrame::new(offset_box, 0),
                (612.0, 792.0),
            ),
            (
                "offset crop, 270",
                PageFrame::new(offset_box, 270),
                (792.0, 612.0),
            ),
            ("A-591 (the report)", a591(), A591_CANVAS),
        ]
    }

    /// The mapping of a page of `extent` whose raster fills `page_screen`.
    fn filling(page_screen: egui::Rect, extent: (f32, f32)) -> PageMapping {
        PageMapping::new(page_screen, extent, page_screen.width() / extent.0)
    }

    /// A real page carrying `crop`, `rotate` and `user_unit`.
    fn sheet(crop: Rect, rotate: u16, user_unit: f64) -> Page {
        use crate::opendoc::fixtures::{FOUR_PAGES, open_fixture};
        let mut page = open_fixture(FOUR_PAGES).pages[0].clone();
        page.crop_box = crop;
        page.rotate = rotate;
        page.user_unit = user_unit;
        page
    }

    /// How far, in screen pixels, a picture placed at `placed` shows the page
    /// point `at` from where the page itself puts it, at `scale` pixels per
    /// canvas point. The oracle is the engine's own page-to-pixel mapping.
    fn misplacement(page: &Page, scale: f32, asked: Rect, placed: Rect, at: (f64, f64)) -> f64 {
        let frame = PageFrame::of(page);
        let (w, h) = frame.extent_pts();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h) * scale);
        let shown = region_on_screen(placed, frame, &filling(screen, (w, h)));
        let g = pdfcer_render::region_base_geometry(page, scale, asked).expect("a raster");
        let (px, py) = g.page_to_device(at.0, at.1);
        let in_picture = (
            f64::from(shown.min.x) + px / f64::from(g.width) * f64::from(shown.width()),
            f64::from(shown.min.y) + py / f64::from(g.height) * f64::from(shown.height()),
        );
        let (cx, cy) = frame.user_to_canvas(at.0, at.1);
        let on_page = (cx * f64::from(scale), cy * f64::from(scale));
        (in_picture.0 - on_page.0).hypot(in_picture.1 - on_page.1)
    }

    /// **A region picture lands on the page it is a picture of**, at 1,000 %,
    /// on every rotation, an offset crop and a doubled `/UserUnit`.
    #[test]
    fn a_region_picture_is_placed_where_the_engine_drew_it() {
        let crop = Rect::from_corners(20.0, 35.0, 632.0, 827.0);
        let asked = Rect::from_corners(100.043, 200.071, 180.022, 255.018);
        let mut worst_asked = 0.0_f64;
        for (rotate, user_unit) in [(0, 1.0), (90, 1.0), (180, 1.0), (270, 1.0), (0, 2.0)] {
            let page = sheet(crop, rotate, user_unit);
            let drawn = rasterised_region(&page, 10.0, asked);
            for at in [(101.0, 201.0), (179.0, 254.0), (140.0, 230.0)] {
                let off = misplacement(&page, 10.0, asked, drawn, at);
                assert!(
                    off < 0.02,
                    "/Rotate {rotate}, /UserUnit {user_unit}: {at:?} is drawn {off:.3} px away"
                );
                worst_asked = worst_asked.max(misplacement(&page, 10.0, asked, asked, at));
            }
        }
        // The control: the asked rectangle really would have been wrong here.
        assert!(
            worst_asked > 0.3,
            "the fixture region is pixel-aligned, so this test measured nothing: {worst_asked}"
        );
    }

    /// **The two conversions are inverses on every rotation**, which is the
    /// property `canvas::present` depends on once the engine agrees about
    /// *which* rectangle is being drawn.
    #[test]
    fn the_region_and_its_screen_rect_are_inverses_on_every_rotation() {
        let visible = (300.0_f64, 220.0, 380.0, 275.0);
        for (name, frame, extent) in frames() {
            let page_screen = egui::Rect::from_min_size(
                egui::pos2(100.0, 50.0),
                egui::vec2(extent.0 * 4.0, extent.1 * 4.0),
            );
            let region = page_region(visible, frame);
            let on_screen = region_on_screen(region, frame, &filling(page_screen, extent));
            let sx = f64::from(page_screen.width()) / f64::from(extent.0);
            let sy = f64::from(page_screen.height()) / f64::from(extent.1);
            let back = (
                (f64::from(on_screen.min.x) - f64::from(page_screen.min.x)) / sx,
                (f64::from(on_screen.min.y) - f64::from(page_screen.min.y)) / sy,
                (f64::from(on_screen.max.x) - f64::from(page_screen.min.x)) / sx,
                (f64::from(on_screen.max.y) - f64::from(page_screen.min.y)) / sy,
            );
            let wanted = pdfcer_gui_render::rasterstrategy::region_for(visible);
            for (got, want) in [
                (back.0, wanted.0),
                (back.1, wanted.1),
                (back.2, wanted.2),
                (back.3, wanted.3),
            ] {
                assert!(
                    (got - want).abs() < 0.01,
                    "{name}: round trip lost the rect: {back:?} vs {wanted:?}"
                );
            }
        }
    }

    /// **The screen rect may extend past the page's own**, because the region
    /// carries overscan. Clamping it would stretch the texture, so this pins
    /// that it is left alone.
    #[test]
    fn the_screen_rect_may_reach_outside_the_page() {
        let page_screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(612.0, 792.0));
        // A window at the very top-left: the overscan reaches off the page.
        let region = page_region((0.0, 0.0, 60.0, 45.0), letter());
        let on_screen = region_on_screen(region, letter(), &filling(page_screen, LETTER));
        assert!(
            on_screen.min.x < page_screen.min.x || on_screen.min.y < page_screen.min.y,
            "overscan should reach outside the page: {on_screen:?}"
        );
    }

    /// **The sharp raster covers the window, on every side, at every phase
    /// of the snap grid** — the operator's report of 2026-09-04.
    #[test]
    fn the_sharp_raster_covers_the_window_on_every_side() {
        for (name, frame, extent) in frames() {
            // A region-tier zoom: the page is ~26 windows across, so the window
            // is entirely inside it and `visible ∩ place` is the whole window —
            // the ordinary case at the zooms this tier engages at.
            let zoom = 24.0_f32;
            let window = egui::vec2(1400.0, 900.0);
            let page_screen = egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(extent.0, extent.1) * zoom,
            );
            // The viewport in page points, which is what `present` hands on.
            let (vw, vh) = (f64::from(window.x / zoom), f64::from(window.y / zoom));

            let mut worst = f64::INFINITY;
            let mut worst_side = "";
            let mut worst_at = (0.0_f64, 0.0_f64);
            // One full grid step in each axis — the phase is the whole
            // variable, and a single position samples one phase and proves
            // nothing.
            for i in 0..120 {
                let t = f64::from(i) / 120.0;
                let (x0, y0) = (137.0 + t * vw * 0.5, 249.0 + t * vh * 0.5);
                let region = page_region((x0, y0, x0 + vw, y0 + vh), frame);
                let paint = region_on_screen(region, frame, &filling(page_screen, extent));
                // The window on screen, from the same canvas-space rect.
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "canvas points at this magnitude are exact in f32" // ui-text-exempt: clippy lint justification, never displayed
                )]
                let view = egui::Rect::from_min_size(
                    egui::pos2(
                        page_screen.min.x + (x0 as f32) * zoom,
                        page_screen.min.y + (y0 as f32) * zoom,
                    ),
                    window,
                );
                for (side, gap, extent_px) in [
                    ("left", view.min.x - paint.min.x, window.x),
                    ("right", paint.max.x - view.max.x, window.x),
                    ("top", view.min.y - paint.min.y, window.y),
                    ("bottom", paint.max.y - view.max.y, window.y),
                ] {
                    let fraction = f64::from(gap / extent_px);
                    if fraction < worst {
                        worst = fraction;
                        worst_side = side;
                        worst_at = (x0, y0);
                    }
                }
            }
            assert!(
                // `0.24`, a little under the quarter the snap can guarantee —
                // this chain crosses `f32` twice (the page's screen rect and the
                // returned `egui::Rect`) at a magnitude of ~19,000 px, so a few
                // ULPs of slack is honest rather than lax. What the threshold
                // excludes is a side with no margin at all, which is the reported
                // defect and which measured `0.0000` here before the fix.
                worst >= 0.24,
                "{name}: the sharp raster reaches only {:.4} of a window past the {worst_side} \
                 edge at its worst grid phase (view origin {:.2},{:.2} pt) — every pixel between \
                 there and the edge of the window is `canvas::backdrop`'s low-resolution \
                 stand-in, which is the operator's fade",
                worst,
                worst_at.0,
                worst_at.1
            );
        }
    }

    /// **The deep placement stays exact where the shallow one cannot.**
    #[test]
    fn the_deep_placement_is_exact_at_zooms_where_f32_is_not() {
        for (name, frame, extent) in frames() {
            let region = page_region((300.0, 400.0, 300.1, 400.1), frame);
            let (cx0, cy0, _, _) = frame.canvas_box_of(region);
            for zoom in [1.0e6_f32, 1.0e8, 4.3e9, 1.0e11] {
                let map = PageMapping::at(page_pt(cx0, cy0), (0.0, 0.0), extent, zoom);
                let r = region_on_screen(region, frame, &map);
                assert!(
                    r.min.x.abs() < 0.5 && r.min.y.abs() < 0.5,
                    "{name}: at {zoom}x the anchored corner drifted to {:?}",
                    r.min
                );
                assert!(
                    r.width() > 0.0 && r.height() > 0.0,
                    "{name}: at {zoom}x the rect collapsed: {r:?}"
                );
            }
        }
    }

    /// A degenerate page yields a finite rect rather than a division by zero.
    #[test]
    fn a_degenerate_page_places_nothing_anywhere_strange() {
        let map = PageMapping::new(egui::Rect::ZERO, (0.0, 0.0), 1.0);
        let region = Rect::from_corners(0.0, 0.0, 10.0, 10.0);
        assert_eq!(region_on_screen(region, letter(), &map), egui::Rect::ZERO);
    }
}
