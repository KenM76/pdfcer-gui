//! # `text::formfield` — every string the form-field placement dialog shows
//!
//! One area of the catalog described in [`crate::text`]'s header, covering
//! `pdfcer-gui`'s `dialogs::formfield` — the pop-up that collects a control's details
//! after it has been placed on the page.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/formfield.md`.

use pdfcer_forms::annot_author::CheckStyle;
use pdfcer_gui_prefs::formfieldkind::FormFieldKind;

/// The window title, which names the kind being placed.
#[must_use]
pub fn title(kind: FormFieldKind) -> String {
    match kind {
        FormFieldKind::Text => "New text field".to_owned(),
        FormFieldKind::CheckBox => "New check box".to_owned(),
        FormFieldKind::Radio => "New radio button".to_owned(),
        FormFieldKind::Choice => "New drop-down list".to_owned(),
        FormFieldKind::PushButton => "New button".to_owned(),
    }
}

/// One line above the fields, saying what the operator is about to make.
#[must_use]
pub fn intro(kind: FormFieldKind) -> String {
    match kind {
        FormFieldKind::Text => "A box people can type into.".to_owned(),
        FormFieldKind::CheckBox => "A box people can tick.".to_owned(),
        FormFieldKind::Radio => {
            "One of a set of alternatives — picking one clears the others.".to_owned()
        }
        FormFieldKind::Choice => "A list people can pick from.".to_owned(),
        FormFieldKind::PushButton => "A button on the page.".to_owned(),
    }
}

/// The label above the name box.
#[must_use]
pub fn name_label(kind: FormFieldKind) -> String {
    match kind {
        FormFieldKind::Radio => "Group name — all the buttons in one set share this".to_owned(),
        _ => "Name".to_owned(),
    }
}

/// Why Accept is greyed.
#[must_use]
pub fn accept_disabled() -> String {
    "Give the field a name first — it is how the form refers to it.".to_owned()
}

/// The Accept control.
#[must_use]
pub fn accept() -> String {
    "Add".to_owned()
}

/// The Cancel control.
#[must_use]
pub fn cancel() -> String {
    "Cancel".to_owned()
}

/// The multi-line checkbox.
#[must_use]
pub fn multiline() -> String {
    "Allow more than one line".to_owned()
}

/// The password checkbox.
#[must_use]
pub fn password() -> String {
    "Hide what is typed".to_owned()
}

/// The maximum-length checkbox.
#[must_use]
pub fn max_len() -> String {
    "Limit to".to_owned()
}

/// The comb checkbox.
#[must_use]
pub fn comb() -> String {
    "Space characters into equal cells".to_owned()
}

/// The check box's starts-ticked control.
#[must_use]
pub fn checked() -> String {
    "Starts ticked".to_owned()
}

/// What the mark picker changes.
#[must_use]
pub fn mark_hover() -> String {
    "The symbol drawn in the box when it is on. Other programs draw the same symbol.".to_owned()
}

/// Every check-box and radio-button mark, in the order the picker lists them.
pub const CHECK_STYLES: [CheckStyle; 6] = [
    CheckStyle::Check,
    CheckStyle::Cross,
    CheckStyle::Star,
    CheckStyle::Circle,
    CheckStyle::Square,
    CheckStyle::Diamond,
];

/// The drop-down alternative.
#[must_use]
pub fn combo() -> String {
    "Drop-down".to_owned()
}

/// The editable-combo control.
#[must_use]
pub fn editable() -> String {
    "Allow typing an answer that is not listed".to_owned()
}

/// The multi-select control, offered for a list only.
#[must_use]
pub fn multi_select() -> String {
    "Allow picking more than one".to_owned()
}

/// The sort control.
#[must_use]
pub fn sort() -> String {
    "Sort the options".to_owned()
}

/// The required control.
#[must_use]
pub fn required() -> String {
    "Required".to_owned()
}

/// The read-only control.
#[must_use]
pub fn read_only() -> String {
    "Read-only".to_owned()
}

// ===========================================================================
// THE TWO `/MK` COLOURS, ASKED BEFORE THERE IS ANYTHING TO ASK ABOUT
// ===========================================================================
//
// `OPERATOR_REQUESTS.md` **O202**: *"the forms objects have no way to edit
// their colour before or after placement."* The after-placement half is
// `text::panels::formfield`, and the two labels below DELEGATE to it, because
// one control named two things is the drift this delegation exists to stop.
//
// The NOTES do not delegate, and that is the whole reason this block exists.
// The properties pane speaks about a widget that is in the file — *"this file
// says nothing about a background colour"* — and there is no file here yet.
// Every sentence below is in the future tense because the box does not exist
// until the operator presses Place.

/// `/MK` `/BG`, named as the properties pane names it.
#[must_use]
pub const fn background_label() -> &'static str {
    super::panels::formfield::label_background()
}

/// The popup entry that places the box with Table 189's empty array in `/BG`.
#[must_use]
pub const fn background_no_colour_entry() -> &'static str {
    super::panels::formfield::background_no_colour_entry()
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn background_no_colour_unavailable() -> &'static str {
    "This box is already set to be placed with no background."
}

/// The popup entry that puts the background back to unchosen.
#[must_use]
pub const fn background_remove_entry() -> &'static str {
    "Place it the usual way"
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn background_remove_unavailable() -> &'static str {
    "No background has been chosen, so the box will already be placed the usual way."
}

/// The popup entry that puts the outline colour back to unchosen.
#[must_use]
pub const fn border_colour_remove_entry() -> &'static str {
    "Leave the outline black"
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn border_colour_remove_unavailable() -> &'static str {
    "No outline colour has been chosen, so the outline will already be drawn black."
}

/// The popup note when no background has been chosen.
#[must_use]
pub const fn background_unstated_note() -> &'static str {
    "No background colour has been chosen, so the box will be painted the way its kind is normally painted — nothing behind a text field, the grey plate on a push button."
}

/// The popup note when *No background* has been chosen.
#[must_use]
pub const fn background_no_colour_note() -> &'static str {
    "The box will be placed with no background, so nothing is painted behind it — not even a push button's plate. Picking a colour below replaces that."
}

/// The popup note over `/BC` — the same sentence in both of its unset states.
#[must_use]
pub const fn border_colour_note() -> &'static str {
    "The outline and any mark will be drawn in black unless a colour is chosen here. A box with no border at all is one with a border width of 0."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every kind gets its own title and its own opening line**, because the
    /// window is the only confirmation the operator gets that the button they
    /// pressed was the one they meant.
    #[test]
    fn every_kind_is_named_distinctly() {
        let mut titles: Vec<String> = FormFieldKind::ALL.into_iter().map(title).collect();
        let before = titles.len();
        titles.sort();
        titles.dedup();
        assert_eq!(titles.len(), before, "two kinds share a title");

        let mut intros: Vec<String> = FormFieldKind::ALL.into_iter().map(intro).collect();
        let before = intros.len();
        intros.sort();
        intros.dedup();
        assert_eq!(intros.len(), before, "two kinds share an opening line");
    }

    /// **The radio button's name label says "group", and no other does.**
    #[test]
    fn only_the_radio_asks_for_a_group_name() {
        for kind in FormFieldKind::ALL {
            let label = name_label(kind);
            let mentions_group = label.to_lowercase().contains("group");
            assert_eq!(
                mentions_group,
                matches!(kind, FormFieldKind::Radio),
                "{kind:?} label: {label}"
            );
        }
    }
}
