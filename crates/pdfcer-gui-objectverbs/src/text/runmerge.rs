//! # `text::runmerge` — this crate's `runmerge` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/text/runmerge.md`.

pub use pdfcer_gui_base::text::runmerge::*;

/// The disclosure for a width change, when the engine's report states none.
#[must_use]
pub fn width_changed(before: f64, after: f64) -> String {
    format!("The merged text was stretched from {before:.0}% to {after:.0}% of its normal width.")
}
