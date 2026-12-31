//! # `text::runsplit` — this crate's `runsplit` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/text/runsplit.md`.

pub use pdfcer_gui_base::text::runsplit::*;

/// The success sentence: how many objects the one became.
#[must_use]
pub fn split_into(pieces: usize) -> String {
    format!("The text was split into {pieces} separate objects, one per line. Undo rejoins them.")
}
