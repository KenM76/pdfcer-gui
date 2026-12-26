//! # `text::structure` — this crate's share of the `structure` wording, over the shared catalog.

pub use pdfcer_gui_base::text::structure::*;

/// The export picker's title.
#[must_use]
pub const fn export_dialog_title() -> &'static str {
    "Save a copy for hand editing"
}

/// Streams that compared equal only once decoded.
#[must_use]
pub fn matched_after_decode(count: usize) -> String {
    format!(
        "{} judged unchanged by content although compressed differently, so not \
         written again.",
        if count == 1 {
            "1 stream was".to_owned()
        } else {
            format!("{count} streams were")
        }
    )
}

/// The edited copy matches this document.
#[must_use]
pub const fn nothing_changed() -> &'static str {
    "The edited copy holds no change from this document, so nothing was changed. \
     Check that the text editor saved it."
}

/// The edited copy was exported from a different state of this document.
#[must_use]
pub const fn stale_base() -> &'static str {
    "That copy was not exported from this document as it is now: the document has \
     changed since, or the copy came from another one. Compiling it would undo the \
     difference, so nothing was changed. Export again and redo the hand edits."
}

/// The document's permissions forbid changing its contents.
#[must_use]
pub const fn compile_encrypted() -> &'static str {
    "This document's permissions forbid changing its contents, so the hand edits \
     were not compiled."
}

/// The export would overwrite the open document.
#[must_use]
pub const fn export_would_overwrite() -> &'static str {
    "The copy for hand editing cannot replace this document. Nothing was written."
}
