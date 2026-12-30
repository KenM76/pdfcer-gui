//! # `text::status::diagnostics` — **the narrator's whole vocabulary**
//!
//!
//! ## The seam is a consumer, not an alphabet
//!
//! A catalog area in this crate is keyed by **the surface it serves**, and
//! every function here is read by exactly one: `pdfcer_gui_statusbar::notes`, whose
//! `findings` table pairs a renderer counter with one of these sentences and
//! whose `notes_line` joins the results. Nothing else in the shell calls any
//! of them, and the Render-diagnostics dialog reaches them only *through*
//! `findings`, deliberately — two tables would agree on the day they were
//! written and disagree the first time an eleventh counter was added to one.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/status/diagnostics.md`.

/// The disclosure control's label, closed and open.
#[must_use]
pub fn diagnostics_toggle(open: bool) -> &'static str {
    if open {
        "⏷ Render notes"
    } else {
        "⏵ Render notes"
    }
}

/// Shown when the page drew with nothing substituted and nothing skipped.
#[must_use]
pub fn diagnostics_clean() -> &'static str {
    "Drawn with nothing substituted or left out"
}

/// Join the notes into the single line the disclosure shows.
#[must_use]
pub fn diagnostics_join(parts: &[String]) -> String {
    parts.join(" · ")
}
