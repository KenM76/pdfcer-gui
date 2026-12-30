//! # `canvas::strip` — wiring the laid-out strip to the frame
//!
//! The canvas's half of Phase 4, kept out of [`super`] because it answers a
//! different question and because that file is against rule R2's 1,500-line
//! ceiling.
//!
//! Three modules now carry the word *strip*, and the split between them is the
//! project's standing one — the unit-testable decision on one side, the wiring
//! on the other:
//!
//! | module | subject |
//! |---|---|
//! | [`pdfcer_gui_base::viewer::strip`] | **where** every page sits, as pure geometry |
//! | [`pdfcer_gui_base::renderstrip`] | **what** each page's picture is, or says instead |
//! | this module | **which** page the frame is about, and in what order the rest should be drawn |
//!
//! Everything here is a decision the frame has to make once the scroll area has
//! settled and before the gesture layer runs, and every one of them is a pure
//! function of numbers the frame already has — which is exactly why they are
//! here rather than inline in [`super::show`], where a `Response` in the way
//! would make them untestable.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/strip.md`.

use egui::{PointerButton, Pos2, Rect, Vec2, vec2};

use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::viewgeometry as geometry;

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;

/// One page the canvas drew this frame, and the widget that senses it.
pub(crate) struct DrawnPage {
    /// The 0-based page index.
    pub(crate) page: usize,
    /// Its rect on screen, in window logical points.
    pub(crate) rect: Rect,
    /// Its own sensing widget.
    pub(crate) response: egui::Response,
    /// The raster painted into it, if one was rather than a state sentence.
    ///
    /// Recorded here rather than re-derived, because the caches are asked
    /// once — during the draw — and a second reading afterwards could
    /// disagree with what the operator is looking at.
    ///
    /// The texture's ID rather than a `bool`, because a later layer draws a
    /// piece of this same picture: [`crate::overlay::draw_raster_ghost`]
    /// blits the dragged chunk out of it, and a handle fetched from the cache
    /// a second time could be of a different region.
    pub(super) raster: Option<egui::TextureId>,
    /// Where its raster was actually PAINTED, which is not [`Self::rect`]
    /// once the region tier is engaged.
    ///
    /// Recorded so the trace can report it, and the trace reports it
    /// because `OPERATOR_REQUESTS.md` O24c — the page lurching backwards
    /// mid-pan — is a defect in the PAINT rectangle and is invisible in every
    /// other field. `rect=` is the page's own rect and moves smoothly all the
    /// way through the fault; only this jumps.
    ///
    /// Equal to [`Self::rect`] whenever the raster is a whole-page one, which
    /// is every zoom below the pixmap ceiling.
    pub(super) paint_rect: Rect,
}

/// One page and its screen ⟷ canvas map.
#[derive(Debug, Clone, Copy)]
pub(super) struct PageView {
    /// The 0-based page index.
    pub(super) page: usize,
    /// Its screen ⟷ canvas map.
    pub(super) map: PageMapping,
    /// The raster painted into this page this frame — see
    /// [`DrawnPage::raster`].
    pub(super) raster: Option<egui::TextureId>,
    /// Where that raster was painted, in screen points — see
    /// [`DrawnPage::paint_rect`].
    ///
    /// ⚠ The texture's pixels are a picture of THIS rectangle and of
    /// nothing else. Anything sampling the texture takes its UV relative to
    /// this, never to [`Self::map`]'s page rect: the two differ for as long
    /// as a new region's raster is in flight, so deriving the UV from the
    /// page rect samples the wrong part of the picture at exactly the zooms
    /// the region tier exists for — `OPERATOR_REQUESTS.md` O24c's fault in a
    /// second place.
    pub(super) paint_rect: Rect,
}

/// What the **current** page has instead of a raster, if it has none.
pub(super) fn current_page_state(doc: &OpenDoc) -> Option<pdfcer_gui_base::renderstrip::PageState> {
    use pdfcer_gui_base::renderstrip::PageState;
    if let Some(detail) = &doc.render_error {
        return Some(PageState::Refused(detail.clone()));
    }
    if doc
        .render_worker
        .rendering_key()
        .map(|k| k.page())
        .is_some_and(|p| p == doc.view.page_index)
    {
        return Some(PageState::Drawing);
    }
    Some(PageState::Waiting)
}

/// The pages drawn this frame, **nearest the viewport centre first**.
pub(super) fn nearest_first(pages: &[(usize, f32)], centre_y: f32) -> Vec<usize> {
    let mut order: Vec<(f32, usize)> = pages
        .iter()
        .map(|&(page, y)| ((y - centre_y).abs(), page))
        .collect();
    // `total_cmp` rather than `partial_cmp().unwrap()`: a NaN distance is
    // reachable from a degenerate rect, and a comparator that panics on one
    // would take the whole frame down over a sort order.
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    order.into_iter().map(|(_, page)| page).collect()
}

/// **The scroll offset that brings a navigated-to page onto the strip**, or
/// `None` when nothing navigated.
pub(super) fn page_scroll_offset(
    doc: &mut OpenDoc,
    strip: &viewer::strip::Strip,
    viewport: (f32, f32),
) -> Option<Vec2> {
    if !doc.view.display.is_continuous() || doc.view.page_index == doc.tracked_page {
        return None;
    }
    let rect = strip.rect_of(doc.view.page_index)?;
    doc.tracked_page = doc.view.page_index;
    let size = strip.size();
    // The rect is STRIP space and the answer is a SCROLL offset; since O23
    // they differ by the pasteboard. `strip_to_scroll` is the one conversion.
    let overhang = (doc.pasteboard_overhang.x, doc.pasteboard_overhang.y);
    let x = pdfcer_gui_base::viewgeometry::strip_to_scroll(
        rect.center().x - viewport.0 / 2.0,
        size.x,
        viewport.0,
        overhang.0,
    );
    let y = pdfcer_gui_base::viewgeometry::strip_to_scroll(
        rect.min.y - viewer::strip::ROW_GAP,
        size.y,
        viewport.1,
        overhang.1,
    );
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "canvas-page-scroll page={} offset=({x:.1},{y:.1})",
            doc.view.page_index
        )
    });
    Some(vec2(x, y))
}

/// **Which page this frame's input is about**, written into `view.page_index`
/// and `tracked_page`.
pub(super) fn track_current_page(
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    drawn: &[DrawnPage],
    scroll_offset: (f32, f32),
    display_size: egui::Vec2,
    viewport_size: egui::Vec2,
    deep: bool,
) {
    // **Which page this frame's input is about**, and the two ways it is
    // decided. Both write `view.page_index`, which is the fourth item of
    // per-frame view bookkeeping the canvas is permitted to write (see the
    // module header): a scroll position cannot be deferred into an `Action`,
    // because the action would be applied after the frame that has already
    // drawn from it.
    //
    // 1. **the scroll**, under a continuous mode: the page with the greatest
    //    visible area, per `Strip::page_at_view`. This is `GUI_ROADMAP.md`
    //    Phase 4.3's scroll-driven current-page tracking, and it is what makes
    //    the status bar's page box, the Objects panel and the `objects n=`
    //    trace describe the sheet the operator is actually reading.
    // 2. **a press**, in any mode: pressing on a page makes it current, so a
    //    click on the page below acts on the page below rather than missing.
    //    A press outranks the scroll because it is deliberate, and it is read
    //    from the pages' own responses so it costs nothing on a frame with no
    //    input.
    //
    // CONVERTED OUT OF CONTENT SPACE FIRST — `OPERATOR_REQUESTS.md` O26,
    // and the SECOND site of the omission O23 was four attempts long.
    //
    // `page_at_view` takes a **strip-space** rect; `scroll_offset` is measured
    // from the **content's** origin, which since O23's pasteboard sits a whole
    // viewport above and to the left of the strip's. Feeding the raw offset in
    // asks *"which page is a viewport-sized box one pasteboard past where I am
    // looking?"*, and the answer is a page several pitches too far down — or,
    // far more often, **no page at all**, because the horizontal error is a
    // whole viewport and the strip is only as wide as its widest page.
    //
    // Both failure modes are damaging and the silent one is worse.
    //
    // * *No page* means `page_at_view` returns `None` on nearly every frame,
    //   the branch does not run, and scroll-driven current-page tracking —
    //   Phase 4.3, the whole reason this block exists — has been **inert since
    //   the pasteboard landed**. Nothing said so: the page number simply
    //   stopped following the scroll, which reads as a feature nobody
    //   finished.
    // * *The wrong page* happens whenever the strip grows wide enough for the
    //   displaced box to clip its right-hand edge — which is a function of the
    //   zoom, so it arrives at one particular magnification and not the ones
    //   either side of it. That is the operator's *"seems to happen at other
    //   junctions too"*.
    //
    // And the wrong page is not a cosmetic mis-report, because
    // `current_origin` — the frame of reference every single-page solve in
    // `canvas::zoom` and `find::reveal` is handed — is *this page's* origin in
    // the strip. Set it to page 7 and the next anchored zoom converts its
    // answer back through page 7's origin, so the view moves by seven page
    // pitches in one wheel notch. Measured on `SW41177.pdf`: one Ctrl+wheel
    // notch at 30 % took the view from page 1 to page 8, and the status bar
    // said so.
    //
    // Skipped entirely at the deep tier, for the reason `visible_rect` is:
    // above the threshold the scroll offset is **forced to zero** and says
    // nothing about where the view is — the `f64` anchor holds that. Asking
    // this question there would answer about the strip's origin rather than
    // about the operator, and snap the current page to the first one in the
    // document from wherever they had zoomed into. At that magnification one
    // page fills the screen many times over and it is the acting page by
    // construction, so leaving `page_index` alone is both correct and cheap.
    let view_rect = Rect::from_min_size(
        Pos2::new(
            geometry::scroll_to_strip(
                scroll_offset.0,
                display_size.x,
                viewport_size.x,
                doc.pasteboard_overhang.x,
            ),
            geometry::scroll_to_strip(
                scroll_offset.1,
                display_size.y,
                viewport_size.y,
                doc.pasteboard_overhang.y,
            ),
        ),
        viewport_size,
    );
    // A navigation the page-change scroll has not yet spent (a page named at
    // open waits for the seed frame) is not overwritten by where the view
    // happens to be before it moves.
    if !deep
        && doc.view.display.is_continuous()
        && doc.view.page_index == doc.tracked_page
        && let Some(page) = layout.page_at_view(view_rect)
    {
        doc.view.page_index = page;
        doc.tracked_page = page;
    }
    if let Some(page) = drawn
        .iter()
        .find(|d| {
            d.response.drag_started_by(PointerButton::Primary)
                || d.response.clicked_by(PointerButton::Primary)
                || d.response.dragged_by(PointerButton::Primary)
                || d.response.secondary_clicked()
        })
        .map(|d| d.page)
    {
        doc.view.page_index = page;
        doc.tracked_page = page;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_base::opendoc::fixtures::{FOUR_PAGES, open_fixture};
    use pdfcer_gui_base::viewer::strip::Strip;
    use pdfcer_gui_prefs::pagedisplay::PageDisplay;

    /// **The renderer is pointed at the middle of the viewport first.**
    #[test]
    fn the_render_order_starts_at_the_middle_of_the_viewport() {
        // Pages 3,4,5 on screen, the viewport's centre level with page 4.
        let pages = [(3usize, 100.0_f32), (4, 400.0), (5, 700.0)];
        assert_eq!(nearest_first(&pages, 400.0), vec![4, 3, 5]);
        // Scrolled so the centre sits between 4 and 5.
        assert_eq!(nearest_first(&pages, 560.0), vec![5, 4, 3]);
        // A single page is its own answer.
        assert_eq!(nearest_first(&[(7, 0.0)], 999.0), vec![7]);
        assert!(nearest_first(&[], 0.0).is_empty());
    }

    /// An exact tie takes the lower page index, so the order does not
    /// oscillate between two answers on alternate frames while the operator
    /// sits still.
    #[test]
    fn a_tie_in_the_render_order_is_broken_by_the_page_index() {
        let pages = [(9usize, 300.0_f32), (2, 100.0), (5, 100.0)];
        assert_eq!(nearest_first(&pages, 200.0), vec![2, 5, 9]);
    }

    /// A degenerate centre does not panic the frame over a sort order.
    #[test]
    fn a_non_finite_centre_still_produces_an_order() {
        let pages = [(0usize, 0.0_f32), (1, f32::NAN)];
        assert_eq!(nearest_first(&pages, 0.0).len(), 2);
    }

    /// **A page command scrolls the strip; a scroll does not.**
    #[test]
    fn a_page_command_scrolls_the_strip_and_a_scroll_does_not() {
        let mut doc = open_fixture(FOUR_PAGES);
        doc.view.display = PageDisplay::Continuous;
        let viewport = (612.0_f32, 400.0_f32);
        let strip = Strip::new(&doc.pages, doc.view.display, 0, 1.0);

        // Nothing has navigated: page_index == tracked_page.
        assert_eq!(page_scroll_offset(&mut doc, &strip, viewport), None);

        // A page command — `Action::NextPage` writes `page_index` and nothing
        // else, exactly as this simulates.
        doc.view.page_index = 2;
        let offset = page_scroll_offset(&mut doc, &strip, viewport)
            .expect("a navigation must move the strip");
        let rect = strip.rect_of(2).expect("page 2 is laid out");
        // The expected value gained a `strip_to_scroll` since O23: the rect
        // is in STRIP space and the answer is a SCROLL offset, and the two now
        // differ by the pasteboard. The property is unchanged — the page's top
        // lands at the top of the viewport — only the space the number is
        // expressed in has moved.
        let want = pdfcer_gui_base::viewgeometry::strip_to_scroll(
            rect.min.y - pdfcer_gui_base::viewer::strip::ROW_GAP,
            strip.size().y,
            viewport.1,
            0.0,
        );
        assert!(
            (offset.y - want).abs() < 0.01,
            "the page's top must land at the top of the viewport: {offset:?} vs {rect:?}"
        );
        assert_eq!(doc.tracked_page, 2, "the scroll is spent once");

        // …and it is spent: asking again on the next frame moves nothing.
        assert_eq!(page_scroll_offset(&mut doc, &strip, viewport), None);
    }

    /// A paged mode has nothing to scroll to: the page command changes what is
    /// laid out, not where it is.
    #[test]
    fn a_paged_mode_never_scrolls_to_a_page() {
        let mut doc = open_fixture(FOUR_PAGES);
        let viewport = (612.0_f32, 400.0_f32);
        for &display in &[PageDisplay::Single, PageDisplay::Facing] {
            doc.view.display = display;
            doc.view.page_index = 3;
            doc.tracked_page = 0;
            let strip = Strip::new(&doc.pages, display, 3, 1.0);
            assert_eq!(page_scroll_offset(&mut doc, &strip, viewport), None);
        }
    }

    /// **The offset stays inside the scrollable range — which is now the
    /// CONTENT's range, not the strip's.**
    #[test]
    fn the_forced_offset_stays_inside_the_scroll_range() {
        let mut doc = open_fixture(FOUR_PAGES);
        doc.view.display = PageDisplay::Continuous;
        let strip = Strip::new(&doc.pages, doc.view.display, 0, 1.0);
        let viewport = (10_000.0_f32, 10_000.0_f32);
        doc.view.page_index = 3;
        let offset = page_scroll_offset(&mut doc, &strip, viewport)
            .expect("a navigation must move the strip");
        let size = strip.size();
        for (got, extent, v) in [
            (offset.x, size.x, viewport.0),
            (offset.y, size.y, viewport.1),
        ] {
            let range =
                (pdfcer_gui_base::viewgeometry::content_extent(extent, v, 0.0) - v).max(0.0);
            assert!(
                (0.0..=range).contains(&got),
                "{got} is outside the scrollable range 0..={range}"
            );
        }
    }
}
