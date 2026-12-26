//! # `text::anomalies` — this crate's share of the `anomalies` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-docprops/text/anomalies.md`.

pub use pdfcer_gui_base::text::anomalies::*;

/// **The button that reads the file again, taking the FIRST of each pair.**
#[must_use]
pub const fn reread_first_button() -> &'static str {
    "Read this file again, using the first value at every one of these"
}

/// **The same button when the file is already open under the first values** —
/// it offers pdfcer's ordinary reading back.
#[must_use]
pub const fn reread_last_button() -> &'static str {
    "Read this file again, using pdfcer's usual choice (the last value)"
}

/// The hover sentence on either re-read button.
#[must_use]
pub const fn reread_tooltip() -> &'static str {
    "pdfcer reads the file from disk again, so anything you have edited in this \
     document since opening it is not carried over — you are asked about that \
     first. Nothing is written to the file either way; this changes only how \
     pdfcer reads it."
}
