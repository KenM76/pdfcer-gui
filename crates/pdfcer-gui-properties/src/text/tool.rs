//! # `text::tool` — this crate's `tool` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/tool.md`.

pub use pdfcer_gui_base::text::tool::*;

/// The heading over the disclosures block.
#[must_use]
pub const fn disclosures_heading() -> &'static str {
    "What pdfcer worked out"
}
