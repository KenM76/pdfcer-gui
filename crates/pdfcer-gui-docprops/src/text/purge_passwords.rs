//! # `text::purge_passwords` — this crate's share of the `purge_passwords` wording, over the shared catalog.

pub use pdfcer_gui_base::text::purge_passwords::*;

/// Nothing to remove.
#[must_use]
pub fn none_found(revisions: usize) -> String {
    let versions = if revisions == 1 {
        "its one saved version".to_owned()
    } else {
        format!("any of its {revisions} saved versions")
    };
    format!("No password field holds a stored value in {versions}. Nothing was written.")
}

/// Read-only fields that were cleared anyway.
#[must_use]
pub fn read_only_cleared(names: &[String]) -> String {
    format!(
        "Cleared although marked read-only: {}. Read-only stops typing, not removal.",
        names.join(", ")
    )
}

/// Values inherited from a parent field, which the engine leaves in place.
#[must_use]
pub fn inherited_left(names: &[String]) -> String {
    format!(
        "Not removed, because the value belongs to a parent field shared with others: {}. \
         It is still in the new copy.",
        names.join(", ")
    )
}
