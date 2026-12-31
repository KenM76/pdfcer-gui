//! # `text::files` — this crate's share of the `files` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/text/files.md`.

pub use pdfcer_gui_base::text::files::*;

/// The title bar of the dialog `pages.extract` opens.
#[must_use]
pub fn extract_pages_dialog_title() -> &'static str {
    "Save the extracted pages as a new document"
}

/// The suffix `pages.extract` appends to suggest a name for the new document.
#[must_use]
pub fn extract_pages_suffix() -> &'static str {
    "-pages"
}
