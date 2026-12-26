//! # `text::export_text` — every word the Export-text window shows, and every
//! sentence a text export owes afterwards
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/export_text.md`.

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Export text"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "The words on the page are written to a plain text file. Only the words \
     travel — nothing about where they sat, what size they were, or which \
     font they were set in — so a drawing's title block arrives as lines of \
     text rather than as a block."
}

// ---------------------------------------------------------------------------
// Which pages
// ---------------------------------------------------------------------------

/// The heading over the page controls.
#[must_use]
pub const fn pages_heading() -> &'static str {
    "Pages"
}

/// *This page only*, naming the page so the choice is checkable.
#[must_use]
pub fn pages_current(page_number: usize) -> String {
    format!("This page only (page {page_number})")
}

/// *Every page*, with the count, so the operator knows what they are asking
/// for before a long document blocks the window.
#[must_use]
pub fn pages_all(count: usize) -> String {
    format!("Every page ({count})")
}

/// The typed-range radio.
#[must_use]
pub const fn pages_range() -> &'static str {
    "Pages"
}

/// What the range box accepts.
#[must_use]
pub const fn pages_range_hint() -> &'static str {
    "For example 3, or 1-4, or 5,1-2. Page numbers are the ones printed on the \
     paper."
}

/// The typed range names no page.
#[must_use]
pub fn pages_range_invalid(count: usize) -> String {
    format!("That names no page. This document has {count}.")
}

// ---------------------------------------------------------------------------
// Where one page ends and the next begins
// ---------------------------------------------------------------------------

/// The marker line itself, written into the exported file.
#[must_use]
pub fn page_marker(page_number: usize) -> String {
    format!("\n\n----- Page {page_number} -----\n\n")
}

// ---------------------------------------------------------------------------
// How the file is written
// ---------------------------------------------------------------------------

/// The byte-order-mark checkbox.
#[must_use]
pub const fn bom() -> &'static str {
    "Start the file with a byte-order mark"
}

// ---------------------------------------------------------------------------
// The standing losses — said in the window, before the press
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Commit
// ---------------------------------------------------------------------------

/// The Export button.
#[must_use]
pub const fn export_button() -> &'static str {
    "Export"
}

/// The Cancel button.
#[must_use]
pub const fn cancel_button() -> &'static str {
    "Cancel"
}

/// The native save dialog's title.
#[must_use]
pub const fn save_dialog_title() -> &'static str {
    "Export text"
}

// ---------------------------------------------------------------------------
// The receipt — off-canvas, after the fact (rule 4 / decision 059)
// ---------------------------------------------------------------------------

/// The receipt's first line: the file, and what landed in it.
#[must_use]
pub fn wrote(path: &str, pages: usize, characters: usize) -> String {
    let page_word = if pages == 1 { "page" } else { "pages" };
    format!("{pages} {page_word} written to {path} — {characters} characters.")
}

/// Some of the pages asked for produced nothing, and they are named.
#[must_use]
pub fn pages_without_text(page_numbers: &[usize]) -> String {
    const SHOWN: usize = 8;
    let listed = page_numbers
        .iter()
        .take(SHOWN)
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let tail = page_numbers.len().saturating_sub(SHOWN);
    let list = if tail > 0 {
        format!("{listed} and {tail} more")
    } else {
        listed
    };
    let verb = if page_numbers.len() == 1 {
        "carries"
    } else {
        "carry"
    };
    format!(
        "Page(s) {list} {verb} no text pdfcer can read and are empty in the \
         file — most often a scanned sheet. Recognise text, on the File tab, \
         would give them words."
    )
}

/// Text that exists, renders perfectly, and was never recoverable as
/// Unicode.
#[must_use]
pub fn unreadable_fonts(identity: u64, type3: u64) -> String {
    let total = identity.saturating_add(type3);
    format!(
        "{total} font(s) in this document publish no way to turn their glyphs \
         back into characters, so text set in them is missing from the file \
         even though it draws correctly on screen. That is the PDF standard's \
         own answer for these fonts, not a pdfcer limit — no reader can recover \
         those words."
    )
}

/// The plan named no page. Reachable only from a restored or malformed plan.
#[must_use]
pub const fn no_pages() -> &'static str {
    "No pages were named, so nothing was written."
}

/// The extraction itself failed.
#[must_use]
pub fn extract_failed(detail: &str) -> String {
    format!("The document's text could not be read: {detail}")
}

/// The file could not be written.
#[must_use]
pub fn export_failed(detail: &str) -> String {
    format!("The text could not be written: {detail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The empty-page list is capped, and the cap is **disclosed** rather
    /// than silent.
    #[test]
    fn a_long_empty_page_list_says_how_many_it_did_not_show() {
        let many: Vec<usize> = (1..=20).collect();
        let said = pages_without_text(&many);
        assert!(said.contains("and 12 more"), "{said}");
        assert!(said.contains("1, 2, 3, 4, 5, 6, 7, 8"), "{said}");
        // Short lists carry no tail at all.
        assert!(!pages_without_text(&[4]).contains("more"));
        assert!(pages_without_text(&[4]).contains("Page(s) 4 carries"));
    }

    /// The page marker is surrounded by blank lines, so it cannot run on from
    /// the previous page's last line.
    #[test]
    fn the_page_marker_stands_alone() {
        let marker = page_marker(3);
        assert!(marker.starts_with("\n\n") && marker.ends_with("\n\n"));
        assert!(marker.contains("Page 3"));
    }
}
