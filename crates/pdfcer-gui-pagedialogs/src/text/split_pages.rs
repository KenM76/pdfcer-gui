//! # `text::split_pages` — this crate's share of the `split_pages` wording, over the shared catalog.

pub use pdfcer_gui_files::text::split_pages::*;

/// The every-N rule's radio, before its number box.
#[must_use]
pub const fn rule_every() -> &'static str {
    "Every"
}

/// The words after the every-N number box.
#[must_use]
pub const fn rule_every_suffix() -> &'static str {
    "pages"
}

/// The after-pages rule's radio, before its page box.
#[must_use]
pub const fn rule_after() -> &'static str {
    "After pages"
}

/// The hint under the after-pages box.
#[must_use]
pub const fn rule_after_hint() -> &'static str {
    "For example 3, 7: the first file ends at page 3, the next at page 7. \
     Pages picked in the thumbnails are filled in when the window opens."
}

/// The top-level-bookmarks rule's radio.
#[must_use]
pub const fn rule_bookmarks() -> &'static str {
    "At each top-level bookmark"
}

/// The hover text on the bookmarks radio when the document has none.
#[must_use]
pub const fn rule_bookmarks_none() -> &'static str {
    "This document has no top-level bookmarks that divide it."
}

/// The file-name pattern box's label.
#[must_use]
pub const fn template_label() -> &'static str {
    "File names"
}

/// The hint under the file-name pattern box.
#[must_use]
pub const fn template_hint() -> &'static str {
    "{stem} is this file's name, {n} the file's number, {start} and {end} its \
     first and last page."
}

/// The button that opens the folder picker.
#[must_use]
pub const fn browse_button() -> &'static str {
    "Browse…"
}

/// The page-labels box.
#[must_use]
pub const fn keep_labels_label() -> &'static str {
    "Keep the page labels"
}

/// The page-labels box's hover text.
#[must_use]
pub const fn keep_labels_tooltip() -> &'static str {
    "On: each page shows the label it shows here, such as iv or A-3. \
     Off: each new file numbers its pages 1, 2, 3."
}

/// The heading over the preview list.
#[must_use]
pub fn preview_heading(files: usize) -> String {
    if files == 1 {
        "This writes 1 file:".to_owned()
    } else {
        format!("This writes {files} files:")
    }
}

/// One preview row: the file name and its pages, 1-based.
#[must_use]
pub fn preview_row(name: &str, first: usize, last: usize) -> String {
    if first == last {
        format!("{name} — page {first}")
    } else {
        format!("{name} — pages {first}-{last}")
    }
}

/// The preview before a rule is chosen.
#[must_use]
pub const fn choose_rule() -> &'static str {
    "Choose where each new file starts."
}

/// The preview when the every-N box does not hold a whole number above 0.
#[must_use]
pub const fn every_invalid() -> &'static str {
    "Type how many pages each file holds, 1 or more."
}

/// The preview when the after-pages box names no page of this document.
#[must_use]
pub fn after_invalid(pages: usize) -> String {
    format!("Type page numbers from 1 to {pages}, such as 3, 7.")
}

/// The preview when the chosen rule divides nothing.
#[must_use]
pub const fn no_split_points() -> &'static str {
    "That rule does not divide this document, so there is nothing to write. \
     A break after the last page, or one bookmark covering every page, \
     leaves it whole."
}

/// The preview when the pattern gives two files the same name.
#[must_use]
pub fn ambiguous_names(first: usize, second: usize) -> String {
    format!(
        "The file-name pattern gives files {first} and {second} the same name. \
         Add {{n}}, {{start}} or {{end}} so each file has its own."
    )
}

/// The preview when the pattern does not end in `.pdf`.
#[must_use]
pub const fn template_not_pdf() -> &'static str {
    "The file-name pattern must end in .pdf."
}

/// The preview when the pattern names a folder or a character Windows refuses.
#[must_use]
pub const fn template_bad_character() -> &'static str {
    "The file-name pattern may not contain \\ / : * ? \" < > or |. Choose the \
     folder in the box below."
}

/// The preview when no folder has been chosen.
#[must_use]
pub const fn folder_missing() -> &'static str {
    "Choose the folder the files are written to."
}

/// The preview when the typed folder does not exist.
#[must_use]
pub const fn folder_not_found() -> &'static str {
    "That folder does not exist."
}

/// The preview when one of the files would be this document itself.
#[must_use]
pub fn would_overwrite_source(name: &str) -> String {
    format!(
        "{name} is this document. Change the file names or the folder so it \
         is not written over."
    )
}

/// The preview line when some of the files already exist.
#[must_use]
pub fn replaces_existing(count: usize) -> String {
    if count == 1 {
        "1 of these files already exists in that folder and will be replaced.".to_owned()
    } else {
        format!("{count} of these files already exist in that folder and will be replaced.")
    }
}

/// The preview's engine refusal not otherwise worded here.
#[must_use]
pub fn plan_failed(detail: &str) -> String {
    format!("This document cannot be split: {detail}.")
}

/// The button that writes the files.
#[must_use]
pub const fn split_button() -> &'static str {
    "Split"
}

/// The receipt's second sentence when the page labels were carried.
#[must_use]
pub const fn labels_kept() -> &'static str {
    "Each page keeps the label it shows here."
}
