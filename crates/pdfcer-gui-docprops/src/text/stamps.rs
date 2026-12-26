//! # `text::stamps` — this crate's share of the `stamps` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-docprops/text/stamps.md`.

pub use pdfcer_gui_base::text::stamps::*;

/// The Document Properties section heading.
#[must_use]
pub const fn properties_heading() -> &'static str {
    "Stamp collection"
}

/// The category row's label in Document Properties.
#[must_use]
pub const fn properties_category_label() -> &'static str {
    "Category"
}

/// What a collection with no `/Info` `/Title` shows for its category.
#[must_use]
pub const fn properties_no_category() -> &'static str {
    "None — Acrobat would list these without a heading"
}

/// The stamp-count row's label.
#[must_use]
pub const fn properties_count_label() -> &'static str {
    "Stamps"
}

/// The stamp-count row's value.
#[must_use]
pub fn properties_count(total: usize, dynamic: usize) -> String {
    let stamps = if total == 1 {
        "1 stamp".to_owned()
    } else {
        format!("{total} stamps")
    };
    match dynamic {
        0 => stamps,
        d if d == total => format!("{stamps}, all of them dynamic"),
        d => format!("{stamps}, {d} of them dynamic"),
    }
}

/// The explanation of what a dynamic stamp is, shown when there is one.
#[must_use]
pub const fn properties_dynamic_note() -> &'static str {
    "A dynamic stamp rewrites its own text when Acrobat places it — a date, a \
     name, a time. Its page here shows the text it was designed with."
}

/// One stamp's row in Document Properties.
#[must_use]
pub fn properties_stamp(display: &str, internal: &str) -> String {
    if display.is_empty() {
        internal.to_owned()
    } else {
        display.to_owned()
    }
}

/// The page a stamp names, for its row's second column.
#[must_use]
pub fn properties_stamp_page(page_number: usize) -> String {
    format!("page {page_number}")
}

/// The second column when the **page tree** could not be read.
#[must_use]
pub const fn properties_stamp_page_unreadable() -> &'static str {
    "page not known"
}

/// The one sentence that names why no stamp in this collection has a page.
#[must_use]
pub fn properties_page_tree_unreadable(why: &str) -> String {
    format!(
        "Which page each stamp names could not be worked out: this document's page tree could \
         not be read ({why}). The names above come from the file's name tree and are unaffected."
    )
}
