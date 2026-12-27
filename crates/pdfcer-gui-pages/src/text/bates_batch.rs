//! # `text::bates_batch` — this crate's share of the `bates_batch` wording, over the shared catalog.

pub use pdfcer_gui_files::text::bates_batch::*;
use std::path::Path;

/// Heading above the file list.
#[must_use]
pub fn files_heading(n: usize) -> String {
    format!("Files, numbered top to bottom ({n})")
}

/// A row's page count and label range.
#[must_use]
pub fn row_range(pages: usize, first: &str, last: &str) -> String {
    if first == last {
        format!("{pages} page(s), {first}")
    } else {
        format!("{pages} page(s), {first} to {last}")
    }
}

/// A row's page count when the numbering itself cannot be made.
#[must_use]
pub fn row_pages(pages: usize) -> String {
    format!("{pages} page(s)")
}

/// The copy a row will be written as.
#[must_use]
pub fn row_target(name: &str) -> String {
    format!("as {name}")
}

/// Heading above the copy's folder and name.
#[must_use]
pub const fn output_heading() -> &'static str {
    "Numbered copies"
}

/// Folder choice: one folder for all, with the folder named.
#[must_use]
pub fn in_folder(folder: Option<&Path>) -> String {
    folder.map_or_else(
        || "In one folder (none chosen yet)".to_owned(),
        |f| format!("In one folder: {}", f.display()),
    )
}

/// The button choosing the folder.
#[must_use]
pub const fn choose_folder() -> &'static str {
    "Choose\u{2026}"
}

/// Naming: the original name unchanged.
#[must_use]
pub const fn name_keep() -> &'static str {
    "The original name"
}

/// Naming: the original name with text before and after it.
#[must_use]
pub const fn name_affix() -> &'static str {
    "The original name with text added"
}

/// Naming: the file's own label range.
#[must_use]
pub const fn name_range() -> &'static str {
    "The file's Bates range"
}

/// Naming: the label range, then the original name.
#[must_use]
pub const fn name_range_and_name() -> &'static str {
    "The Bates range, then the original name"
}

/// Tooltip of [`replace_existing`].
#[must_use]
pub const fn replace_tooltip() -> &'static str {
    "Without this, a run that would write over any existing file stops before \
     writing anything. An original file is never replaced either way."
}

/// The label holds a character a file name cannot.
#[must_use]
pub const fn label_not_a_name() -> &'static str {
    "The prefix or suffix holds a character a file name cannot (< > : \" / \\ | ? *), \
     so the Bates range cannot name the copies. Choose another naming."
}

/// A copy would be written over its own original.
#[must_use]
pub fn over_original(name: &str) -> String {
    format!(
        "The copy of {name} would replace the original. Add text to the name or \
         choose another folder."
    )
}

/// Two copies would be written to one name.
#[must_use]
pub fn same_target(name: &str) -> String {
    format!("Two files would both be written as {name}. Change the naming.")
}

/// Naming with nothing added names the copy after its original, which is only
/// a new file in another folder.
#[must_use]
pub const fn no_folder() -> &'static str {
    "Choose the folder for the numbered copies."
}

/// A run whose last step, moving the finished copies into place, failed part
/// way. The copies listed are written; the rest are not.
#[must_use]
pub fn partly_placed(written: usize, of: usize, detail: &str) -> String {
    format!(
        "{written} of {of} numbered copies were written; the rest could not be \
         put in place ({detail})."
    )
}
