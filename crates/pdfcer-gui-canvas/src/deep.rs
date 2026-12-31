//! # `canvas::deep` — everything the canvas does about the `f64` position tier
//!
//! While the content extent `longest_page_pt × zoom` stays under
//! [`pdfcer_gui_base::viewer::ceiling::SUB_PIXEL_CONTENT_EXTENT`] the scroll
//! offset holds the view; above it there is nothing for a scroll bar to
//! usefully address, and [`pdfcer_gui_base::viewer::deep::DeepAnchor`] holds a
//! page point and the screen point it sits under.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/deep.md`.

use pdfcer_gui_foundation::pagespace::{PagePt, PageVec, page_vec};

use crate::scrollpos::StripFrame;
use crate::tool::CanvasTool;
use crate::trace;
use crate::zoom;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;
use pdfcer_gui_base::viewer::deep::DeepAnchor;
use pdfcer_gui_base::viewgeometry as geometry;
use pdfcer_gui_touch::hand::{pan_delta, pointer_on_canvas};

/// Maintain the anchor for this frame, and hand its position back to the
/// scroll offset on the frame that leaves the tier.
///
/// Called once per frame before the scroll area is built, with `deep` already
/// decided by [`pdfcer_gui_base::viewer::deep_position_needed`]. Returns the
/// **strip** scroll offset that continues where the anchor left off, and
/// `Some` only on the frame that has just dropped below the threshold.
pub(super) fn track(
    ui: &egui::Ui,
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    strip: &StripFrame,
    active_tool: CanvasTool,
    deep: bool,
) -> Option<PageVec> {
    follow_page(doc, layout, strip);
    if deep {
        // Consumed unconditionally, not only when seeding: an anchor left
        // pending would fire on whatever frame next drops below the threshold.
        let landed = landed_anchor(ui, doc, layout, strip);
        doc.frame.deep_anchor = Some(
            landed
                .or_else(|| restated(ui, doc, strip))
                .unwrap_or_else(|| strip.anchor_at(doc.frame.last_scroll_offset)),
        );
        doc.frame.deep_zoom = Some(strip.zoom);
        steer(ui, doc, strip.zoom, active_tool);
        settle(doc, strip);
        return None;
    }
    doc.frame.deep_anchor?;
    let leaving = landed_anchor(ui, doc, layout, strip).or_else(|| restated(ui, doc, strip));
    doc.frame.deep_anchor = None;
    doc.frame.deep_zoom = None;
    leaving
        .map(|anchor| strip.offset_of(anchor))
        .filter(|o| o.is_finite())
}

/// Confine the anchor to what the view can place, and say on which axes it
/// had to be. Called after every mover has had the frame: what can be out of
/// range is the placement, and it is only final then. The scroll offset is kept
/// equal to what the anchor shows, so a reader of it need not know the tier.
fn settle(doc: &mut OpenDoc, strip: &StripFrame) {
    let (cx, cy) = confine(doc, strip);
    if let Some(anchor) = doc.frame.deep_anchor {
        doc.frame.last_scroll_offset = strip.offset_of(anchor);
    }
    trace::confined(cx, cy);
}

/// Move the anchor so the view sits at the strip scroll offset `offset`: how a
/// reveal, a destination, a fit or a page change is honoured inside the tier.
pub(super) fn jump(doc: &mut OpenDoc, strip: &StripFrame, offset: PageVec) {
    doc.frame.deep_anchor = Some(strip.anchor_at(offset));
    settle(doc, strip);
}

/// Restate the anchor about the page that is current now, when a click has
/// moved the current page without moving the view.
fn follow_page(doc: &mut OpenDoc, layout: &viewer::strip::Strip, strip: &StripFrame) {
    let from = std::mem::replace(&mut doc.frame.deep_page, strip.current);
    if from != strip.current
        && let Some(anchor) = doc.frame.deep_anchor
        && let Some(old) = layout.rect_of(from)
    {
        let shift = old.min - strip.current_min;
        doc.frame.deep_anchor = Some(anchor.about_page(shift.tuple(), strip.zoom));
    }
}

/// The anchor a zoom that has landed asks for, about the current page.
fn landed_anchor(
    ui: &egui::Ui,
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    strip: &StripFrame,
) -> Option<DeepAnchor> {
    let landed = zoom::consume_anchor(ui.ctx(), doc)?;
    let shift = layout
        .rect_of(landed.page)
        .map_or(PageVec::ZERO, |r| r.min - strip.current_min);
    let anchor = DeepAnchor {
        page: landed.at.tuple(),
        screen: landed.screen,
    };
    Some(anchor.about_page(shift.tuple(), strip.zoom))
}

/// The anchor already held, restated about the pointer (or the middle of the
/// view) when the zoom moved without arming one.
fn restated(ui: &egui::Ui, doc: &OpenDoc, strip: &StripFrame) -> Option<DeepAnchor> {
    let anchor = doc.frame.deep_anchor?;
    match doc.frame.deep_zoom {
        Some(prev)
            if prev.is_finite() && prev > 0.0 && (prev - strip.zoom).abs() > f64::EPSILON =>
        {
            let region = ui.available_rect_before_wrap();
            let at = ui
                .input(|i| i.pointer.latest_pos())
                .filter(|p| region.contains(*p))
                .map_or((strip.vp.x / 2.0, strip.vp.y / 2.0), |p| {
                    PageVec::from(p - region.min).tuple()
                });
            Some(anchor.zoomed_about(at, prev))
        }
        _ => Some(anchor),
    }
}

/// Pan and wheel move the anchor: the scroll area has nothing to scroll here.
fn steer(ui: &egui::Ui, doc: &mut OpenDoc, zoom: f64, active_tool: CanvasTool) {
    let Some(mut moved) = doc.frame.deep_anchor else {
        return;
    };
    if let Some(pan) = pan_delta(ui, active_tool.pans_with_primary()) {
        moved = moved.panned((pan.x, pan.y), zoom);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    let wheel = ui.input(|i| i.smooth_scroll_delta);
    if wheel != egui::Vec2::ZERO && pointer_on_canvas(ui) {
        moved = moved.panned((wheel.x, wheel.y), zoom);
    }
    doc.frame.deep_anchor = Some(moved);
}

/// Pull the anchor back into [`geometry::visible_origin_range`], returning
/// which axes moved. `page` is adjusted and `screen` is not: `screen` is where
/// the pointer is.
///
/// `max` then `min` rather than `clamp`, which panics on an inverted range.
fn confine(doc: &mut OpenDoc, strip: &StripFrame) -> (bool, bool) {
    let Some(anchor) = doc.frame.deep_anchor else {
        return (false, false);
    };
    if !(strip.zoom.is_finite() && strip.zoom > 0.0) {
        return (false, false);
    }
    let axis = |page: f64, screen: f64, org: f64, size: f64, viewport: f64, over: f64| {
        let (lo, hi) = geometry::visible_origin_range(size, viewport, over);
        let u = page * strip.zoom + org - screen;
        if u < lo || u > hi {
            ((u.max(lo).min(hi) + screen - org) / strip.zoom, true)
        } else {
            (page, false)
        }
    };
    let (at, screen) = (anchor.page, anchor.screen);
    let (min, size, vp, over) = (strip.current_min, strip.size, strip.vp, strip.overhang);
    let (x, moved_x) = axis(at.0, screen.0, min.x, size.x, vp.x, over.x);
    let (y, moved_y) = axis(at.1, screen.1, min.y, size.y, vp.y, over.y);
    if moved_x || moved_y {
        doc.frame.deep_anchor = Some(DeepAnchor {
            page: (x, y),
            screen,
        });
    }
    (moved_x, moved_y)
}

impl StripFrame {
    /// The strip point at the viewport's top-left under `anchor`.
    pub(super) fn seen_from(&self, anchor: DeepAnchor) -> PagePt {
        self.current_min + PageVec::from(anchor.page) * self.zoom - PageVec::from(anchor.screen)
    }

    /// The strip scroll offset that shows what `anchor` shows.
    pub(super) fn offset_of(&self, anchor: DeepAnchor) -> PageVec {
        self.seen_from(anchor).to_vec() + self.margin()
    }

    /// The anchor that shows what the strip scroll offset `offset` shows: the
    /// inverse of [`Self::offset_of`].
    fn anchor_at(&self, offset: PageVec) -> DeepAnchor {
        let seen = (offset - self.margin()).to_pt() - self.current_min;
        DeepAnchor {
            page: (seen / self.zoom).tuple(),
            screen: (0.0, 0.0),
        }
    }

    /// Where the strip starts in the scroll content.
    fn margin(&self) -> PageVec {
        page_vec(
            geometry::strip_margin(self.size.x, self.vp.x, self.overhang.x),
            geometry::strip_margin(self.size.y, self.vp.y, self.overhang.y),
        )
    }
}
