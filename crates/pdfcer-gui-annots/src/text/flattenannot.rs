//! # `text::flattenannot` — this crate's `flattenannot` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/flattenannot.md`.

pub use pdfcer_gui_base::text::flattenannot::*;

/// The sentence when there was nothing to burn.
#[must_use]
pub const fn nothing_flattened() -> &'static str {
    "Nothing was made part of the page."
}
