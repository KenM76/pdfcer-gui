//! # `text::formfield` — this crate's `formfield` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/text/formfield.md`.

pub use pdfcer_gui_base::text::formfield::*;

/// The label above the tooltip box.
#[must_use]
pub fn tooltip_label() -> String {
    "Tooltip".to_owned()
}

/// What goes in the tooltip box.
#[must_use]
pub fn tooltip_hint() -> String {
    "What this field is for".to_owned()
}

/// The consequence of leaving the tooltip empty, stated always.
#[must_use]
pub fn tooltip_note() -> String {
    "Shown on hover, and read aloud by a screen reader. Leave it blank if the \
     field needs no explanation."
        .to_owned()
}

/// The label above a text field's starting value.
#[must_use]
pub fn value_label() -> String {
    "Starting value".to_owned()
}

/// What goes in the starting-value box.
#[must_use]
pub fn value_hint() -> String {
    "Usually left blank".to_owned()
}

/// What "hide what is typed" does **not** mean.
#[must_use]
pub fn password_hover() -> String {
    "Shows dots instead of characters on screen. The value is still stored as \
     plain text in the file — this is not encryption."
        .to_owned()
}

/// What comb looks like, for anyone who has not seen one.
#[must_use]
pub fn comb_hover() -> String {
    "Divides the box into one cell per character, the way a form asks for a \
     postcode or a serial number."
        .to_owned()
}

/// The label above a check box's export value.
#[must_use]
pub fn export_label() -> String {
    "Value when ticked".to_owned()
}

/// What the export value is for.
#[must_use]
pub fn export_note() -> String {
    "What the form submits when the box is ticked. \u{201c}Yes\u{201d} is what \
     most software expects."
        .to_owned()
}

/// How a radio group works, said before the operator names one.
#[must_use]
pub fn radio_group_note() -> String {
    "Place each button in the set with the same group name above, and a \
     different value below. Picking one then clears the others."
        .to_owned()
}

/// The label above a radio's export value.
#[must_use]
pub fn radio_export_label() -> String {
    "Value when this one is picked".to_owned()
}

/// The radio's starts-selected control.
#[must_use]
pub fn radio_selected() -> String {
    "Start with this one picked".to_owned()
}

/// The label above a drop-down's options.
#[must_use]
pub fn options_label() -> String {
    "Options".to_owned()
}

/// How to type the options.
#[must_use]
pub fn options_hint() -> String {
    "One per line".to_owned()
}

/// The list-box alternative.
#[must_use]
pub fn list_box() -> String {
    "List".to_owned()
}

/// Who does the sorting, and when.
#[must_use]
pub fn sort_hover() -> String {
    "Asks the viewer to show them in alphabetical order rather than the order \
     typed above."
        .to_owned()
}

/// The label above a push button's caption.
#[must_use]
pub fn caption_label() -> String {
    "Words on the button".to_owned()
}

/// What "required" actually enforces, and where.
#[must_use]
pub fn required_hover() -> String {
    "Marks the field as one the form should not be submitted without. Nothing \
     stops the document being saved with it empty."
        .to_owned()
}

/// What read-only means here.
#[must_use]
pub fn read_only_hover() -> String {
    "The field is shown but cannot be changed — useful for a value filled in \
     from somewhere else."
        .to_owned()
}

/// The label beside the border width.
#[must_use]
pub fn border_label() -> String {
    "Border width".to_owned()
}

/// What zero means.
#[must_use]
pub fn border_hover() -> String {
    "In points. Zero draws no border at all.".to_owned()
}

/// What picking a background will do to a box that does not exist yet.
#[must_use]
pub const fn background_hover() -> &'static str {
    "What will be painted behind this box. A radio button's background is a disc rather than a rectangle, and a push button's is the grey plate it sits on."
}

/// `/MK` `/BC`, named as the properties pane names it — *"Border and mark"*,
/// because `/MK` carries no separate colour for a tick or a dot.
#[must_use]
pub const fn border_colour_label() -> &'static str {
    super::panels::formfield::label_border_colour()
}

/// Says where the thickness comes from, because the Border width control is
/// directly above and an operator who picks a colour against a width of zero
/// would otherwise see no outline and have nothing to blame.
#[must_use]
pub const fn border_colour_hover() -> &'static str {
    "The ink the outline will be drawn in — and the ink a check box's tick or a radio button's dot will be drawn in, because a box carries no separate colour for its mark. How thick the outline is comes from Border width above, not from here."
}

/// **The rotation landed** — the receipt.
#[must_use]
pub fn widget_rotated(now: i64, siblings: usize) -> String {
    if siblings == 0 {
        format!("Turned to {now}\u{00b0} anticlockwise.")
    } else if siblings == 1 {
        format!(
            "Turned to {now}\u{00b0} anticlockwise. This field has one other box and it was left \
             alone."
        )
    } else {
        format!(
            "Turned to {now}\u{00b0} anticlockwise. This field has {siblings} other boxes and they \
             were left alone."
        )
    }
}

/// **The rotation was written and the drawing did not follow.**
#[must_use]
pub fn widget_rotation_stale(why: &str) -> String {
    format!("The box will keep drawing the old way round until its appearance is rebuilt: {why}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The password hover refuses the word "secure" and says "not
    /// encryption".**
    #[test]
    fn the_password_hover_does_not_imply_security() {
        let hover = password_hover();
        assert!(
            hover.contains("not encryption"),
            "the disclaimer must be explicit: {hover}"
        );
        assert!(
            !hover.to_lowercase().contains("secure"),
            "\u{201c}secure\u{201d} is the claim this sentence exists to refuse: {hover}"
        );
    }

    /// **The inert-button note is gone, and this test is its headstone.**
    #[test]
    fn no_string_here_claims_a_button_cannot_be_given_an_action() {
        for s in [
            caption_label(),
            title(pdfcer_gui_prefs::formfieldkind::FormFieldKind::PushButton),
            intro(pdfcer_gui_prefs::formfieldkind::FormFieldKind::PushButton),
        ] {
            let lower = s.to_lowercase();
            assert!(
                !(lower.contains("cannot") || lower.contains("not yet")),
                "a button CAN be given an action since 2026-08-30: {s}"
            );
        }
    }
}
