//! # `deepanchor` — where the view is, when the scroll offset can no longer say
//!
//! `OPERATOR_REQUESTS.md` **O24**, step 2. The operator:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/deepanchor.md`.

/// Where the view is, expressed so that precision does not decay with zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeepAnchor {
    /// The page-space point held under [`Self::screen`], in PDF points from the
    /// page's top-left, y-down — canvas space, matching
    /// `pdfcer_gui_base::canvasmapping`.
    pub page: (f64, f64),
    /// Where in the window that point sits, in logical points from the
    /// viewport's top-left.
    pub screen: (f64, f64),
}

impl DeepAnchor {
    /// The anchor that puts the page's top-left corner at the viewport's
    /// top-left — the state a document opens in.
    #[must_use]
    pub const fn origin() -> Self {
        Self {
            page: (0.0, 0.0),
            screen: (0.0, 0.0),
        }
    }

    /// Where a page point lands in the window at `zoom`.
    #[must_use]
    pub fn to_screen(&self, point: (f64, f64), zoom: f64) -> (f32, f32) {
        let dx = (point.0 - self.page.0) * zoom;
        let dy = (point.1 - self.page.1) * zoom;
        ((self.screen.0 + dx) as f32, (self.screen.1 + dy) as f32)
    }

    /// Which page point is under a window point at `zoom`.
    #[must_use]
    pub fn to_page(&self, screen: (f64, f64), zoom: f64) -> (f64, f64) {
        if !zoom.is_finite() || zoom <= 0.0 {
            return self.page;
        }
        let dx = (screen.0 - self.screen.0) / zoom;
        let dy = (screen.1 - self.screen.1) / zoom;
        (self.page.0 + dx, self.page.1 + dy)
    }

    /// Pan by a window-space delta: the content follows the hand.
    #[must_use]
    pub fn panned(&self, delta: (f32, f32), zoom: f64) -> Self {
        if !zoom.is_finite() || zoom <= 0.0 {
            return *self;
        }
        Self {
            page: (
                self.page.0 - f64::from(delta.0) / zoom,
                self.page.1 - f64::from(delta.1) / zoom,
            ),
            screen: self.screen,
        }
    }

    /// Zoom about a window point, holding whatever page point is under it.
    #[must_use]
    pub fn zoomed_about(&self, at: (f64, f64), from_zoom: f64) -> Self {
        Self {
            page: self.to_page(at, from_zoom),
            screen: at,
        }
    }

    /// The page-local scroll offset that reproduces this placement: the
    /// hand-over back to the scroll area, and the current position every
    /// scroll request is measured from while the anchor is in charge.
    ///
    /// `display` is the anchored page's drawn size and `viewport` the scroll
    /// viewport's. `None` for a zoom that describes no placement; a `NaN`
    /// offset would blank the canvas.
    #[must_use]
    pub fn page_local_offset(
        &self,
        display: (f64, f64),
        viewport: (f64, f64),
        zoom: f64,
    ) -> Option<(f64, f64)> {
        if !zoom.is_finite() || zoom <= 0.0 {
            return None;
        }
        let axis = |page: f64, screen: f64, display: f64, viewport: f64| {
            let out = crate::viewgeometry::margin(display, viewport) + page * zoom - screen;
            out.is_finite().then_some(out)
        };
        Some((
            axis(self.page.0, self.screen.0, display.0, viewport.0)?,
            axis(self.page.1, self.screen.1, display.1, viewport.1)?,
        ))
    }

    /// The same placement stated about another page of the strip, where
    /// `shift` is this page's strip origin less the other's, in logical
    /// points.
    #[must_use]
    pub fn about_page(&self, shift: (f64, f64), zoom: f64) -> Self {
        if !zoom.is_finite() || zoom <= 0.0 {
            return *self;
        }
        Self {
            page: (self.page.0 + shift.0 / zoom, self.page.1 + shift.1 / zoom),
            screen: self.screen,
        }
    }

    /// The page-space rectangle visible in a viewport of `size` at `zoom` —
    /// what `pdfcer_gui_render::rasterstrategy`'s region tier asks the renderer for.
    ///
    /// Returned as `(x0, y0, x1, y1)` in canvas space. Degenerate input yields
    /// a degenerate rect rather than a panic; the caller's own guards refuse it.
    #[must_use]
    pub fn visible_rect(&self, size: (f64, f64), zoom: f64) -> (f64, f64, f64, f64) {
        let top_left = self.to_page((0.0, 0.0), zoom);
        let bottom_right = self.to_page(size, zoom);
        (top_left.0, top_left.1, bottom_right.0, bottom_right.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The zooms this module exists for, as multipliers.
    const DEEP: [f64; 4] = [1_000.0, 100_000.0, 1_000_000.0, 10_000_000.0];

    /// **A page point round-trips through the screen at every depth.**
    #[test]
    fn a_page_point_survives_the_round_trip_at_every_depth() {
        let anchor = DeepAnchor {
            page: (812.5, 431.25),
            screen: (400.0, 300.0),
        };
        for zoom in DEEP {
            for probe in [(812.5, 431.25), (812.6, 431.3), (800.0, 420.0)] {
                let screen = anchor.to_screen(probe, zoom);
                let back = anchor.to_page((screen.0.into(), screen.1.into()), zoom);
                // A tenth of a point, or what an `f32` holds that far out.
                let far = f64::from(screen.0.abs().max(screen.1.abs()));
                let tol = (far * f64::from(f32::EPSILON)).max(0.1) / zoom;
                assert!(
                    (back.0 - probe.0).abs() < tol && (back.1 - probe.1).abs() < tol,
                    "zoom {zoom}: {probe:?} -> {screen:?} -> {back:?}"
                );
            }
        }
    }

    /// **Zooming about a point holds that point still** — the operation the
    /// module exists for, asserted as the invariant rather than as an offset.
    #[test]
    fn zooming_about_a_point_leaves_it_under_the_cursor() {
        let anchor = DeepAnchor {
            page: (100.0, 200.0),
            screen: (0.0, 0.0),
        };
        let cursor = (640.0_f64, 480.0);

        for &from in &DEEP {
            let under_before = anchor.to_page(cursor, from);
            let zoomed = anchor.zoomed_about(cursor, from);

            // At ANY new zoom the same page point is still under the cursor,
            // because the anchor now names it directly.
            for &to in &DEEP {
                let landed = zoomed.to_screen(under_before, to);
                assert!(
                    (f64::from(landed.0) - cursor.0).abs() < 0.01
                        && (f64::from(landed.1) - cursor.1).abs() < 0.01,
                    "from {from} to {to}: {landed:?} should be {cursor:?}"
                );
            }
        }
    }

    /// **A pan of one screen pixel moves the view by one screen pixel**, at
    /// depths where the `f32` offset moves by sixteen or by nothing.
    ///
    /// This is the defect step 2 removes, stated positively.
    #[test]
    fn a_one_pixel_pan_moves_exactly_one_pixel_at_ten_million_percent() {
        let zoom = 100_000.0_f64; // 10,000,000 %
        let anchor = DeepAnchor {
            page: (5_000.0, 4_000.0),
            screen: (0.0, 0.0),
        };
        let probe = anchor.to_page((100.0, 100.0), zoom);

        let panned = anchor.panned((1.0, 0.0), zoom);
        let moved = panned.to_screen(probe, zoom);

        // The probe was at x=100; after panning right by one pixel it is at 101.
        assert!(
            (moved.0 - 101.0).abs() < 0.01,
            "a one-pixel pan should move the content one pixel: {moved:?}"
        );
        assert!((moved.1 - 100.0).abs() < 0.01, "y must not drift");
    }

    /// The pan sign follows the hand — dragging right moves the page right.
    #[test]
    fn panning_right_moves_the_page_right() {
        let anchor = DeepAnchor::origin();
        let zoom = 2.0;
        let probe = (10.0, 10.0);
        let before = anchor.to_screen(probe, zoom);
        let after = anchor.panned((50.0, 0.0), zoom).to_screen(probe, zoom);
        assert!(
            after.0 > before.0,
            "dragging right must move the content right: {before:?} -> {after:?}"
        );
    }

    /// The visible rect is the window mapped back into the page, and it shrinks
    /// as the zoom rises — which is what makes the region raster stay small.
    #[test]
    fn the_visible_rect_shrinks_as_the_zoom_rises() {
        let anchor = DeepAnchor::origin();
        let size = (800.0_f64, 600.0);

        let shallow = anchor.visible_rect(size, 1.0);
        let deep = anchor.visible_rect(size, 1_000.0);

        let w = |r: (f64, f64, f64, f64)| r.2 - r.0;
        assert!((w(shallow) - 800.0).abs() < 0.01);
        assert!(
            w(deep) < w(shallow) / 100.0,
            "at 100,000% the window covers a thousandth of the page: {deep:?}"
        );
    }

    /// Degenerate zoom is refused rather than propagated — an infinity or a
    /// zero here would reach a scroll extent and blank the canvas, which is the
    /// failure `canvas::geometry`'s guards exist for.
    #[test]
    fn a_degenerate_zoom_leaves_the_anchor_alone() {
        let anchor = DeepAnchor {
            page: (7.0, 9.0),
            screen: (1.0, 2.0),
        };
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(anchor.to_page((10.0, 10.0), bad), anchor.page);
            assert_eq!(anchor.panned((5.0, 5.0), bad), anchor);
        }
    }
}
