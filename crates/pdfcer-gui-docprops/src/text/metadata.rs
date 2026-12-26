//! # `text::metadata` — this crate's share of the `metadata` wording, over the shared catalog.

pub use pdfcer_gui_base::text::metadata::*;

/// What happens to a ticked file identifier.
#[must_use]
pub const fn document_id_note() -> &'static str {
    "A new random identifier is written in its place, so nothing links the copy \
     to earlier copies."
}

/// When the document carries nothing to list.
#[must_use]
pub const fn none_present() -> &'static str {
    "This document carries no metadata or hidden information."
}

/// Items the engine found but did not remove, each with its reason.
#[must_use]
pub fn not_removed(items: &[(String, String)]) -> String {
    let list: Vec<String> = items
        .iter()
        .map(|(id, why)| format!("{id} ({why})"))
        .collect();
    format!("Not removed, and still in the copy: {}.", list.join("; "))
}
