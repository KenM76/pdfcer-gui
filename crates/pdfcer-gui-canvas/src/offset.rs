//! # `canvas::offset` — who decides where the view is, this frame
//!
//!
//! ## The ranking, and why it is the whole of the subject
//!
//! Every source below can be right on the same frame, and the order is the
//! only thing standing between them. Highest first:
//!
//! | # | source | why it outranks the one below |
//! |---|---|---|
//! | 1 | **the deep tier's forced zero** | above the threshold the content IS the viewport, so zero is the only valid offset. Not a preference — anything else is a frame that renders a different part of the page |
//! | 2 | **the hand-over out of the deep tier** | this frame is the one that left it, and the `f64` anchor holds the position the `f32` machinery is about to inherit |
//! | 3 | **a fit command's placement** | the operator's most recent explicit instruction about the view. It also SPENDS a pending zoom anchor: a wheel anchor armed a frame earlier says "hold this page point", and a fit has just decided the page goes somewhere else |
//! | 4 | **an anchored zoom** | the whole point of the anchor is that one page point does not move as the zoom does |
//! | 5 | **a find reveal** | the operator asked to be taken somewhere, and a one-shot navigation outranks nothing else in flight |
//! | 6 | **a point destination's scroll** | the same argument as the reveal, and one more: it must outrank the page-change scroll below, which would otherwise satisfy the destination's page turn without visiting the point. O200 |
//! | 7 | **a Tab ring's minimal reveal** | below the destination because a link the operator clicked outranks a focus move they tabbed to, and above the page-change scroll for the destination's own reason: a cross-page Tab raises a page command, and letting that park the view at the top of the sheet would leave the field unvisited. O204 |
//! | 8 | **a page command's scroll** | under a continuous mode a page command has to scroll the strip to the page it named, and that is a one-shot the operator asked for |
//! | 9 | **a middle-drag pan** | a live gesture — and it is LAST for the reason it wins anyway: it re-arms itself on the next frame, while every one-shot above it is spent once |
//!
//! ## Why it returns an offset instead of configuring the area
//!
//! So the `ScrollArea` is built in exactly one place. A procedure that both
//! decided and applied would make "which branch won?" answerable only by
//! reading the whole chain, and the frame where two branches both applied
//! would look identical to the frame where the right one did.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/offset.md`.

use crate::scrollpos::{StripFrame, holding};
use crate::tool::CanvasTool;
use crate::{deep, zoom};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;
use pdfcer_gui_base::viewgeometry as geometry;
use pdfcer_gui_foundation::pagespace::{PageRect, PageVec, page_vec};
use pdfcer_gui_touch::{hand::pan_delta, pages::Pages};

/// What the frame knows when the view is placed. Rectangles are in the strip.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    /// Whether the `f64` anchor holds the view this frame.
    pub deep: bool,
    /// The strip offset the anchor hands back, on the frame that leaves the
    /// deep tier.
    pub handover: Option<PageVec>,
    /// A fit command's or a resize's placement, already taken from the
    /// document.
    pub fit_placement: Option<crate::fit::Placed>,
    pub current_rect: PageRect,
    /// The current page's row: the page itself, or its spread.
    pub row_rect: PageRect,
    pub strip: StripFrame,
    /// The ink overhang the scroll offset was last stated with.
    pub previous_overhang: PageVec,
}

impl Frame {
    /// The strip offset for `local`, an offset stated about the page (or row)
    /// at `rect` alone.
    fn strip_offset_in(&self, rect: PageRect, local: (f64, f64)) -> PageVec {
        geometry::strip_offset(
            local,
            rect.min.tuple(),
            self.strip.size.tuple(),
            rect.size().tuple(),
            self.strip.vp.tuple(),
            self.strip.overhang.tuple(),
        )
        .into()
    }

    /// The strip offset that puts the middle of the viewport at `frac` of
    /// `rect`.
    fn centred(&self, rect: PageRect, frac: (f64, f64)) -> PageVec {
        let vp = self.strip.vp;
        let local = geometry::offset_holding_anchor_at(
            frac,
            (vp / 2.0).tuple(),
            rect.size().tuple(),
            vp.tuple(),
        );
        self.strip_offset_in(rect, local)
    }
}

/// The frame a newly opened document's view is seeded on: the first one whose
/// viewport has been measured.
pub(super) const SEED_FRAME: u8 = 1;

/// Who placed the view, and where.
pub(super) struct Decision {
    /// The strip scroll offset, or `None` to leave the view where it is.
    pub offset: Option<PageVec>,
    /// The winner's name, for the trace.
    pub source: &'static str,
}

impl Decision {
    /// Nobody asked for the view to move.
    pub(super) const NONE: Self = Self {
        offset: None,
        source: "none",
    };

    #[must_use]
    fn won(source: &'static str, offset: PageVec) -> Self {
        Self {
            offset: Some(offset),
            source,
        }
    }
}

/// Decide where the view sits this frame: one ranked list, first asker wins.
///
/// In the deep tier the ranked requests are honoured too, by moving the
/// anchor; panning is not, because [`deep::track`] has already applied it.
pub(super) fn decide(
    ui: &egui::Ui,
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    active_tool: CanvasTool,
    frame: Frame,
) -> Decision {
    let strip = frame.strip;
    let rebase = (doc.canvas_frames > SEED_FRAME && !frame.deep && frame.handover.is_none())
        .then(|| {
            rebased(
                doc.frame.last_scroll_offset,
                strip.vp,
                frame.previous_overhang,
                strip.overhang,
            )
        })
        .flatten();
    let now = frame
        .handover
        .or(rebase)
        .unwrap_or(doc.frame.last_scroll_offset);
    // Read every frame: it follows the finger whoever wins below.
    let hand = Pages::begin(
        ui.ctx(),
        doc.prefs.flick_glide,
        doc.serial,
        strip.size,
        strip.vp,
        strip.overhang,
        geometry::pasteboard,
    );
    if let Some(placed) = frame.fit_placement {
        // The fit has decided; an anchor armed by the same command would fire
        // on the next frame that zooms.
        let _ = zoom::consume_anchor(ui.ctx(), doc);
        let (rect, local) = match placed {
            crate::fit::Placed::Page(local) => (frame.current_rect, local),
            crate::fit::Placed::Row(local) => (frame.row_rect, local),
        };
        return honour(doc, &frame, "fit", frame.strip_offset_in(rect, local));
    }
    if let Some(offset) = frame.handover {
        return Decision::won("handover", offset);
    }
    if !frame.deep
        && let Some(held) = zoom::consume_anchor(ui.ctx(), doc)
    {
        let rect = layout.rect_of(held.page).unwrap_or(frame.current_rect);
        return Decision::won("zoom-anchor", holding(&strip, rect, held.at, held.screen));
    }
    if let Some((source, offset)) = requested(doc, layout, &frame, now) {
        return honour(doc, &frame, source, offset);
    }
    if frame.deep {
        return Decision::won("deep", doc.frame.last_scroll_offset);
    }
    if let Some(pan) = pan_delta(ui, active_tool.pans_with_primary()) {
        let otherwise = geometry::pan_offset(
            now.tuple(),
            PageVec::from(pan).tuple(),
            strip.size.tuple(),
            strip.vp.tuple(),
            strip.overhang.tuple(),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        return Decision::won("pan", hand.pan(now, pan, otherwise.into()));
    }
    if let Some(to) = hand.fling(now) {
        return Decision::won("fling", to);
    }
    if doc.canvas_frames == SEED_FRAME {
        return Decision::won("open-seed", frame.centred(frame.row_rect, (0.5, 0.5)));
    }
    rebase.map_or(Decision::NONE, |o| Decision::won("overhang-rebase", o))
}

/// Give a request its offset, in whichever tier holds the view.
fn honour(doc: &mut OpenDoc, frame: &Frame, source: &'static str, offset: PageVec) -> Decision {
    if frame.deep {
        deep::jump(doc, &frame.strip, offset);
        return Decision::won("deep", doc.frame.last_scroll_offset);
    }
    Decision::won(source, offset)
}

/// The commands that name a place to go, in rank order: a find result, a
/// destination, a minimal reveal, the remembered view of a reopened document,
/// and a page change. `now` is the strip offset the view is at.
///
/// Each one settles the page tracker, so that arriving is not read as a second
/// request to scroll to the page.
fn requested(
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    frame: &Frame,
    now: PageVec,
) -> Option<(&'static str, PageVec)> {
    let vp = frame.strip.vp.tuple();
    let display = frame.current_rect.size().tuple();
    let to_strip = |local: (f64, f64)| frame.strip_offset_in(frame.current_rect, local);
    if let Some(local) = pdfcer_gui_find::take_reveal_offset(doc, display, vp) {
        doc.tracked_page = doc.view.page_index;
        return Some(("reveal", to_strip(local)));
    }
    if let Some(offset) =
        crate::destscroll::take_dest_scroll_offset(doc, display, vp, now, &to_strip)
    {
        doc.tracked_page = doc.view.page_index;
        return Some(("dest-scroll", offset));
    }
    if let Some(offset) = crate::minreveal::take_reveal_offset(doc, display, vp, now, &to_strip) {
        doc.tracked_page = doc.view.page_index;
        return Some(("min-reveal", offset));
    }
    if doc.canvas_frames < SEED_FRAME {
        return None;
    }
    if let Some(frac) = doc.reopen_at.take() {
        let page = doc.view.page_index;
        doc.tracked_page = page;
        let rect = layout.rect_of(page).unwrap_or(frame.row_rect);
        return Some(("reopen", frame.centred(rect, frac)));
    }
    crate::strip::page_scroll_offset(doc, layout, frame.strip.vp).map(|o| ("page-scroll", o))
}

/// The scroll offset that shows the same place once the pasteboard margin has
/// changed, or `None` when it has not.
fn rebased(last: PageVec, vp: PageVec, old: PageVec, new: PageVec) -> Option<PageVec> {
    use pdfcer_gui_base::viewgeometry::pasteboard;
    (old != new).then(|| {
        page_vec(
            last.x - pasteboard(vp.x, old.x) + pasteboard(vp.x, new.x),
            last.y - pasteboard(vp.y, old.y) + pasteboard(vp.y, new.y),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unchanged_overhang_is_left_alone() {
        let o = page_vec(3293.8, 1996.0);
        assert_eq!(
            rebased(page_vec(10.0, 20.0), page_vec(530.0, 678.0), o, o),
            None
        );
    }

    #[test]
    fn a_rebase_keeps_the_strip_point_under_the_viewport() {
        use pdfcer_gui_base::viewgeometry::{scroll_to_strip, strip_to_scroll};
        let (vp, strip) = (page_vec(530.0, 678.0), page_vec(470.0, 2600.0));
        let (old, new) = (page_vec(0.0, 0.0), page_vec(3293.8, 1996.0));
        let last = strip_to_scroll(300.0, strip.y, vp.y, old.y);
        let before = scroll_to_strip(last, strip.y, vp.y, old.y);
        let now = rebased(page_vec(0.0, last), vp, old, new).expect("changed");
        let after = scroll_to_strip(now.y, strip.y, vp.y, new.y);
        assert!((before - after).abs() < 1e-3, "{before} vs {after}");
        let back = rebased(now, vp, new, old).expect("changed");
        assert!((back.y - last).abs() < 1e-3);
    }
}
