//! # `text::print::impose` — several pages per sheet, and booklets
//!
//! The words for `pdfcer_gui_printdialog::print::impose`. Acrobat's names are
//! kept (*Multiple*, *Booklet*, *Pages per sheet*, *Page order*, *Binding*).

use pdfcer_print::imposition::{
    BandOrder, BandSides, Binding, BookletInstructions, BookletSubset, PageOrder,
};

/// The sizing choice for several pages per sheet.
#[must_use]
pub const fn sizing_mode_multiple() -> &'static str {
    "Multiple"
}

/// Hover on Multiple.
#[must_use]
pub const fn sizing_mode_multiple_tooltip() -> &'static str {
    "Print several pages on each sheet."
}

/// The sizing choice for a booklet.
#[must_use]
pub const fn sizing_mode_booklet() -> &'static str {
    "Booklet"
}

/// Hover on Booklet.
#[must_use]
pub const fn sizing_mode_booklet_tooltip() -> &'static str {
    "Print two pages on each side of each sheet, ordered so the stack folds \
     in half into a booklet that reads in order."
}

/// Label on the pages-per-sheet choice.
#[must_use]
pub const fn pages_per_sheet() -> &'static str {
    "Pages per sheet"
}

/// Label on the page-order choice.
#[must_use]
pub const fn page_order() -> &'static str {
    "Page order"
}

/// One page order's name.
#[must_use]
pub const fn order(order: PageOrder) -> &'static str {
    match order {
        PageOrder::Horizontal => "Horizontal",
        PageOrder::HorizontalReversed => "Horizontal reversed",
        PageOrder::Vertical => "Vertical",
        PageOrder::VerticalReversed => "Vertical reversed",
    }
}

/// The border checkbox.
#[must_use]
pub const fn border() -> &'static str {
    "Print page border"
}

/// The auto-rotate checkbox.
#[must_use]
pub const fn rotate() -> &'static str {
    "Auto-rotate pages"
}

/// Hover on auto-rotate.
#[must_use]
pub const fn rotate_tooltip() -> &'static str {
    "Turn a page a quarter turn clockwise when it then prints larger."
}

/// Label on the binding choice.
#[must_use]
pub const fn binding_label() -> &'static str {
    "Binding"
}

/// One binding's name.
#[must_use]
pub const fn binding(binding: Binding) -> &'static str {
    match binding {
        Binding::Left => "Left",
        Binding::Right => "Right",
        Binding::LeftTall => "Left (tall)",
        Binding::RightTall => "Right (tall)",
    }
}

/// Hover on the binding choice.
#[must_use]
pub const fn binding_tooltip() -> &'static str {
    "Left and Right fold down the middle of a sideways sheet; the tall \
     choices fold across the middle of an upright one. Right is for \
     right-to-left reading."
}

/// Label on the sides choice.
#[must_use]
pub const fn subset_label() -> &'static str {
    "Sides"
}

/// One sides choice's name.
#[must_use]
pub const fn subset(subset: BookletSubset) -> &'static str {
    match subset {
        BookletSubset::BothSides => "Both sides",
        BookletSubset::FrontOnly => "Front side only",
        BookletSubset::BackOnly => "Back side only",
    }
}

/// Label before the booklet's sheet range.
#[must_use]
pub const fn sheets_from() -> &'static str {
    "Sheets"
}

/// Between the two ends of the sheet range.
#[must_use]
pub const fn sheets_to() -> &'static str {
    "to"
}

/// Hover on the sheet range.
#[must_use]
pub const fn sheets_tooltip() -> &'static str {
    "Physical sheets of the booklet, counted from the outside in. Sheet 1 \
     carries the cover. Pages are chosen on the left as usual."
}

/// Label on the booklets-per-sheet count.
#[must_use]
pub const fn per_sheet() -> &'static str {
    "Booklets per sheet"
}

/// Hover on the booklets-per-sheet count.
#[must_use]
pub const fn per_sheet_tooltip() -> &'static str {
    "Print several booklet sheets in bands on one sheet of paper, then cut \
     them apart. 1 is an ordinary booklet."
}

/// Label on the band order.
#[must_use]
pub const fn band_order_label() -> &'static str {
    "Bands"
}

/// One band order's name.
#[must_use]
pub const fn band_order(order: BandOrder) -> &'static str {
    match order {
        BandOrder::CutAndStack => "Cut and stack",
        BandOrder::Sequential => "In sequence",
        BandOrder::Repeat => "Copies of the booklet",
    }
}

/// Hover on the band order.
#[must_use]
pub const fn band_order_tooltip() -> &'static str {
    "Cut and stack: one cut through the pile gives piles already in order. \
     In sequence: each sheet carries consecutive booklet sheets, sorted after \
     cutting. Copies: every band is the same booklet sheet."
}

/// Label on the printed-sides choice.
#[must_use]
pub const fn band_sides_label() -> &'static str {
    "Printed"
}

/// One printed-sides choice's name.
#[must_use]
pub const fn band_sides(sides: BandSides) -> &'static str {
    match sides {
        BandSides::Double => "Two-sided",
        BandSides::SinglePasted => "One-sided, pasted back to back",
        BandSides::SingleFolded => "One-sided, folded leaves",
    }
}

/// Hover on the printed-sides choice.
#[must_use]
pub const fn band_sides_tooltip() -> &'static str {
    "One-sided needs no two-sided printer. Pasted: every face prints on the \
     front and pieces are pasted back to back. Folded leaves: each piece is \
     folded in half with the print outside and bound on the open edges."
}

/// Label on the printed-instructions choice.
#[must_use]
pub const fn instructions_label() -> &'static str {
    "Assembly steps"
}

/// One printed-instructions choice's name.
#[must_use]
pub const fn instructions(choice: BookletInstructions) -> &'static str {
    match choice {
        BookletInstructions::None => "Not printed",
        BookletInstructions::Page => "On an extra page",
        BookletInstructions::Margin => "A line on every sheet",
    }
}

/// The cut-marks checkbox.
#[must_use]
pub const fn cut_marks() -> &'static str {
    "Cut marks"
}

/// Hover on cut marks.
#[must_use]
pub const fn cut_marks_tooltip() -> &'static str {
    "Lines along the band edges, on the front of each sheet."
}

/// What Multiple made.
#[must_use]
pub fn nup_caption(rows: usize, columns: usize, sheets: usize, turned: usize) -> String {
    let sheets_word = if sheets == 1 { "sheet" } else { "sheets" };
    let mut s = format!("{columns} × {rows} pages per sheet, {sheets} {sheets_word}.");
    if turned > 0 {
        let pages = if turned == 1 { "page" } else { "pages" };
        s.push_str(&format!(" {turned} {pages} turned to fit."));
    }
    s
}

/// What Booklet made.
#[must_use]
pub fn booklet_caption(printed: (usize, usize), total: usize, blanks: usize) -> String {
    let mut s = if printed == (1, total) {
        let word = if total == 1 { "sheet" } else { "sheets" };
        format!("{total} {word}, folded once.")
    } else {
        format!("Sheets {}–{} of {total}.", printed.0, printed.1)
    };
    if blanks > 0 {
        let word = if blanks == 1 { "page is" } else { "pages are" };
        s.push_str(&format!(
            " {blanks} blank {word} added: a folded booklet needs a multiple of four."
        ));
    }
    s
}

/// What to do between the two passes of a one-sided booklet, if anything.
#[must_use]
pub const fn booklet_flip(subset: BookletSubset) -> Option<&'static str> {
    match subset {
        BookletSubset::BothSides => Some("Needs two-sided printing, flipped on the short edge."),
        BookletSubset::FrontOnly => Some(
            "Then put the printed stack back in the tray, turned over, \
             without reordering it, and print Back side only.",
        ),
        BookletSubset::BackOnly => Some(
            "Load the stack printed with Front side only, turned over and in \
             the same order, before printing.",
        ),
    }
}

/// Why the pages could not be laid out.
#[must_use]
pub fn impose_refused(reason: &str) -> String {
    format!("Can't lay the pages out: {reason}.")
}

/// The Position tab while Multiple or Booklet is on.
#[must_use]
pub const fn impose_positions_fixed() -> &'static str {
    "Each page's position is set by the layout chosen on the Pages tab."
}

/// The commit's refusal when an imposed sheet is too large to draw.
#[must_use]
pub const fn impose_sheet_too_large() -> &'static str {
    "A sheet is too large to render at this resolution. Lower the resolution \
     and try again."
}

/// The button that saves the chosen layout as a PDF instead of printing it.
#[must_use]
pub const fn save_pdf() -> &'static str {
    "Save as PDF…"
}

/// [`save_pdf`]'s hover.
#[must_use]
pub const fn save_pdf_hover() -> &'static str {
    "Save these sheets, laid out as chosen here, as a new PDF on the paper \
     shown. Nothing is printed and this document is not changed."
}

/// The save dialog's title.
#[must_use]
pub const fn save_pdf_title() -> &'static str {
    "Save the laid-out sheets as"
}

/// What was written.
#[must_use]
pub fn saved_pdf(sides: usize, w_mm: u32, h_mm: u32, path: &str) -> String {
    format!("Saved {sides} sheet side(s) on {w_mm} x {h_mm} mm paper to {path}.")
}

/// Why nothing was written.
#[must_use]
pub fn save_pdf_failed(why: &str) -> String {
    format!("The laid-out PDF was not saved: {why}")
}

/// The Imposition window's title.
#[must_use]
pub const fn imposer_title() -> &'static str {
    "Imposition"
}

/// Before the sheet-size choice.
#[must_use]
pub const fn imposer_sheet() -> &'static str {
    "Sheet"
}

/// The sheet-size entry that keeps the first page's own size.
#[must_use]
pub fn imposer_first_page(w_mm: u32, h_mm: u32) -> String {
    format!("As the first page ({w_mm} x {h_mm} mm)")
}

/// Before the margin field.
#[must_use]
pub const fn imposer_margin() -> &'static str {
    "Margin"
}

/// [`imposer_margin`]'s hover.
#[must_use]
pub const fn imposer_margin_hover() -> &'static str {
    "Left blank on every edge of each sheet."
}

/// Before the page-range field.
#[must_use]
pub const fn imposer_pages() -> &'static str {
    "Pages (blank for all)"
}

/// The window's button that closes it without saving.
#[must_use]
pub const fn imposer_cancel() -> &'static str {
    "Cancel"
}
