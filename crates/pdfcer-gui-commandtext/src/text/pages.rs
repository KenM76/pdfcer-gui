//! The Pages tab's command copy.

use super::CommandText;

// ===========================================================================
// PAGES TAB
//
// Every command here operates on THIS document's page set and respects the
// thumbnail rail's selection when there is one. That is the tab's
// organising rule and it is what distinguishes it from Tools, which
// produces new files. The tooltips say so where the distinction is easy to
// get wrong — `pages.merge_into` against `tools.merge_files` especially.
// ===========================================================================

/// `pages.insert_blank`
#[must_use]
pub const fn pages_insert_blank() -> CommandText {
    CommandText::new(
        "Insert blank…",
        "Insert one or more blank pages, the size of the current page or a standard sheet, before or after it.",
    )
}

/// `pages.insert_from_file`
#[must_use]
pub const fn pages_insert_from_file() -> CommandText {
    CommandText::new(
        "Insert from file…",
        "Insert the pages of another PDF into this document, before or after the page you have \
         selected.",
    )
}

/// `pages.delete`
#[must_use]
pub const fn pages_delete() -> CommandText {
    CommandText::new(
        "Delete pages",
        "Remove the selected pages from this document. Undo reverses it.",
    )
}

/// `pages.extract`
#[must_use]
pub const fn pages_extract() -> CommandText {
    CommandText::new(
        "Extract…",
        "Write the selected pages out as a new PDF. This document is left unchanged.",
    )
}

/// `pages.move_up`
#[must_use]
pub const fn pages_move_up() -> CommandText {
    CommandText::new(
        "Move up",
        "Move the selected pages one place earlier in the document (Alt+Up).",
    )
}

/// `pages.move_down`
#[must_use]
pub const fn pages_move_down() -> CommandText {
    CommandText::new(
        "Move down",
        "Move the selected pages one place later in the document (Alt+Down).",
    )
}

/// `pages.split`
#[must_use]
pub const fn pages_split() -> CommandText {
    CommandText::new(
        "Split…",
        "Split this document into several files at page boundaries you choose.",
    )
}

/// `pages.merge_into`
#[must_use]
pub const fn pages_merge_into() -> CommandText {
    CommandText::new(
        "Merge into this document…",
        "Add the pages of one or more other PDFs to this document. To combine files into a new \
         one instead, leaving this document alone, use Tools > Merge files.",
    )
}

/// `pages.rotate_left`
#[must_use]
pub const fn pages_rotate_left() -> CommandText {
    CommandText::new(
        "Rotate left",
        "Turn the selected pages 90° counter-clockwise ([). This changes the document, not \
         just the view, and is saved with it — use Undo to reverse it.",
    )
}

/// `pages.rotate_right`
#[must_use]
pub const fn pages_rotate_right() -> CommandText {
    CommandText::new(
        "Rotate right",
        "Turn the selected pages 90° clockwise (]). This changes the document, not just the \
         view, and is saved with it — use Undo to reverse it.",
    )
}

/// `pages.crop`
#[must_use]
pub const fn pages_crop() -> CommandText {
    CommandText::new(
        "Crop…",
        "Hide the edges of the selected pages by a margin from each side. Nothing is \
         deleted and the paper stays the same size; Show whole sheet brings every edge back.",
    )
}

/// `pages.bates`
#[must_use]
pub const fn pages_bates() -> CommandText {
    CommandText::new(
        "Bates numbering…",
        "Stamp a running number, with an optional prefix and suffix, on every page or on the pages picked in the page rail.",
    )
}

/// `pages.header_footer`
#[must_use]
pub const fn pages_header_footer() -> CommandText {
    CommandText::new(
        "Header & footer…",
        "Write a line of text, with the page number and count if you like, along the top \
         or bottom of every page or of the pages picked in the page rail.",
    )
}

/// `pages.bates_remove`
#[must_use]
pub const fn pages_bates_remove() -> CommandText {
    CommandText::new(
        "Remove Bates numbers",
        "Take off the Bates numbers pdfcer stamped, from every page or from the pages picked in the page rail. Numbers stamped by another program are left alone.",
    )
}

/// `pages.labels`
#[must_use]
pub const fn pages_labels() -> CommandText {
    CommandText::new(
        "Number pages…",
        "Choose how pages are numbered in the page box and thumbnails — for example i, ii, iii for front matter, then 1 onwards. Nothing is printed on the pages.",
    )
}

/// `pages.resize`.
#[must_use]
pub const fn pages_resize() -> CommandText {
    CommandText::new(
        "Sheet size…",
        "Put the selected pages on a different size of paper. This changes the paper only — \
         nothing on the page moves and nothing is scaled to fit, so a smaller sheet crops the \
         drawing rather than shrinking it. The window shows what would fall off before you \
         commit.",
    )
}
