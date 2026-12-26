//! # `text::markup` — this crate's `markup` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/markup.md`.

pub use pdfcer_gui_base::text::markup::*;

/// The opacity control's suffix.
#[must_use]
pub const fn opacity_suffix() -> &'static str {
    "%"
}

mod edits;
pub use edits::deletion_would_take;
