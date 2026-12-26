//! # `text::deleting` — this crate's `deleting` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objects/text/deleting.md`.

pub use pdfcer_gui_base::text::deleting::*;

/// A delete over several verbs where some were applied and one refused.
#[must_use]
pub fn partly_deleted(reason: &str) -> String {
    format!("Some of the selection was deleted; the rest was refused: {reason}")
}
