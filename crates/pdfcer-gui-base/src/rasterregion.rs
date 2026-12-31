//! # `rasterregion` — turning "what is on screen" into "what to rasterize"
//!
//!
//! > *"I got a requested raster size 14580x18868 is empty or exceeds
//! > MAX_PIXMAP_EDGE when I got to 2382% zoom."*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/rasterregion.md`.

use pdfcer_model::page_tree::{Page, Rect};

/// Everything about a page that the canvas ⟷ PDF-user-space conversions need:
/// its crop box and its `/Rotate`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageFrame {
    /// The crop box, already narrowed through `f32` exactly as the engine
    /// narrows it. **PDF user space**, y-up.
    crop: Rect,
    /// `/Rotate`, verbatim. Matched with the same arms the engine matches —
    /// `90`, `180`, `270`, and everything else treated as upright — rather
    /// than normalised here, because a second normalisation rule is a second
    /// place for the two sides to disagree about what `/Rotate 450` means.
    rotate: u16,
}

impl PageFrame {
    /// The frame of a page as the engine sees it.
    #[must_use]
    pub fn of(page: &Page) -> Self {
        Self::new(page.crop_box, page.rotate)
    }

    /// The crop box **as this type holds it** — already narrowed through
    /// `f32` the way the engine narrows it.
    #[must_use]
    pub const fn crop(self) -> Rect {
        self.crop
    }

    /// The page's extent in **canvas space**, in PDF points, with `/Rotate`
    /// already applied — a 90-degree-rotated portrait page measures landscape.
    ///
    /// This is the size of the rectangle canvas space occupies, and it is the
    /// value `pdfcer_gui::viewer::page_extent_pts` returns; that function
    /// delegates here so the shell has exactly one definition of how big a
    /// page is.
    ///
    /// # THE EXACT CROP EXTENT, NOT THE PIXMAP'S SIZE
    ///
    ///
    /// ```text
    /// w = ((urx - llx) * scale).ceil()
    /// ```
    ///
    /// so a sheet whose `/MediaBox` is `[0 0 2383.937 1683.78]` -- the
    /// operator's A1 title-block drawing -- was laid out as **2384 x 1684**.
    /// Canvas space was therefore 0.22 pt taller than the page it described,
    /// while every *coordinate* in canvas space is produced by
    /// [`Self::user_to_canvas`], which is a pure translation in points and
    /// puts the bottom of the sheet at 1683.78. The page's own bottom edge and
    /// the canvas coordinate of the page's own bottom edge were different
    /// numbers.
    ///
    /// Sub-pixel, and invisible -- until [`region_on_screen`] multiplies the
    /// ratio by the height of the page **on screen**. At 1040% that height is
    /// about 17,509 pt, so the 0.22 pt discrepancy became
    /// `0.22 / 1684 * 17509 ~= 2.3 pt` of misplacement, which is what
    /// `ui-verify`'s `panning_at_deep_zoom_stays_where_it_was_put` measured and
    /// reported as *"the pixels are in the wrong place ... painted -0.0,-2.3
    /// points away"*. The error was entirely in y for that sheet because its
    /// `llx` is 0 and its width rounded the other way; a page that rounded in
    /// x would show it in x.
    ///
    /// # The pixmap is still bigger than the page, and that is fine
    ///
    /// Nothing here claims the raster is `extent * scale` pixels. It is
    /// `ceil(extent * scale)`, and the extra fraction of a pixel along the
    /// right and bottom edges is blank. Painting that pixmap stretched into a
    /// rect of `extent * zoom` therefore over-stretches the content by
    /// `frac / (extent * scale)`, which at the far edge is at most
    /// `1 / (pixels_per_point * quality)` -- **under one logical point, at any
    /// zoom** -- because the numerator is bounded by one *device* pixel while
    /// the denominator grows with the magnification.
    ///
    ///
    /// # Degenerate pages
    ///
    /// Clamped at zero the way `page_device_geometry` clamps, so an inverted
    /// or empty crop box yields `(0.0, 0.0)` rather than a negative extent that
    /// would flow into a fit-zoom division. Callers reject a zero extent
    /// (`viewer::geometry_inputs_ok`) rather than dividing by it.
    #[must_use]
    pub fn extent_pts(self) -> (f32, f32) {
        let Rect { llx, lly, urx, ury } = self.crop;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the corners are already f32-exact - see Self::new; this narrowing is the identity" // ui-text-exempt: clippy lint justification, never displayed
        )]
        let (w, h) = (((urx - llx) as f32).max(0.0), ((ury - lly) as f32).max(0.0));
        // The same arms `pdfcer_render::page_device_geometry` matches, in the
        // same order, with the same "anything else is upright" fallback. A
        // second normalisation rule here would be a second opinion about what
        // `/Rotate 450` means - see this type's own documentation.
        match self.rotate {
            90 | 270 => (h, w),
            _ => (w, h),
        }
    }

    /// The frame from a crop box and a rotation given directly, for tests and
    /// for any caller holding those rather than a [`Page`].
    #[must_use]
    pub fn new(crop: Rect, rotate: u16) -> Self {
        Self {
            crop: Rect {
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "narrowing through f32 is the point — see the type's documentation" // ui-text-exempt: clippy lint justification, never displayed
                )]
                llx: f64::from(crop.llx as f32),
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "narrowing through f32 is the point — see the type's documentation" // ui-text-exempt: clippy lint justification, never displayed
                )]
                lly: f64::from(crop.lly as f32),
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "narrowing through f32 is the point — see the type's documentation" // ui-text-exempt: clippy lint justification, never displayed
                )]
                urx: f64::from(crop.urx as f32),
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "narrowing through f32 is the point — see the type's documentation" // ui-text-exempt: clippy lint justification, never displayed
                )]
                ury: f64::from(crop.ury as f32),
            },
            rotate,
        }
    }

    /// An upright page of the given size with its origin at (0, 0) — the shape
    /// every fixture in this repository had before O174, and the only shape the
    /// pre-O174 arithmetic was correct for.
    ///
    /// Kept for tests, which is where a page is described by its size rather
    /// than by a box.
    #[cfg(test)]
    #[must_use]
    pub fn upright(page_pts: (f32, f32)) -> Self {
        Self::new(
            Rect::from_corners(0.0, 0.0, f64::from(page_pts.0), f64::from(page_pts.1)),
            0,
        )
    }

    /// **Canvas space → PDF user space**, at scale 1, in `f64`.
    #[must_use]
    fn canvas_to_user(self, cx: f64, cy: f64) -> (f64, f64) {
        let Rect { llx, lly, urx, ury } = self.crop;
        match self.rotate {
            90 => (llx + cy, lly + cx),
            180 => (urx - cx, lly + cy),
            270 => (urx - cy, ury - cx),
            _ => (llx + cx, ury - cy),
        }
    }

    /// **PDF user space → canvas space**, at scale 1, in `f64`. The forward
    /// direction of the table in [`Self::canvas_to_user`], and its exact
    /// inverse.
    #[must_use]
    fn user_to_canvas(self, x: f64, y: f64) -> (f64, f64) {
        let Rect { llx, lly, urx, ury } = self.crop;
        match self.rotate {
            90 => (y - lly, x - llx),
            180 => (urx - x, y - lly),
            270 => (ury - y, urx - x),
            _ => (x - llx, ury - y),
        }
    }

    /// The bounding box in **canvas space** of a rectangle given in PDF user
    /// space, as `(x0, y0, x1, y1)` with `x0 ≤ x1` and `y0 ≤ y1`.
    #[must_use]
    pub fn canvas_box_of(self, region: Rect) -> (f64, f64, f64, f64) {
        let (ax, ay) = self.user_to_canvas(region.llx, region.lly);
        let (bx, by) = self.user_to_canvas(region.urx, region.ury);
        (ax.min(bx), ay.min(by), ax.max(bx), ay.max(by))
    }
}

/// The visible part of a page in **PDF user space**, y-up, ready for
/// `pdfcer_render::render_page_region`.
///
/// * `visible_canvas` — what the operator can see of this page, in canvas
///   points from the page's top-left, y-down, **with `/Rotate` already
///   resolved** (which is what canvas space means — see
///   `pdfcer_gui::viewer::page_extent_pts`).
/// * `frame` — the page's crop box and rotation, which together say how canvas
///   space and PDF user space are related for *this* page.
///
/// The rectangle is quantised by [`crate::rasterstrategy::region_for`] first, so a
/// small pan asks for the rectangle already rasterized — see that function for
/// why that is the difference between panning smoothly and waiting for a redraw
/// on every pixel of movement.
///
/// The quantisation happens in **canvas** space, before the conversion, and
/// that ordering is load-bearing: the grid the pan snaps to has to be the grid
/// the *window* moves on, and the window moves in canvas space. Snapping after
/// the rotation would put the grid on the page's un-turned axes, so a pan due
/// east on his sheet would cross grid lines belonging to north.
#[must_use]
/// `visible_canvas` is `f64`: at deep zoom it holds a rectangle a few times
/// 10⁻⁸ pt wide at an absolute position near 540, and `f32` cannot carry both
/// magnitudes at once. See [`crate::rasterstrategy::region_for`].
pub fn page_region(visible_canvas: (f64, f64, f64, f64), frame: PageFrame) -> Rect {
    let (x0, y0, x1, y1) = crate::rasterstrategy::region_for(visible_canvas);
    let (ax, ay) = frame.canvas_to_user(x0, y0);
    let (bx, by) = frame.canvas_to_user(x1, y1);
    // `from_corners` normalises, which is what turns the two mapped corners
    // into the rectangle's image under a quarter turn.
    Rect::from_corners(ax, ay, bx, by)
}

/// A canvas rectangle in PDF user space, **exactly** — no grid snap and no
/// overscan. For print, where the region is a poster tile and every point of
/// it lands on paper; [`page_region`] grows its input for panning.
#[must_use]
pub fn exact_region(canvas: (f64, f64, f64, f64), frame: PageFrame) -> Rect {
    let (ax, ay) = frame.canvas_to_user(canvas.0, canvas.1);
    let (bx, by) = frame.canvas_to_user(canvas.2, canvas.3);
    Rect::from_corners(ax, ay, bx, by)
}

/// The rectangle a region's raster actually covers, in PDF user space.
///
/// The engine grows the asked region outward to whole device pixels at `scale`
/// (device pixels per point), so the picture is up to one pixel larger on each
/// side. Place a region picture at **this** rectangle: placed at the asked one
/// it is shrunk to fit, and content drifts from the overlays by up to a pixel.
///
/// Returns `region` unchanged where the engine would refuse the raster.
#[must_use]
pub fn rasterised_region(page: &Page, scale: f32, region: Rect) -> Rect {
    let Some(geometry) = pdfcer_render::region_base_geometry(page, scale, region) else {
        return region;
    };
    // `ctm64` maps user space to pixels of the region's own pixmap; its inverse
    // gives the pixmap's corners. The `f32` twin is too coarse at deep zoom.
    let m = geometry.ctm64;
    let det = m.sx * m.sy - m.kx * m.ky;
    if det == 0.0 || !det.is_finite() {
        return region;
    }
    let user = |px: f64, py: f64| {
        let (dx, dy) = (px - m.tx, py - m.ty);
        ((m.sy * dx - m.kx * dy) / det, (m.sx * dy - m.ky * dx) / det)
    };
    let (ax, ay) = user(0.0, 0.0);
    let (bx, by) = user(f64::from(geometry.width), f64::from(geometry.height));
    Rect::from_corners(ax, ay, bx, by)
}

/// Where a region's raster belongs on screen, given where the whole page would
/// have been drawn. Pass the [`rasterised_region`], not the asked one.
#[must_use]
pub fn region_on_screen(
    region: Rect,
    page_pts: (f32, f32),
    frame: PageFrame,
    page_screen: egui::Rect,
) -> egui::Rect {
    let (w, h) = (f64::from(page_pts.0), f64::from(page_pts.1));
    if w <= 0.0 || h <= 0.0 {
        return page_screen;
    }
    let sx = f64::from(page_screen.width()) / w;
    let sy = f64::from(page_screen.height()) / h;
    // Back to canvas space — the full inverse this time, not a lone y flip.
    let (cx0, cy0, cx1, cy1) = frame.canvas_box_of(region);
    let left = f64::from(page_screen.min.x) + cx0 * sx;
    let right = f64::from(page_screen.min.x) + cx1 * sx;
    let top = f64::from(page_screen.min.y) + cy0 * sy;
    let bottom = f64::from(page_screen.min.y) + cy1 * sy;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "an egui::Rect is f32; the narrowing is the boundary, and region_on_screen_deep exists for the zooms where it is not good enough" // ui-text-exempt: clippy lint justification, never displayed
    )]
    egui::Rect::from_min_max(
        egui::pos2(left as f32, top as f32),
        egui::pos2(right as f32, bottom as f32),
    )
}

/// Where a region's raster belongs on screen at **deep zoom**, computed from
/// the `f64` anchor rather than from the page's own screen rect.
///
/// # Why the other one stops working, and it is not the strip
///
/// [`region_on_screen`] derives its answer from `page_screen` — where the
/// WHOLE page would be drawn. At four billion percent that rect has a
/// magnitude around 10^12 screen pixels, where an `f32`'s spacing is **131,072
/// pixels**. The rect being drawn is about 1,400 pixels across.
///
/// So the precision is lost in an **intermediate a thousand times larger than
/// the result**. The page's full extent is computed, quantised to something
/// coarser than the whole window, and the region's position is then derived
/// from it — inheriting an error that never had to exist.
///
/// That is why the answer is neither a 32-bit strip nor a 64-bit one. Making
/// the strip `f64` would carry the huge number more precisely; **not forming
/// it** is better, costs nothing, and leaves one code path instead of two.
/// Every large magnitude is subtracted inside `f64` before anything narrows —
/// the same technique the engine's own deep-zoom commit describes as *"one
/// subtraction moved into f64"*, and the same one [`DeepAnchor`] itself uses.
///
/// [`DeepAnchor`]: crate::deepanchor::DeepAnchor
#[must_use]
pub fn region_on_screen_deep(
    region: Rect,
    frame: PageFrame,
    anchor: crate::deepanchor::DeepAnchor,
    zoom: f64,
    viewport_origin: egui::Pos2,
) -> egui::Rect {
    // PDF user space back to canvas space, then anchor-relative, then scaled.
    // The subtraction happens BEFORE the multiply, so nothing large is ever
    // formed.
    let to_screen = |cx: f64, cy: f64| {
        (
            f64::from(viewport_origin.x) + f64::from(anchor.screen.0) + (cx - anchor.page.0) * zoom,
            f64::from(viewport_origin.y) + f64::from(anchor.screen.1) + (cy - anchor.page.1) * zoom,
        )
    };
    let (cx0, cy0, cx1, cy1) = frame.canvas_box_of(region);
    let (x0, y0) = to_screen(cx0, cy0);
    let (x1, y1) = to_screen(cx1, cy1);
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the narrowing is the boundary to egui; the arithmetic above is what this function exists to keep in f64" // ui-text-exempt: clippy lint justification, never displayed
    )]
    egui::Rect::from_min_max(
        egui::pos2(x0 as f32, y0 as f32),
        egui::pos2(x1 as f32, y1 as f32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// US Letter, which is the page the operator's failure was on.
    const LETTER: (f32, f32) = (612.0, 792.0);

    /// An upright Letter page whose crop box starts at the origin — the shape
    /// every one of these tests assumed implicitly before O174.
    fn letter() -> PageFrame {
        PageFrame::upright(LETTER)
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

    /// The operator's A1 title-block drawing, whose `/MediaBox` is
    /// `[0 0 2383.937 1683.78]`. Neither edge is a whole number of points, and
    /// that is the entire reason the defect this fixture pins was invisible:
    /// **every other fixture in this repository measures a whole number**, so
    /// a ceiled extent and an exact extent were the same value everywhere the
    /// test suite could see.
    const A1_CROP: (f64, f64) = (2383.937, 1683.78);

    /// The ceiling `pdfcer_render::page_device_geometry` would have returned at
    /// scale 1 for [`A1_CROP`] — the value this module used to call the page's
    /// extent, kept so the tests can assert the extent is **not** it.
    const A1_CEILED: (f32, f32) = (2384.0, 1684.0);

    // =======================================================================
    // The extent and the conversion must describe the SAME rectangle
    // =======================================================================

    /// **The page's own crop box fills canvas space exactly** — it starts
    /// at the canvas origin and ends at [`PageFrame::extent_pts`].
    #[test]
    fn the_pages_own_box_fills_canvas_space_exactly() {
        let a1_box = Rect::from_corners(0.0, 0.0, A1_CROP.0, A1_CROP.1);
        // A fractional box that ALSO does not start at the origin, so a fix
        // that happened to work by assuming `llx == 0` is rejected too.
        let a1_offset = Rect::from_corners(12.5, 7.25, 12.5 + A1_CROP.0, 7.25 + A1_CROP.1);
        let mut cases: Vec<(String, PageFrame)> = frames()
            .into_iter()
            .map(|(name, frame, _)| (name.to_owned(), frame))
            .collect();
        for &rotate in &[0_u16, 90, 180, 270, 450] {
            cases.push((
                format!("A1 fractional, rotate {rotate}"),
                PageFrame::new(a1_box, rotate),
            ));
            cases.push((
                format!("A1 fractional offset crop, rotate {rotate}"),
                PageFrame::new(a1_offset, rotate),
            ));
        }
        for (name, frame) in cases {
            let (w, h) = frame.extent_pts();
            let (x0, y0, x1, y1) = frame.canvas_box_of(frame.crop());
            assert!(
                x0.abs() <= 1e-4 && y0.abs() <= 1e-4,
                "{name}: the page's own crop box must start at the canvas origin, got ({x0}, {y0})"
            );
            assert!(
                (x1 - f64::from(w)).abs() <= 1e-4 && (y1 - f64::from(h)).abs() <= 1e-4,
                "{name}: the page's own crop box ends at ({x1}, {y1}) but the page measures ({w}, {h}) — canvas space is two different rectangles"
            );
        }
    }

    /// **A page 1683.78 pt tall measures 1683.78, not 1684.**
    #[test]
    fn a_fractional_sheet_reports_its_fraction_not_the_pixmaps_ceiling() {
        let frame = PageFrame::new(Rect::from_corners(0.0, 0.0, A1_CROP.0, A1_CROP.1), 0);
        let (w, h) = frame.extent_pts();
        assert!(
            (f64::from(w) - A1_CROP.0).abs() <= 1e-3 && (f64::from(h) - A1_CROP.1).abs() <= 1e-3,
            "the A1 sheet measures ({w}, {h}); it is {A1_CROP:?} pt"
        );
        assert!(
            (w - A1_CEILED.0).abs() > 1e-3 && (h - A1_CEILED.1).abs() > 1e-3,
            "the extent came back as the pixmap's ceiling {A1_CEILED:?} — the defect is back"
        );
        // And the quarter turns swap the axes, fraction and all.
        let turned = PageFrame::new(Rect::from_corners(0.0, 0.0, A1_CROP.0, A1_CROP.1), 90);
        assert!(
            (f64::from(turned.extent_pts().0) - A1_CROP.1).abs() <= 1e-3,
            "a quarter turn must swap the axes"
        );
    }

    /// A degenerate crop box measures zero, never a negative — the contract
    /// `viewer::page_extent_pts`'s callers rely on when they reject a page
    /// rather than dividing by its size.
    #[test]
    fn an_inverted_crop_box_measures_zero_rather_than_negative() {
        let frame = PageFrame::new(
            Rect {
                llx: 500.0,
                lly: 400.0,
                urx: 100.0,
                ury: 50.0,
            },
            0,
        );
        assert_eq!(frame.extent_pts(), (0.0, 0.0));
    }

    // =======================================================================
    // O174 — the calibration against the OTHER SIDE of the boundary
    // =======================================================================

    /// **The engine rasterizes the rectangle the canvas asked for** — on
    /// every rotation, and on a crop box that does not start at the origin.
    #[test]
    fn the_engine_rasterizes_the_rectangle_the_canvas_asked_for() {
        // A window somewhere in the middle of the sheet, in canvas points.
        let visible = (300.0_f64, 220.0, 380.0, 275.0);
        for (name, frame, _extent) in frames() {
            let region = page_region(visible, frame);
            let geometry =
                pdfcer_render::region_base_geometry_of(frame.crop, frame.rotate, 1.0, region)
                    .unwrap_or_else(|| panic!("{name}: the engine refused the region {region:?}"));

            // What `region_for` actually asked for, in canvas space — the
            // quantised rect, not the raw one, because that is what was
            // converted.
            let (qx0, qy0, qx1, qy1) = crate::rasterstrategy::region_for(visible);

            // The engine grows each edge outward to a whole pixel, so every
            // edge is outside the asked one by less than a pixel.
            let outward = |by: f64| (-1e-3..1.0).contains(&by);
            assert!(
                outward(qx0 - f64::from(geometry.x0)) && outward(qy0 - f64::from(geometry.y0)),
                "{name}: the engine will rasterize from device ({}, {}) but the canvas is looking \
                 at ({qx0:.3}, {qy0:.3}) — the operator would be shown a different part of the \
                 page. region={region:?}",
                geometry.x0,
                geometry.y0
            );
            assert!(
                outward(f64::from(geometry.x0) + f64::from(geometry.width) - qx1)
                    && outward(f64::from(geometry.y0) + f64::from(geometry.height) - qy1),
                "{name}: the engine will make a {}×{} raster for a window that is {:.3}×{:.3} — \
                 the texture is drawn into a rect of the SECOND shape, so the picture comes out \
                 stretched. region={region:?}",
                geometry.width,
                geometry.height,
                qx1 - qx0,
                qy1 - qy0
            );
        }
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
    /// canvas point. The oracle is the engine's own page-to-pixel matrix.
    fn misplacement(page: &Page, scale: f32, asked: Rect, placed: Rect, at: (f64, f64)) -> f64 {
        let frame = PageFrame::of(page);
        let (w, h) = frame.extent_pts();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h) * scale);
        let shown = region_on_screen(placed, (w, h), frame, screen);
        let g = pdfcer_render::region_base_geometry(page, scale, asked).expect("a raster");
        let m = g.ctm64;
        let px = m.sx * at.0 + m.kx * at.1 + m.tx;
        let py = m.ky * at.0 + m.sy * at.1 + m.ty;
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

    /// A region the engine refuses keeps the asked rectangle.
    #[test]
    fn a_refused_region_keeps_the_rectangle_it_asked_for() {
        let page = sheet(Rect::from_corners(0.0, 0.0, 612.0, 792.0), 0, 1.0);
        let asked = Rect::from_corners(1.0, 1.0, 2.0, 2.0);
        assert_eq!(rasterised_region(&page, 0.0, asked), asked);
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
            let on_screen = region_on_screen(region, extent, frame, page_screen);
            let sx = f64::from(page_screen.width()) / f64::from(extent.0);
            let sy = f64::from(page_screen.height()) / f64::from(extent.1);
            let back = (
                (f64::from(on_screen.min.x) - f64::from(page_screen.min.x)) / sx,
                (f64::from(on_screen.min.y) - f64::from(page_screen.min.y)) / sy,
                (f64::from(on_screen.max.x) - f64::from(page_screen.min.x)) / sx,
                (f64::from(on_screen.max.y) - f64::from(page_screen.min.y)) / sy,
            );
            let wanted = crate::rasterstrategy::region_for(visible);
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

    /// **A turned page's region is inside the page it belongs to.**
    #[test]
    fn a_turned_pages_region_lands_inside_its_crop_box() {
        let frame = a591();
        // The middle of the canvas: x in 0..1224, y in 0..792.
        let region = page_region((600.0, 380.0, 660.0, 425.0), frame);
        assert!(
            region.llx >= 0.0
                && region.urx <= A591_CROP.0
                && region.lly >= 0.0
                && region.ury <= A591_CROP.1,
            "the region {region:?} is outside the 792 × 1224 crop box of the operator's own page \
             — that is O174: the engine rasterizes somewhere else, and the canvas shows blank \
             paper"
        );
    }

    /// **The rotation is not a no-op** — a guard against a future
    /// "simplification" that deletes the axis swap because two of the four
    /// arms look alike.
    #[test]
    fn a_quarter_turn_swaps_the_axes() {
        let upright = page_region(
            (600.0, 380.0, 660.0, 425.0),
            PageFrame::upright((1224.0, 792.0)),
        );
        let turned = page_region((600.0, 380.0, 660.0, 425.0), a591());
        assert!(
            (upright.llx - turned.llx).abs() > 100.0,
            "a 270° page must not produce the upright page's rectangle: {upright:?} vs {turned:?}"
        );
        // Width and height swap: 60 × 45 upright becomes 45 × 60 turned.
        assert!(
            (upright.width() - turned.height()).abs() < 0.01
                && (upright.height() - turned.width()).abs() < 0.01,
            "the turned rectangle should be the upright one with its axes swapped: {upright:?} vs \
             {turned:?}"
        );
    }

    /// **The y flip happens, and in the right direction.**
    #[test]
    fn looking_at_the_top_of_the_page_asks_for_the_pdf_top() {
        // A window near the page's top edge, in canvas space (y-down).
        let region = page_region((0.0, 0.0, 60.0, 45.0), letter());
        assert!(
            region.ury > f64::from(LETTER.1) * 0.9,
            "the top of the page is the PDF's high y: {region:?}"
        );
        // …and near the bottom asks for low y.
        let low = page_region((0.0, 747.0, 60.0, 792.0), letter());
        assert!(
            low.lly < f64::from(LETTER.1) * 0.2,
            "the bottom of the page is the PDF's low y: {low:?}"
        );
    }

    /// **The screen rect may extend past the page's own**, because the region
    /// carries overscan. Clamping it would stretch the texture, so this pins
    /// that it is left alone.
    #[test]
    fn the_screen_rect_may_reach_outside_the_page() {
        let page_screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(612.0, 792.0));
        // A window at the very top-left: the overscan reaches off the page.
        let region = page_region((0.0, 0.0, 60.0, 45.0), letter());
        let on_screen = region_on_screen(region, LETTER, letter(), page_screen);
        assert!(
            on_screen.min.x < page_screen.min.x || on_screen.min.y < page_screen.min.y,
            "overscan should reach outside the page: {on_screen:?}"
        );
    }

    // =======================================================================
    // Where the SHARP picture ends and the blurry one begins
    // =======================================================================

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
                let paint = region_on_screen(region, extent, frame, page_screen);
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
        let origin = egui::pos2(0.0, 0.0);
        for (name, frame, _extent) in frames() {
            let region = page_region((300.0, 400.0, 300.1, 400.1), frame);
            let (cx0, cy0, _, _) = frame.canvas_box_of(region);
            for zoom in [1.0e6_f64, 1.0e8, 4.3e9, 1.0e11] {
                let anchor = crate::deepanchor::DeepAnchor {
                    page: (cx0, cy0),
                    screen: (0.0, 0.0),
                };
                let r = region_on_screen_deep(region, frame, anchor, zoom, origin);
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

    /// A degenerate page yields the page's own rect rather than a division by
    /// zero — the canvas then draws as it always did.
    #[test]
    fn a_degenerate_page_falls_back_to_the_page_rect() {
        let page_screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        let region = Rect::from_corners(0.0, 0.0, 10.0, 10.0);
        assert_eq!(
            region_on_screen(region, (0.0, 0.0), letter(), page_screen),
            page_screen
        );
    }
}
