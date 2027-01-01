//! Where a page point is drawn, and what is held still, at every zoom.

use super::*;
use crate::zoom::held_page_point;
use pdfcer_gui_base::viewer::strip::Strip;
use pdfcer_gui_base::viewframe::HeldPoint;
use pdfcer_gui_foundation::pagespace::page_pt;
use pdfcer_gui_prefs::pagedisplay::PageDisplay;
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::{Page, Rect as Box4};

const A1: (f32, f32) = (1684.0, 2384.0);
const VIEW: egui::Vec2 = egui::vec2(1200.0, 800.0);
const VIEW_MIN: egui::Pos2 = egui::pos2(48.0, 131.0);
/// Every zoom the program allows ends here: 1e12 %.
const MAX_ZOOM: f32 = 1e10;
/// `f32` screen positions in a 4,096-point window are this good.
const EXACT_PX: f64 = 0.01;
/// The scroll area draws its content on a whole pixel.
const PIXEL: f64 = 0.5 + EXACT_PX;

fn a1_pages(n: usize) -> Vec<Page> {
    let sheet = || Box4::from_corners(0.0, 0.0, A1.0.into(), A1.1.into());
    (0..n)
        .map(|_| Page::with_boxes(ObjId::new(1, 0), sheet(), sheet(), 0))
        .collect()
}

/// One view of page `page`, laid out as the canvas lays it out.
struct View {
    pages: Vec<Page>,
    display: PageDisplay,
    page: usize,
}

impl View {
    fn frame(&self, zoom: f32) -> (StripFrame, PageRect) {
        let strip = Strip::new(&self.pages, self.display, self.page, zoom);
        let rect = strip.rect_of(self.page).expect("the page is laid out");
        let frame = StripFrame {
            current: self.page,
            current_min: rect.min,
            size: strip.size(),
            vp: VIEW.into(),
            overhang: PageVec::ZERO,
            zoom: zoom.into(),
        };
        (frame, rect)
    }

    /// The mapping drawn with once `at` has been asked for at `pointer`.
    fn holding(&self, zoom: f32, at: PagePt, pointer: egui::Pos2) -> PageMapping {
        self.holding_on(zoom, at, pointer, A1)
    }

    /// [`View::holding`] for a sheet whose canvas extent is `extent`.
    fn holding_on(
        &self,
        zoom: f32,
        at: PagePt,
        pointer: egui::Pos2,
        extent: (f32, f32),
    ) -> PageMapping {
        let (frame, rect) = self.frame(zoom);
        let screen = PageVec::from(pointer - VIEW_MIN).tuple();
        let deep = pdfcer_gui_base::viewer::deep_position_needed(extent, zoom);
        let placed = if deep {
            let anchor = DeepAnchor {
                page: at.tuple(),
                screen,
            };
            Placed::anchored(&frame, anchor, VIEW_MIN, zoom)
        } else {
            let offset = holding(&frame, rect, at, screen);
            Placed::scrolled(&frame, offset, VIEW_MIN, VIEW, 1.0, zoom)
        };
        placed.map(rect, extent)
    }
}

fn page_100() -> View {
    View {
        pages: a1_pages(120),
        display: PageDisplay::Continuous,
        page: 99,
    }
}

fn single() -> View {
    View {
        pages: a1_pages(1),
        display: PageDisplay::Single,
        page: 0,
    }
}

fn off(got: egui::Pos2, want: egui::Pos2) -> f64 {
    let d = got - want;
    f64::from(d.x.abs().max(d.y.abs()))
}

/// The worst pointer -> page -> screen error over the whole view.
fn round_trip(map: &PageMapping) -> f64 {
    (0..400u16)
        .map(|i| {
            let i = f32::from(i);
            let p = VIEW_MIN + egui::vec2(3.1 + i * 2.93, 1.7 + i * 1.97);
            off(map.to_screen(map.to_page(p)), p)
        })
        .fold(0.0, f64::max)
}

/// A point held at `pointer` lands there, and one `10 px` further along the
/// page lands 10 px further along the screen.
fn assert_exact(view: &View, zoom: f32, held: PagePt, slack: f64) {
    let pointer = egui::pos2(660.25, 532.75);
    let map = view.holding(zoom, held, pointer);
    let trip = round_trip(&map);
    let landed = map.to_screen(held);
    let near = held + PageVec::splat(10.0 / f64::from(zoom));
    let step = off(map.to_screen(near), landed + egui::vec2(10.0, 10.0));
    println!(
        "{} %: round trip {trip} px, held point {} px off, a 10 px step {step} px off",
        zoom * 100.0,
        off(landed, pointer)
    );
    assert!(trip <= EXACT_PX, "round trip {trip} px");
    assert!(off(landed, pointer) <= slack, "held point {landed:?}");
    assert!(step <= EXACT_PX, "a 10 px step is {step} px out");
}

#[test]
fn page_100_of_a_continuous_document_is_exact_at_4000_percent() {
    assert_exact(&page_100(), 40.0, page_pt(812.375, 1431.625), PIXEL);
}

#[test]
fn page_100_of_a_continuous_document_is_exact_at_the_deepest_zoom() {
    for zoom in [100.0, 440.0, 2_000.0, 1e6, MAX_ZOOM] {
        let deep = pdfcer_gui_base::viewer::deep_position_needed(A1, zoom);
        let slack = if deep { EXACT_PX } else { PIXEL };
        assert_exact(&page_100(), zoom, page_pt(812.375, 1431.625), slack);
    }
}

#[test]
fn an_a1_sheet_is_exact_at_200000_percent() {
    assert_exact(&single(), 2_000.0, page_pt(1612.337, 2301.771), EXACT_PX);
}

#[test]
fn an_a1_sheet_is_exact_at_the_deepest_zoom() {
    assert_exact(&single(), MAX_ZOOM, page_pt(1612.337, 2301.771), EXACT_PX);
}

/// The worst distance a point strays from a resting pointer while the zoom
/// runs from 100 % to `top` and back, `runs` times.
fn stray(view: &View, top: f32, runs: usize) -> f64 {
    let pointer = egui::pos2(660.3, 532.7);
    let start = page_pt(812.375, 1431.625);
    let mut zoom = 1.0_f32;
    let mut map = view.holding(zoom, start, pointer);
    let truth = map.to_page(pointer);
    let mut held: Option<HeldPoint> = None;
    let mut worst = 0.0_f64;
    let mut steps = 0;
    for run in 0..runs * 2 {
        let factor = if run % 2 == 0 { 1.1 } else { 1.0 / 1.1 };
        while if run % 2 == 0 { zoom < top } else { zoom > 1.0 } {
            let at = held_page_point(held, pointer, view.page, &map);
            held = Some(HeldPoint {
                pointer,
                at,
                page: view.page,
            });
            zoom = (zoom * factor).clamp(1.0, top);
            map = view.holding(zoom, at, pointer);
            worst = worst.max(off(map.to_screen(truth), pointer));
            steps += 1;
        }
    }
    println!("{steps} steps to {} %: strays {worst} px", top * 100.0);
    worst
}

#[test]
fn zooming_in_and_out_about_a_point_keeps_it_under_the_pointer() {
    for (view, top) in [
        (page_100(), 45.26),
        (page_100(), MAX_ZOOM),
        (single(), 2_000.0),
        (single(), MAX_ZOOM),
    ] {
        let worst = stray(&view, top, 10);
        assert!(worst <= PIXEL, "to {top}: {worst} px");
    }
}

/// The scroll area hands back the offset it was given, in `f32`; the `f64`
/// one is kept, and a real move is added to it.
#[test]
fn a_returned_offset_does_not_lose_the_digits_it_was_given() {
    let (frame, _) = page_100().frame(40.0);
    let given = page_vec(30_123.456_789, 9_412_345.678_9);
    assert_eq!(adopt(given, handed(given), &frame), given);
    let moved = adopt(given, handed(given) + egui::vec2(0.0, 64.0), &frame);
    assert!((moved.y - given.y - 64.0).abs() < 1.0, "{moved:?}");
}

/// **The picture lies on the page the overlays are drawn on**, on the first
/// and the hundredth sheet, at every turn, from 10,000 % to the deepest zoom.
/// The oracle is the engine's own page-to-pixel mapping.
#[test]
fn a_region_picture_lands_where_the_page_map_puts_it() {
    use pdfcer_gui_base::canvasmapping::region::region_on_screen;
    use pdfcer_gui_render::rasterregion::{PageFrame, exact_region, rasterised_region};
    let pointer = egui::pos2(660.25, 532.75);
    for mut view in [single(), page_100()] {
        for rotate in [0, 90, 180, 270] {
            for page in &mut view.pages {
                page.rotate = rotate;
            }
            let page = &view.pages[view.page];
            let frame = PageFrame::of(page);
            let held = page_pt(812.375, 1431.625);
            for zoom in [100.0_f32, 2_000.0, 1e6, 1e8, MAX_ZOOM] {
                let map = view.holding_on(zoom, held, pointer, frame.extent_pts());
                let half = 200.3 / f64::from(zoom);
                let asked = exact_region(
                    (held.x - half, held.y - half, held.x + half, held.y + half),
                    frame,
                );
                let g = pdfcer_render::region_base_geometry(page, zoom, asked).expect("a raster");
                let shown = region_on_screen(rasterised_region(page, zoom, asked), frame, &map);
                for t in [-0.9, 0.0, 0.7] {
                    let at = held + PageVec::splat(t * half);
                    let (ux, uy) = frame.canvas_to_user(at.x, at.y);
                    let (px, py) = g.page_to_device(ux, uy);
                    let part = egui::vec2(
                        (px / f64::from(g.width)) as f32,
                        (py / f64::from(g.height)) as f32,
                    );
                    let error = off(shown.min + shown.size() * part, map.to_screen(at));
                    assert!(
                        error <= 0.5,
                        "page {}, /Rotate {rotate}, {zoom}x: {error} px",
                        view.page + 1
                    );
                }
            }
        }
    }
}
