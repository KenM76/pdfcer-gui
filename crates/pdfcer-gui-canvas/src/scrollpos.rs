//! # `canvas::scrollpos` — where the strip is, to the pixel, at any scroll
//!
//! `egui` keeps a scroll offset in `f32`, which steps by whole pixels once a
//! long document is zoomed in. This module keeps the offset in `f64`, gives
//! the scroll area a rounded copy each frame, takes back only the change the
//! scroll area made to it, and places the pages from its own number.
//!
//! Design: `docs/modules/pdfcer-gui-canvas/scrollpos.md`.

use egui::Vec2;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::viewer::deep::DeepAnchor;
use pdfcer_gui_base::viewgeometry as geometry;
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, PageVec, page_vec};

/// One frame's strip geometry, in logical points.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StripFrame {
    /// The current page, and its top-left corner in the strip.
    pub current: usize,
    pub current_min: PagePt,
    /// The whole strip's drawn size.
    pub size: PageVec,
    /// The viewport, measured before the scroll area is built.
    pub vp: PageVec,
    /// How far the current page's ink overhangs its sheet.
    pub overhang: PageVec,
    pub zoom: f64,
}

/// Where this frame's strip is drawn.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placed {
    /// The viewport's top-left corner on screen.
    view_min: (f64, f64),
    /// The strip's top-left corner, measured from `view_min`.
    strip_min: PageVec,
    /// Set in the deep tier, where every page is placed from the anchor.
    anchor: Option<DeepAnchor>,
    current_min: PagePt,
    zoom: f32,
}

impl Placed {
    /// The strip placed for a scroll offset. `avail` is the room inside the
    /// scroll area. The content's corner is rounded to a physical pixel, as
    /// `egui` rounds its own, so text in a page's picture stays sharp.
    pub(crate) fn scrolled(
        strip: &StripFrame,
        offset: PageVec,
        view_min: egui::Pos2,
        avail: Vec2,
        pixels_per_point: f32,
        zoom: f32,
    ) -> Self {
        let axis = |view: f32, offset: f64, size: f64, vp: f64, avail: f32, over: f64| {
            let content = snapped(f64::from(view) - offset, pixels_per_point);
            content - f64::from(view)
                + geometry::strip_origin_offset(size, vp, f64::from(avail), over)
        };
        let (size, vp, over) = (strip.size, strip.vp, strip.overhang);
        Self {
            view_min: (view_min.x.into(), view_min.y.into()),
            strip_min: page_vec(
                axis(view_min.x, offset.x, size.x, vp.x, avail.x, over.x),
                axis(view_min.y, offset.y, size.y, vp.y, avail.y, over.y),
            ),
            anchor: None,
            current_min: strip.current_min,
            zoom,
        }
    }

    /// The strip placed by the deep tier's anchor.
    pub(crate) fn anchored(
        strip: &StripFrame,
        anchor: DeepAnchor,
        view_min: egui::Pos2,
        zoom: f32,
    ) -> Self {
        Self {
            view_min: (view_min.x.into(), view_min.y.into()),
            strip_min: -strip.seen_from(anchor).to_vec(),
            anchor: Some(anchor),
            current_min: strip.current_min,
            zoom,
        }
    }

    /// The mapping of the page whose strip rectangle is `rect`. In the deep
    /// tier it is stated about the anchor, so no term is as large as the strip.
    pub(crate) fn map(&self, rect: PageRect, extent: (f32, f32)) -> PageMapping {
        let (origin_page, at) = match self.anchor {
            Some(anchor) => (
                PagePt::from(anchor.page) + (self.current_min - rect.min) / f64::from(self.zoom),
                PageVec::from(anchor.screen),
            ),
            None => (PagePt::ZERO, self.strip_min + rect.min.to_vec()),
        };
        PageMapping::at(
            origin_page,
            (self.view_min.0 + at.x, self.view_min.1 + at.y),
            extent,
            self.zoom,
        )
    }

    /// What of the strip is on screen.
    pub(crate) fn visible(&self, avail: Vec2) -> PageRect {
        PageRect::from_min_size((-self.strip_min).to_pt(), avail.into())
    }
}

/// `v` on the pixel grid `egui` puts scroll content on: a physical pixel, then
/// its own 1/32-point grid.
fn snapped(v: f64, pixels_per_point: f32) -> f64 {
    let ppp = f64::from(pixels_per_point);
    ((v * ppp).round() / ppp * 32.0).round() / 32.0
}

/// The scroll offset after the scroll area has run: `given` was handed over as
/// `f32` and came back as `returned`, so the difference is what a scroll bar
/// or a scroll-to-widget did. A difference within `f32` rounding is nothing.
pub(crate) fn adopt(given: PageVec, returned: Vec2, strip: &StripFrame) -> PageVec {
    let axis = |given: f64, returned: f32, size: f64, vp: f64, over: f64| {
        let handed = given as f32;
        let moved = f64::from(returned) - f64::from(handed);
        let noise = f64::from(handed.abs()) * f64::from(f32::EPSILON) * 4.0;
        let next = if moved.abs() <= noise {
            given
        } else {
            given + moved
        };
        next.min(geometry::content_extent(size, vp, over) - vp)
            .max(0.0)
    };
    let (size, vp, over) = (strip.size, strip.vp, strip.overhang);
    page_vec(
        axis(given.x, returned.x, size.x, vp.x, over.x),
        axis(given.y, returned.y, size.y, vp.y, over.y),
    )
}

/// Scroll by the wheel, under `egui`'s own rule for when a scroll area takes
/// it: the pointer is over `area`, nothing is being dragged, and the axis has
/// room in that direction. What is used is taken from the input, so an outer
/// surface does not scroll as well.
pub(crate) fn wheel(
    ui: &egui::Ui,
    area: egui::Rect,
    offset: PageVec,
    strip: &StripFrame,
) -> PageVec {
    if !ui.is_enabled() || !ui.rect_contains_pointer(area) || ui.ctx().dragged_id().is_some() {
        return offset;
    }
    let delta = ui.input(|i| i.smooth_scroll_delta);
    let axis = |at: f64, delta: f32, size: f64, vp: f64, over: f64| {
        let end = (geometry::content_extent(size, vp, over) - vp).max(0.0);
        let room = (at > 0.0 && delta > 0.0) || (at < end && delta < 0.0);
        room.then(|| (at - f64::from(delta)).min(end).max(0.0))
    };
    let (size, vp, over) = (strip.size, strip.vp, strip.overhang);
    let x = axis(offset.x, delta.x, size.x, vp.x, over.x);
    let y = axis(offset.y, delta.y, size.y, vp.y, over.y);
    if x.is_some() || y.is_some() {
        ui.input_mut(|i| {
            if x.is_some() {
                i.smooth_scroll_delta.x = 0.0;
            }
            if y.is_some() {
                i.smooth_scroll_delta.y = 0.0;
            }
        });
        ui.ctx().request_repaint();
    }
    page_vec(x.unwrap_or(offset.x), y.unwrap_or(offset.y))
}

/// Hand the scroll area its copy of `offset`.
pub(crate) fn handed(offset: PageVec) -> Vec2 {
    egui::vec2(offset.x as f32, offset.y as f32)
}

/// The scroll offset that puts `at`, a point of the page drawn at `rect`,
/// under the viewport-relative screen point `screen`.
pub(crate) fn holding(
    strip: &StripFrame,
    rect: PageRect,
    at: PagePt,
    screen: (f64, f64),
) -> PageVec {
    let want = rect.min.to_vec() + at.to_vec() * strip.zoom - PageVec::from(screen);
    let (size, vp, over) = (strip.size, strip.vp, strip.overhang);
    page_vec(
        geometry::strip_to_scroll(want.x, size.x, vp.x, over.x),
        geometry::strip_to_scroll(want.y, size.y, vp.y, over.y),
    )
}

#[cfg(test)]
mod tests;
