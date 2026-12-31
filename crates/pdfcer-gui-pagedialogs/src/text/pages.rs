//! # `text::pages` — this crate's share of the `pages` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/text/pages.md`.

pub use pdfcer_gui_base::text::pages::*;

/// Bookmarks (outline items, §12.3.3) whose destination page was removed.
#[must_use]
pub fn deleted_dangling_bookmarks(count: usize) -> String {
    if count == 1 {
        "1 bookmark now points at a page that is no longer in this document.".to_owned()
    } else {
        format!("{count} bookmarks now point at pages that are no longer in this document.")
    }
}

/// Links on **surviving** pages whose destination page was removed (§12.5.6.5).
#[must_use]
pub fn deleted_dangling_links(count: usize) -> String {
    if count == 1 {
        "1 link on the pages that remain points at a page that was removed.".to_owned()
    } else {
        format!("{count} links on the pages that remain point at pages that were removed.")
    }
}

/// Named destinations (§12.3.2.3) that resolved to a removed page.
#[must_use]
pub fn deleted_dangling_destinations(count: usize) -> String {
    if count == 1 {
        "1 named destination now points at a page that is no longer in this document.".to_owned()
    } else {
        format!(
            "{count} named destinations now point at pages that are no longer in this document."
        )
    }
}

/// The document carries a `/PageLabels` tree (§12.4.2) the deletion left
/// numerically stale.
#[must_use]
pub fn deleted_page_labels_stale() -> &'static str {
    "This document numbers its own pages, and those numbers were left as they were — the \
     sheets that remain still carry the labels they had before the deletion."
}

/// Preseparated page sets (§14.11.4) that lost at least one plate.
#[must_use]
pub fn deleted_separations_repaired(sets: usize) -> String {
    if sets == 1 {
        "1 set of printing plates lost a member, and the plates that remain were updated to \
         list only each other."
            .to_owned()
    } else {
        format!(
            "{sets} sets of printing plates lost members, and the plates that remain were \
             updated to list only each other."
        )
    }
}

/// The chosen file could not be opened, and why.
#[must_use]
pub fn insert_failed(detail: &str) -> String {
    format!("Nothing was inserted. {detail}")
}

/// The chosen file has no pages to insert.
#[must_use]
pub const fn insert_empty() -> &'static str {
    "That PDF has no pages, so nothing was inserted."
}

/// The insert dialog's window title.
#[must_use]
pub const fn insert_window_title() -> &'static str {
    "Insert pages"
}

/// Which file, and how big it is — the first thing the dialog says.
#[must_use]
pub fn insert_source(name: &str, pages: usize) -> String {
    if pages == 1 {
        format!("{name} — 1 page")
    } else {
        format!("{name} — {pages} pages")
    }
}

/// Heading over the which-pages radios.
#[must_use]
pub const fn insert_which_heading() -> &'static str {
    "Pages to insert"
}

/// The take-everything option, with the count in it.
#[must_use]
pub fn insert_all(pages: usize) -> String {
    if pages == 1 {
        "All (1 page)".to_owned()
    } else {
        format!("All ({pages} pages)")
    }
}

/// The typed-range option.
#[must_use]
pub const fn insert_range() -> &'static str {
    "Pages"
}

/// What the range field accepts, shown only while it is selected.
#[must_use]
pub const fn insert_range_hint() -> &'static str {
    "e.g. 1-4 or 3,1-2. They are inserted in the order you type, and a page may be listed twice."
}

/// The range does not name any page of the source.
#[must_use]
pub const fn insert_range_unparsable() -> &'static str {
    "That does not name any page of this file, so there is nothing to insert."
}

/// Heading over the where-it-goes radios.
#[must_use]
pub const fn insert_where_heading() -> &'static str {
    "Where"
}

/// After the page the operator was looking at. **The default.**
#[must_use]
pub fn insert_after_page(page_number: usize) -> String {
    format!("After page {page_number}")
}

/// Before it.
#[must_use]
pub fn insert_before_page(page_number: usize) -> String {
    format!("Before page {page_number}")
}

/// Before every existing page.
#[must_use]
pub const fn insert_at_start() -> &'static str {
    "At the start of the document"
}

/// After every existing page.
#[must_use]
pub const fn insert_at_end() -> &'static str {
    "At the end of the document"
}

/// How many pages the current choice would insert.
#[must_use]
pub fn insert_summary(count: usize) -> String {
    if count == 1 {
        "1 page will be inserted.".to_owned()
    } else {
        format!("{count} pages will be inserted.")
    }
}

/// The commit button, with the count in its own label.
#[must_use]
pub fn insert_commit(count: usize) -> String {
    if count == 1 {
        "Insert 1 page".to_owned()
    } else {
        format!("Insert {count} pages")
    }
}

/// The dialog's Cancel.
#[must_use]
pub const fn insert_cancel() -> &'static str {
    "Cancel"
}

/// The merge could not read the file it was given.
#[must_use]
pub fn merge_failed(detail: &str) -> String {
    format!("That document could not be merged: {detail}")
}
