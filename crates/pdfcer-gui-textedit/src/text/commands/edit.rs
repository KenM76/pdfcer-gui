//! The Edit tab's command copy.

use super::CommandText;

// ===========================================================================
// EDIT TAB
// ===========================================================================

/// `edit.text`
#[must_use]
pub const fn edit_text() -> CommandText {
    CommandText::new(
        "Edit text",
        "Edit words already on this page — fix a typo, resize, or recolour existing text \
         (Ctrl+E). To add brand-new page text instead, use Add text.",
    )
}

/// `edit.add_text`
#[must_use]
pub const fn edit_add_text() -> CommandText {
    CommandText::new(
        "Add text",
        "Add new text to the page itself — a label, caption or note that becomes real, \
         permanent page content, exactly like the text already here (Ctrl+Shift+E). For a \
         removable comment instead, use Markup > Text box.",
    )
}

/// `edit.insert_image`
#[must_use]
pub const fn edit_insert_image() -> CommandText {
    CommandText::new("Image…", "Place an image file on this page.")
}

/// `edit.insert_link`
#[must_use]
pub const fn edit_insert_link() -> CommandText {
    CommandText::new(
        "Link…",
        "Draw a box on this page that goes to a page, a web address or a named destination.",
    )
}

/// `edit.insert_3d`
#[must_use]
pub const fn edit_insert_3d() -> CommandText {
    CommandText::new(
        "3D model…",
        "Place a U3D, PRC or STEP model on this page, as Acrobat's 3D tool does. \
         Save one back out from the Attachments panel.",
    )
}

/// `edit.attachments`
#[must_use]
pub const fn edit_attachments() -> CommandText {
    CommandText::new(
        "Attachments",
        "The files this document carries inside itself — attach one, save one out, or remove one. \
         They appear on no page.",
    )
}

/// `edit.align`
#[must_use]
pub const fn edit_align() -> CommandText {
    CommandText::new(
        "Align and Distribute",
        "Line up the selected objects, or space them evenly.",
    )
}

/// `edit.align_left`
#[must_use]
pub const fn edit_align_left() -> CommandText {
    CommandText::new(
        "Align left edges",
        "Line up the selected objects' left edges, against whatever the Align panel matches to. Ctrl+Alt+4.",
    )
}

/// `edit.align_right`
#[must_use]
pub const fn edit_align_right() -> CommandText {
    CommandText::new(
        "Align right edges",
        "Line up the selected objects' right edges, against whatever the Align panel matches to. Ctrl+Alt+6.",
    )
}

/// `edit.align_top`
#[must_use]
pub const fn edit_align_top() -> CommandText {
    CommandText::new(
        "Align top edges",
        "Line up the selected objects' top edges, against whatever the Align panel matches to. Ctrl+Alt+8.",
    )
}

/// `edit.align_bottom`
#[must_use]
pub const fn edit_align_bottom() -> CommandText {
    CommandText::new(
        "Align bottom edges",
        "Line up the selected objects' bottom edges, against whatever the Align panel matches to. Ctrl+Alt+2.",
    )
}

/// `edit.align_centre_x`
#[must_use]
pub const fn edit_align_centre_x() -> CommandText {
    CommandText::new(
        "Centre left to right",
        "Line up the selected objects' centres on one vertical line, against whatever the Align panel matches to. Ctrl+Alt+7.",
    )
}

/// `edit.align_centre_y`
#[must_use]
pub const fn edit_align_centre_y() -> CommandText {
    CommandText::new(
        "Centre top to bottom",
        "Line up the selected objects' centres on one horizontal line, against whatever the Align panel matches to. Ctrl+Alt+1.",
    )
}

/// `edit.align_centre`
#[must_use]
pub const fn edit_align_centre() -> CommandText {
    CommandText::new(
        "Centre both ways",
        "Put the selected objects' centres on one point, against whatever the Align panel matches to. Ctrl+Alt+5.",
    )
}

/// **Text field** — the box an operator types into.
#[must_use]
pub const fn edit_form_text_field() -> CommandText {
    CommandText::new(
        "Text field",
        "A box to type into. Click where you want it, or drag out the exact size.",
    )
}

/// **Check box** — one independent on/off box.
#[must_use]
pub const fn edit_form_check_box() -> CommandText {
    CommandText::new(
        "Check box",
        "A single box that is either ticked or not. Click where you want it, or drag out the exact size.",
    )
}

/// **Radio button** — one of a group.
#[must_use]
pub const fn edit_form_radio_button() -> CommandText {
    CommandText::new(
        "Radio button",
        "One of a set, where choosing one clears the others. Give them the same group name to make them alternatives.",
    )
}

/// **Choice** — a drop-down or list.
#[must_use]
pub const fn edit_form_choice() -> CommandText {
    CommandText::new(
        "Drop-down",
        "A list of options to choose from. Click where you want it, or drag out the exact size.",
    )
}

/// **Select everything on this page, including what has slid off it.**
#[must_use]
pub const fn edit_select_all() -> CommandText {
    CommandText::new(
        "Select all",
        "Selects everything drawn on this page, including anything moved off the edge of the sheet and out of reach of the mouse.",
    )
}

/// **Push button** — authorable, inert, and greyed until pdfcer can run actions.
#[must_use]
pub const fn edit_form_push_button() -> CommandText {
    CommandText::new("Button", "A button that runs an action when pressed.")
}

/// Why the push button is greyed.
#[must_use]
pub const fn edit_form_push_button_unavailable() -> &'static str {
    "pdfcer can place a button but cannot yet run what a button does, so one placed now would do nothing when pressed."
}

pub const fn edit_form_create_field() -> CommandText {
    CommandText::new(
        "Create field",
        "Add a new form field to the page. Click where you want it, or drag out the exact size.",
    )
}

#[must_use]
/// `edit.form_manage_fields`
pub const fn edit_form_manage_fields() -> CommandText {
    CommandText::new(
        "Manage fields",
        "Open the Forms panel to list every field in this document, fill it, rename it or \
         remove it.",
    )
}

/// `edit.form_repair_fonts`
#[must_use]
pub const fn edit_form_repair_fonts() -> CommandText {
    CommandText::new(
        "Repair fonts",
        "Fix a form whose filled values Acrobat shows blank: each font the form keeps inline is moved into an object of its own. Nothing changes how the form looks here.",
    )
}

/// `edit.form_use_as_default`
#[must_use]
pub const fn edit_form_use_as_default() -> CommandText {
    CommandText::new(
        "Use as default look",
        "Place every new field with this field's fill, outline colour and outline width. The Style group on the Forms tab shows and changes the same look.",
    )
}

/// `edit.form_flatten`
#[must_use]
pub const fn edit_form_flatten() -> CommandText {
    CommandText::new(
        "Flatten",
        "Turn the filled values into ordinary page content, so they draw everywhere but can no \
         longer be edited as fields.",
    )
}

/// `edit.find`
#[must_use]
pub const fn edit_find() -> CommandText {
    CommandText::new(
        "Find",
        "Search the text drawn on this document's pages, and highlight every hit (Ctrl+F). Form fields, comments, bookmarks and attachments are not searched, and a word the producer split across two text runs is not found.",
    )
}

/// `edit.redact`
#[must_use]
pub const fn edit_redact() -> CommandText {
    CommandText::new(
        "Redact",
        "Mark what is to be permanently removed — a whole page, every occurrence of some text, \
         or everything matching a pattern. Marking is reversible, and so is applying until the \
         file is written; once it is written, that cannot be undone.",
    )
}

/// `edit.redact_apply`
#[must_use]
pub const fn edit_redact_apply() -> CommandText {
    CommandText::new(
        "Apply redactions",
        "Permanently remove everything the redaction marks cover. By default this happens when \
         you next save, and can be cancelled until then; once the file is written it cannot be \
         undone.",
    )
}

/// `edit.undo`
#[must_use]
pub const fn edit_undo() -> CommandText {
    CommandText::new("Undo", "Undo the last change (Ctrl+Z).")
}

/// `edit.redo`
#[must_use]
pub const fn edit_redo() -> CommandText {
    CommandText::new(
        "Redo",
        "Redo the change you just undid (Ctrl+Y or Ctrl+Shift+Z).",
    )
}
