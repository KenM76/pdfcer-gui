//! # pdfcer_gui_commandtext::text — the label and tooltip of every ribbon command
//!
//! One function per command, each returning a [`CommandText`]. The ribbon's
//! *structural* strings — tab labels, tab questions, group captions, mode
//! labels — live next door in `pdfcer_gui_base::text::ribbon`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-commandtext/text/mod.md`.

use pdfcer_gui_foundation::commandtext::CommandText;

/// The File tab's Save As copy, a module of its own under R2 — the same seam
/// [`annotate`] and [`view`] are drawn on. Re-exported, so callers keep
/// spelling it `pdfcer_gui_commandtext::text::file_save_as`.
mod file;
pub use file::{
    file_export_image, file_export_tables, file_export_text, file_export_word, file_import_text,
    file_new_from_clipboard, file_save_as, pages_insert_from_clipboard,
};

/// **The View tab's entries**, a module of its own under R2.
mod view;

pub use view::*;

/// The **Format tab's** command copy, a module of its own under R2 — the
/// same seam [`file`], [`view`], [`annotate`], [`markupstyle`] and [`arrange`]
/// are drawn on.
///
/// Glob-re-exported, so callers keep spelling it
/// `pdfcer_gui_commandtext::text::format_select_form()`.
mod format;

pub use format::*;

mod region;
pub use region::*;

mod edit;
mod pages;
mod security;
mod tools;
pub use edit::*;
pub use pages::*;
pub use security::*;
pub use tools::*;

// ===========================================================================
// FILE TAB
// ===========================================================================

/// `file.open`
#[must_use]
pub const fn file_open() -> CommandText {
    CommandText::new("Open…", "Open a PDF document (Ctrl+O).")
}

/// `file.new`
#[must_use]
pub const fn file_new() -> CommandText {
    CommandText::new(
        "New",
        "Make a new document: one blank A4 page (Ctrl+N). It replaces what is open. Use Save a \
         copy to keep it; it is asked where to write every time, so the document itself stays \
         untitled.",
    )
}

/// `file.new_from_template`
#[must_use]
pub const fn file_new_from_template() -> CommandText {
    CommandText::new(
        "New from template…",
        "Choose a page size and make a new document: A0 to A6, Letter, Legal, Tabloid, the ANSI \
         engineering sizes, or a size you type. It replaces what is open.",
    )
}

/// `file.close`
#[must_use]
pub const fn file_close() -> CommandText {
    CommandText::new(
        "Close",
        "Close this document (Ctrl+W). You are asked what to do about unsaved edits \
         first. Your other open documents stay open.",
    )
}

/// `file.save`
#[must_use]
pub const fn file_save() -> CommandText {
    CommandText::new(
        "Save",
        "Save this document over the file you opened (Ctrl+S). The edits are appended as an \
         update, so the previous version stays inside the file and nothing is thrown away. Use \
         Save a copy to write somewhere else instead.",
    )
}

/// `file.save_copy`
#[must_use]
pub const fn file_save_copy() -> CommandText {
    CommandText::new(
        "Save a copy…",
        "Write the document, including unsaved edits, to a file you choose (Ctrl+Shift+S). The \
         original is never overwritten unless you pick it, and the edits are appended as an \
         update so the previous version stays intact inside the file.",
    )
}

/// `file.save_compacted`
#[must_use]
pub const fn file_save_compacted() -> CommandText {
    CommandText::new(
        "Save a compacted copy…",
        "Write the whole document fresh to a file you choose, dropping anything no longer \
         used. Unlike Save a copy, this does NOT keep the previous version inside the \
         file and CANNOT keep a digital signature — so the copy may be much smaller, \
         and your original is left untouched. Use it after removing pages, images or \
         embedded fonts.",
    )
}

/// `file.reduce_size`
#[must_use]
pub const fn file_reduce_size() -> CommandText {
    CommandText::new(
        "Reduce file size…",
        "Open Save a compacted copy starting from the Standard preset: pictures above 225 \
         pixels per inch are scaled to 150 and page thumbnails are removed. The window shows \
         the new size before you save, and every choice can be changed there. Your original \
         is left untouched.",
    )
}

/// `file.fit_size`
#[must_use]
pub const fn file_fit_size() -> CommandText {
    CommandText::new(
        "Fit to a size…",
        "Open Save a compacted copy with Fit under switched on, at half the plain copy's \
         size. Colour and grey pictures are stored at lower JPEG quality, then lower \
         resolution, until the copy fits, and the window says what it took. Your original \
         is left untouched.",
    )
}

/// `edit.reflow_block`
#[must_use]
pub const fn edit_reflow_block() -> CommandText {
    CommandText::new(
        "Reflow paragraph",
        "Re-wrap a paragraph so its lines fill their box again, after retyping a sentence that \
         made a line too long or too short. First choose Edit text and click inside the \
         paragraph, then press this. It needs real prose — a title-block cell or a single \
         label is not a paragraph and cannot be re-wrapped — and it works on the document as \
         you opened it, so if you have already changed this file, save it and open it again \
         first.",
    )
}

/// `edit.paragraphs`
#[must_use]
pub const fn edit_paragraphs() -> CommandText {
    CommandText::new(
        "Paragraphs",
        "When this is on, clicking in a line of a paragraph opens the whole paragraph, and it \
         re-wraps as you type. Turn it off to edit one line at a time, for a table cell or a \
         label that only looks like a paragraph. It applies to your next click.",
    )
}

/// `edit.paragraphs_page`
#[must_use]
pub const fn edit_paragraphs_page() -> CommandText {
    CommandText::new(
        "Paragraphs on this page",
        "Turn paragraphs on or off for this page alone, or for the pages picked in the \
         thumbnails, whatever Paragraphs says for the rest. Pressed when a click on this page \
         opens the whole paragraph. It lasts while the document is open.",
    )
}

/// `edit.paragraph_here`
#[must_use]
pub const fn edit_paragraph_here() -> CommandText {
    CommandText::new(
        "This paragraph",
        "Pressed when the paragraph you are typing in is open whole. Press it to edit this \
         paragraph one line at a time, or press it on a line to open its whole paragraph, \
         whatever Paragraphs says for the rest of the page. It lasts while the document is \
         open.",
    )
}

/// `file.export_dxf`
#[must_use]
pub const fn file_export_dxf() -> CommandText {
    CommandText::new(
        "Export DXF…",
        "Write this page's lines, curves and text out as a DXF file that CAD and CNC software \
         can open.",
    )
}

/// `file.stamp_collection` — `OPERATOR_REQUESTS.md` **O169**.
#[must_use]
pub const fn file_stamp_collection() -> CommandText {
    CommandText::new(
        "Save as stamp collection",
        "Turn this document's pages into named stamps that appear in Acrobat's \
         stamp menu — one page per stamp, one file per category.",
    )
}

/// `file.import_form_data`
#[must_use]
pub const fn file_import_form_data() -> CommandText {
    CommandText::new(
        "Import form data…",
        "Fill this document's form from an FDF, XFDF or CSV file, replacing any values it \
         names. One Ctrl+Z takes the whole import back.",
    )
}

/// `file.export_form_data`
#[must_use]
pub const fn file_export_form_data() -> CommandText {
    CommandText::new(
        "Export form data…",
        "Write this document's filled form values out as FDF, XFDF or CSV.",
    )
}

/// `file.copy_page_text`
#[must_use]
pub const fn file_copy_page_text() -> CommandText {
    CommandText::new(
        "Copy page text",
        "Copy this page's text to the clipboard (Ctrl+Shift+C). Where a PDF does not say where \
         words and lines end, pdfcer works it out from the position of the letters, and says \
         how much of the copy that was.",
    )
}

/// `file.copy_document_text`
#[must_use]
pub const fn file_copy_document_text() -> CommandText {
    CommandText::new(
        "Copy document text",
        "Copy every page's text to the clipboard. On a long document this can take a few \
         seconds, during which the window will not respond.",
    )
}

/// `file.print`
#[must_use]
pub const fn file_print() -> CommandText {
    CommandText::new(
        "Print…",
        "Set up and print this document. Nothing prints until you press Print in the dialog.",
    )
}

/// `file.printer_marks`
#[must_use]
pub const fn file_printer_marks() -> CommandText {
    CommandText::new(
        "Printer's marks…",
        "Add crop, bleed and registration marks, colour bars and a page-information line \
         outside the trimmed page. Each sheet grows to hold them.",
    )
}

/// `file.imposition`
#[must_use]
pub const fn file_imposition() -> CommandText {
    CommandText::new(
        "Imposition…",
        "Lay the pages out as a booklet, several to a sheet, or a poster, and save that as a new PDF. Nothing is printed.",
    )
}

/// `file.network_print`
#[must_use]
pub const fn file_network_print() -> CommandText {
    CommandText::new(
        "Send to network printer…",
        "Send this document straight to a network printer by its address. The printer \
         lays the pages out itself; staple, punch, fold and tray appear when it offers them.",
    )
}

/// `file.fix_hairlines`
#[must_use]
pub const fn file_fix_hairlines() -> CommandText {
    CommandText::new(
        "Fix hairlines…",
        "Widen every line too thin to print to a minimum width. Needs an open document in Edit mode.",
    )
}

/// `file.flatten_transparency`
#[must_use]
pub const fn file_flatten_transparency() -> CommandText {
    CommandText::new(
        "Flatten transparency…",
        "Redraw transparent areas as opaque artwork that prints the same. Needs an open document in Edit mode.",
    )
}

/// `file.convert_colours`
#[must_use]
pub const fn file_convert_colours() -> CommandText {
    CommandText::new(
        "Convert colours…",
        "Convert RGB, Lab and other colours to a press profile or the document's output intent. Needs an open document in Edit mode.",
    )
}

/// `file.convert_to_pdfx`
#[must_use]
pub const fn file_convert_to_pdfx() -> CommandText {
    CommandText::new(
        "Convert to PDF/X…",
        "Make the document a PDF/X file for a printing press: flatten, convert colours, set the output profile, then check. Needs an open document in Edit mode.",
    )
}

/// `file.ink_manager`
#[must_use]
pub const fn file_ink_manager() -> CommandText {
    CommandText::new(
        "Ink Manager…",
        "List every ink the document names; print a spot ink as another ink or convert it to process colours. Needs an open document in Edit mode.",
    )
}

/// `file.properties`
#[must_use]
pub const fn file_properties() -> CommandText {
    CommandText::new(
        "Properties",
        "The properties of whatever is selected on the page — an object, a mark you have \
         placed, or a form field.",
    )
}

/// `file.fonts`
#[must_use]
pub const fn file_fonts() -> CommandText {
    CommandText::new(
        "Fonts",
        "Show every font this document declares — type, encoding, embedded size, and whether \
         its embedded program could be removed.",
    )
}

/// `file.settings`
#[must_use]
pub const fn file_settings() -> CommandText {
    CommandText::new(
        "Settings…",
        "Choose how pdfcer reads and writes documents where the PDF standard leaves the answer \
         open — colour, printing separations, text extraction. Your choices are kept in a file \
         beside the program and survive restarts.",
    )
}

/// `file.shortcuts`
#[must_use]
pub const fn file_shortcuts() -> CommandText {
    CommandText::new("Keyboard shortcuts", "Show every keyboard shortcut.")
}

/// `file.about`
#[must_use]
pub const fn file_about() -> CommandText {
    CommandText::new(
        "About pdfcer",
        "Show this build's version, pdfcer's own licence, and the third-party material included \
         in the program.",
    )
}

/// `file.ocr`
#[must_use]
pub const fn file_ocr() -> CommandText {
    CommandText::new(
        "Recognise text…",
        "Read the words in a scanned page and add them as invisible text behind the image, so \
         Find and copy work. Every word is a guess and this recogniser scores none of them, so \
         you are shown what it read before anything is saved. The page still looks the same and \
         the scan is never re-encoded. Running it again replaces the text it recognised before.",
    )
}

/// `file.remove_ocr`
///
/// Says which text goes (pdfcer's own recognition only) and that the page's
/// look is untouched; greyed only while no document is open.
#[must_use]
pub const fn file_remove_ocr() -> CommandText {
    CommandText::new(
        "Remove OCR text",
        "Take out the invisible text pdfcer recognised in this document. The pages look the \
         same; Find and copy stop seeing that text. Text recognised by other programs is left \
         alone. One Ctrl+Z puts it all back. Greyed while no document is open.",
    )
}

/// File ▸ Recognise ▸ Straighten scans…. Says what turns and what does not,
/// and that pages with text are skipped by default.
#[must_use]
pub const fn file_deskew() -> CommandText {
    CommandText::new(
        "Straighten scans…",
        "Measure how far each scanned page is tilted and turn the scan back level. Pages that already have text are skipped unless you say otherwise, because that text would not turn with the picture. One Ctrl+Z undoes the run. Greyed while no document is open.",
    )
}

/// File ▸ Recognise ▸ Enlarge scans.
#[must_use]
pub const fn file_enlarge_scans() -> CommandText {
    CommandText::new(
        "Enlarge scans…",
        "Give each scanned page's picture more pixels, smoothed between the ones it has, at the same place and size on the page. It adds no detail; it helps OCR read small print and makes a coarse scan less blocky when zoomed in. The file grows. One Ctrl+Z undoes the run. Greyed while no document is open.",
    )
}

// ===========================================================================
// MARKUP AND MEASURE — in `annotate`
//
// **A module of its own under R2**, at the seam that module's header argues
// for: these two tabs are what an operator *adds on top of* the page,
// which is the line `app::modes::Capabilities` already draws between
// `edit_content` and the two authoring flags, and the line `pdfcer_gui_chrome::manifest`
// already draws by keeping `markup.rs` and `measure.rs` as files of their own.
//
// Re-exported by name — not by glob — so every call site still writes
// `t::markup_rectangle()` and nothing outside `text/` learns the catalog was
// split, while a function added over there still has to be named here to reach
// the crate. The catalog's discipline is that every operator-visible string is
// named somewhere a reviewer looks.
// ===========================================================================
pub mod annotate;

pub use annotate::{
    markup_add_node, markup_arrow, markup_attach_file, markup_callout, markup_cloud,
    markup_comments, markup_ellipse, markup_finish, markup_flatten, markup_flatten_page,
    markup_highlight, markup_ink, markup_insert_text, markup_paste_image_stamp, markup_polygon,
    markup_polyline, markup_rectangle, markup_remove_node, markup_remove_stroke,
    markup_replace_text, markup_screen, markup_sound, markup_squiggly, markup_stamp,
    markup_sticky_note, markup_store_appearances, markup_strikeout, markup_text_box,
    markup_underline, measure_area, measure_centre_line, measure_finish, measure_length,
    measure_linear, measure_manage_groups, measure_perimeter, measure_radius_diameter,
    measure_set_scale, measure_two_line,
};

/// The five Format ▸ Markup controls, a module of their own under **R2**.
/// The seam is [`annotate`]'s, one step along the same line — that module
/// holds the strings of the commands that
/// **place** a mark, and this one the strings of the commands that **restyle
/// one already placed**. Re-exported by name, not by glob, so a function added
/// over there still has to be named here to reach the crate.
pub mod markupstyle;

pub use markupstyle::{
    format_arrowheads, format_colour, format_fill, format_line_style, format_line_width,
    format_opacity,
};

/// The four Markup ▸ Arrange controls, a module of their own under **R2**
/// for [`markupstyle`]'s reason and along the same seam one step further:
/// [`annotate`] holds the strings of the commands that **place** a mark,
/// `markupstyle` those that **restyle** one already placed, and this one those
/// that **re-depth** one already placed. Its header carries why all four labels
/// are borrowed verbatim from five reference applications and why not one of
/// them may say *z-order*.
pub mod arrange;
/// The labels of Group and Ungroup.
pub mod grouping;

pub use grouping::{edit_group, edit_ungroup, markup_group, markup_ungroup};

pub use arrange::{
    edit_bring_forward, edit_bring_to_front, edit_send_backward, edit_send_to_back,
    markup_bring_forward, markup_bring_to_front, markup_send_backward, markup_send_to_back,
};

/// The Format ▸ Nodes controls.
pub mod nodeshape;

pub use nodeshape::{
    format_node_corner, format_node_insert, format_node_smooth, format_node_symmetric,
    format_path_continue, format_path_open, format_segment_curve, format_segment_line,
};

// ===========================================================================
// MODES
//
// Not ribbon commands: these are the three positions of the selector at the
// far right of the tab row, reachable from the keymap. They are registered
// commands because a key binding resolves against the registry, and because
// the mode selector is a control like any other.
//
// Each tooltip states the rule that makes the feature safe — a mode changes
// what is VISIBLE and never makes a visible control silently inert. That
// distinction is the whole difference between this and the `editing_enabled`
// master toggle it replaces.
// ===========================================================================

/// `mode.read`
#[must_use]
pub const fn mode_read() -> CommandText {
    CommandText::new(
        "Read",
        "Show only what a reader needs: File and View (Ctrl+1). Nothing is hidden from the \
         document — only from the interface — and your edits are untouched.",
    )
}

/// `mode.review`
#[must_use]
pub const fn mode_review() -> CommandText {
    CommandText::new(
        "Review",
        "Add the Pages, Markup and Measure tabs (Ctrl+2) — comment on a drawing, measure it, \
         and reorganise the sheets, without the content-editing tools.",
    )
}

/// `mode.edit`
#[must_use]
pub const fn mode_edit() -> CommandText {
    CommandText::new("Edit", "Show every tab (Ctrl+3).")
}

/// The properties every command's copy must hold — one label per command,
/// no two labels alike, every tooltip a sentence. Split out under R2; see
/// that module's header.
#[cfg(test)]
mod tests;
