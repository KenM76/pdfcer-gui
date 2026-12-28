//! # `text::forms` — every string the Forms panel shows
//!
//! One area of the catalog described in [`crate::text`]'s header, covering
//! `pdfcer_gui::panels::forms` — the panel that lists an `/AcroForm`'s fields
//! and lets an operator **fill** them.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/forms/mod.md`.

/// Every word the Tab-order section shows.
mod authoring;
/// Every word the Field-groups section shows.
pub mod groups;

pub use authoring::{
    field_widget_property_changed, form_field_actions_orphaned, form_field_actions_retargeted,
    form_noun, form_noun_check_box, form_noun_choice, form_noun_push_button, form_noun_radio,
    form_noun_text,
};

pub use groups::*;

// ---------------------------------------------------------------------------
// The panel's three empty states
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Document-wide disclosures — stated once, above every control
// ---------------------------------------------------------------------------

/// The `/NeedAppearances` disclosure.
#[must_use]
pub fn forms_need_appearances_note() -> &'static str {
    "⚠ This form asks viewers to draw field values themselves. Some viewers do and some don't, \
     so a filled value may look different — or not appear — depending on what opens the file."
}

/// Disclosure: a fill on a static-XFA hybrid wrote the value most viewers read
/// but not the XFA copy, for `reason`.
#[must_use]
pub fn forms_fill_xfa_not_written_note(field: &str, reason: &str) -> String {
    format!(
        "⚠ “{field}” was filled, but its XFA copy was not: {reason}. An XFA-aware viewer \
         such as Acrobat may still show the old value."
    )
}

// ---------------------------------------------------------------------------
// One field row
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Check boxes and radio groups
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Choice fields
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Rich text (`/RV`) — the disclosed downgrade
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Calculated fields — decision 009 posture B
// ---------------------------------------------------------------------------

/// Tooltip for that button.
#[must_use]
pub const fn recompute_apply_tooltip() -> &'static str {
    "Writes the values listed above — one undo step per field, because pdfcer writes them one \
     at a time. The source scripts are left in place, so a JavaScript-running reader \
     recomputes independently."
}

// ---------------------------------------------------------------------------
// Reset to defaults (§12.7.5.3)
// ---------------------------------------------------------------------------

/// The button that performs the reset.
#[must_use]
pub const fn reset_button() -> &'static str {
    "Reset these fields"
}

/// Tooltip for that button.
#[must_use]
pub const fn reset_tooltip() -> &'static str {
    "Clears the values listed above. One undo step."
}

// ---------------------------------------------------------------------------
// Form-wide operations
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// What the page can and cannot be filled from — see `pdfcer_gui::canvas::forms`
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// What the last fill decided on the operator's behalf
// ---------------------------------------------------------------------------

/// Rule-4 disclosure: **pdfcer chose the point size**, because the field asked
/// it to.
#[must_use]
pub fn forms_fill_autosize_note(field: &str, size: f64) -> String {
    format!(
        "⚠ “{field}” asks for an automatic text size and pdfcer chose {size:.1} pt. Another \
         program filling this field may choose differently."
    )
}

/// Rule-4 disclosure: **the chosen size does not fit, and the text will spill
/// out of the box.**
#[must_use]
pub fn forms_fill_autosize_overflow_note(field: &str, size: f64) -> String {
    format!(
        "⚠ “{field}” is too small for this text. pdfcer held the size at {size:.1} pt so it stays \
         readable, which means the text will overflow the box — make the field taller, or shorten \
         what is in it."
    )
}

/// Rule-4 disclosure: pdfcer chose the size, and **the field's width is what
/// decided it** rather than its height.
#[must_use]
pub fn forms_fill_autosize_width_note(field: &str, size: f64) -> String {
    format!(
        "⚠ “{field}” asks for an automatic text size. pdfcer chose {size:.1} pt to fit the \
         field's WIDTH — making the field taller will not change it. Another program filling \
         this field may choose differently."
    )
}

/// Rule-4 disclosure: **characters were replaced**, and the operator's own
/// text is not what the page now says.
#[must_use]
pub fn forms_fill_unencodable_note(field: &str, count: usize) -> String {
    format!(
        "⚠ {count} character(s) of “{field}” could not be written in this field's font and were \
         stored as “?”. The page now shows those question marks."
    )
}

/// Rule-4 disclosure: the value is longer than the field's character limit.
/// pdfcer kept all of it; a reader enforcing the limit, or a comb field's
/// boxes, shows only the first `limit` characters.
#[must_use]
pub fn forms_fill_over_max_len_note(field: &str, limit: i64) -> String {
    format!(
        "“{field}” allows {limit} character(s) and this value is longer. All of it was saved, but other programs, and a field drawn as boxes, show only the first {limit}."
    )
}

/// Rule-4 disclosure: a password field was filled and **nothing was stored**.
#[must_use]
pub fn forms_fill_password_withheld_note(field: &str) -> String {
    format!(
        "“{field}” is a password field, so what you typed was not saved in the file. The page \
         shows one * per character, and the box here reads empty."
    )
}

/// Disclosure: the field's other boxes stayed where they were.
#[must_use]
pub fn widget_siblings_unmoved(count: usize) -> String {
    format!(
        "This field is drawn in {} other place(s) as well, and those boxes have not moved. That \
         is deliberate — they are separate positions for the same value.",
        count
    )
}

#[cfg(test)]
mod tests {}
