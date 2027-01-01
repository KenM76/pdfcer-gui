//! Every string the page renderer puts on screen: what an undrawn page says,
//! why a render was refused, and which way a page was drawn.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/text/mod.md`.

/// Which way the page on screen was drawn, for the status bar's render notes.
pub mod card;
/// The graphics-card window's words.
pub mod cardstatus;

/// Shown when the current page could not be rasterized.
#[must_use]
pub fn canvas_render_failed(detail: &str) -> String {
    format!("This page could not be drawn. {detail}")
}

/// The `detail` clause for the one render refusal that has a remedy the
/// operator can carry out, and the reason this shell does **not** pass the
/// engine's own sentence through here.
#[must_use]
pub fn canvas_zoom_past_rasterizer() -> &'static str {
    "This zoom is further in than pdfcer can rasterize. Zoom out and it will draw again. Nothing about the page has changed."
}

// ---------------------------------------------------------------------------
// The three things a page with no picture says about itself
// ---------------------------------------------------------------------------
//
// These exist because `PROJECT_PLAN.md` §3 forbids placeholders, and a white
// rectangle where a page will be is exactly one. Under a continuous
// page-display mode several pages are on screen and the renderer fills them in
// one at a time (see `pdfcer_gui_render::renderstrip`), so at any moment some of them
// have no raster. Drawing those as blank paper would be pdfcer making a claim
// about the operator's document — "sheet 12 is empty" — that it has no basis
// for and that on a drawing set is simply false.
//
// So an undrawn page states which page it is and what is happening to it.
// Three sentences rather than one, because the operator's response to each
// differs: wait a moment, wait longer, and *this page has something wrong with
// it*. The page number is 1-based, like every page number the operator sees.

/// Shown on a page whose raster is being made right now.
#[must_use]
pub fn canvas_page_drawing(page_number: usize) -> String {
    format!("Page {page_number} — drawing…")
}

/// Shown on a visible page the renderer has not started yet.
#[must_use]
pub fn canvas_page_waiting(page_number: usize) -> String {
    format!("Page {page_number} — not drawn yet")
}

/// Shown on a **neighbour** page in a continuous strip whose whole-sheet raster
/// is larger than the renderer can allocate at the zoom the operator is at.
#[must_use]
pub fn canvas_page_beyond_raster(page_number: usize) -> String {
    format!("Page {page_number} — not drawn this far in. Zoom out to see it.")
}

/// Shown on a page that will not draw at all.
#[must_use]
pub fn canvas_page_refused(page_number: usize, detail: &str) -> String {
    format!("Page {page_number} could not be drawn. {detail}")
}

/// Shown when a page's box is empty.
#[must_use]
pub fn canvas_page_has_no_area() -> &'static str {
    "This page has no area to draw — its page box is empty."
}

/// Shown when the background render thread died without reporting.
#[must_use]
pub fn canvas_render_worker_stopped() -> &'static str {
    "The page renderer stopped unexpectedly. Reopen the document to try again."
}

/// The sentence for a render that came back with no pixels.
#[must_use]
pub fn render_refusal(reason: &crate::renderworker::RefusalReason) -> String {
    use crate::renderworker::RefusalReason as R;
    match reason {
        R::PastRasterizer => canvas_zoom_past_rasterizer().to_owned(),
        R::NoArea => canvas_page_has_no_area().to_owned(),
        R::WorkerStopped => canvas_render_worker_stopped().to_owned(),
        R::Engine(sentence) => sentence.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The engine's own sentence must still be free of panic text.**
    #[test]
    fn the_engine_keeps_its_panic_text_out_of_the_message() {
        let panic_message =
            "range start index 442613758592 out of range for slice of length 1088737";
        let e = pdfcer_render::RenderError::RasterizerLimit {
            scale: 8_053_069.0,
            panic_message: panic_message.to_owned(),
        };
        let shown = e.to_string();
        assert!(
            !shown.contains(panic_message) && !shown.contains("range start index"),
            "pdfcer-render put third-party panic text back into RasterizerLimit's Display, \
             which makes the wildcard arm in renderworker unsafe again: {shown}"
        );
        assert!(
            shown.contains("8053069"),
            "the scale is the half of this refusal a caller can act on and it must survive: {shown}"
        );
    }

    /// **This shell's sentence is an instruction, not a paraphrase of the
    /// engine's fact.**
    #[test]
    fn the_zoom_refusal_tells_him_what_to_do_and_that_nothing_broke() {
        let ours = canvas_zoom_past_rasterizer();
        assert!(
            !ours.contains("rasterizer cannot work at scale"),
            "this must not decay into a restatement of the engine's Display: {ours}"
        );
        assert!(
            ours.contains("Zoom out"),
            "the remedy is the only actionable half of this event: {ours}"
        );
        assert!(
            ours.contains("Nothing about the page has changed"),
            "a refusal where a picture was reads as damage unless it says otherwise: {ours}"
        );
    }
}
