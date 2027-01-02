//! # `text::panels::formfield` — the form-field section's wording, over the
//! shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-fieldprops/text/panels/formfield.md`.

pub use pdfcer_gui_base::text::panels::formfield::*;

use pdfcer_forms::forms::{Field, FieldType};

/// The section heading.
#[must_use]
pub fn heading() -> String {
    "Form field".to_owned()
}

/// The label for the field's name.
#[must_use]
pub fn label_name() -> String {
    "Name".to_owned()
}

/// The label for the field's type.
#[must_use]
pub fn label_type() -> String {
    "Type".to_owned()
}

/// The label for the page the clicked box is on.
#[must_use]
pub fn label_page() -> String {
    "Page".to_owned()
}

/// The label for the box count.
#[must_use]
pub fn label_boxes() -> String {
    "Boxes".to_owned()
}

/// The label for the field's current value.
#[must_use]
pub fn label_value() -> String {
    "Value".to_owned()
}

/// The label for the set flags.
#[must_use]
pub fn label_flags() -> String {
    "Set".to_owned()
}

/// A 1-based page number.
#[must_use]
pub fn page_number(one_based: usize) -> String {
    format!("{one_based}")
}

/// How many boxes the field is drawn as, and which one was clicked.
#[must_use]
pub fn box_count(total: usize, clicked: usize) -> String {
    format!("{total} — you clicked #{}", clicked.saturating_add(1))
}

/// What kind of control this is, in the operator's vocabulary.
#[must_use]
pub fn field_type(field: &Field) -> String {
    use pdfcer_forms::forms::ButtonKind;
    match field.field_type {
        Some(FieldType::Text) => "Text field".to_owned(),
        Some(FieldType::Button) => match field.button_kind {
            Some(ButtonKind::Check) => "Check box".to_owned(),
            Some(ButtonKind::Radio) => "Radio button".to_owned(),
            Some(ButtonKind::Push) => "Button".to_owned(),
            None => "Button".to_owned(),
        },
        Some(FieldType::Choice) => "Drop-down list".to_owned(),
        Some(FieldType::Signature) => "Signature".to_owned(),
        // Not "unknown" and not blank. A field with no `/FT` is a real and
        // specific defect — no viewer knows how to fill it — and it is exactly
        // the shape `EditSession::adopt_widget` produces from a bare kid that
        // lost its `/Parent`. Saying so here is the same disclosure
        // `text::status::adopted` makes at the moment one is created.
        None => "No type — no viewer knows how to fill it".to_owned(),
    }
}

/// The field's current value, if it has one worth showing.
///
/// `None` for an empty field, which draws no row at all rather than an empty
/// one — R9 applied to a fact instead of to a control.
#[must_use]
pub fn field_value(field: &Field) -> Option<String> {
    use pdfcer_forms::forms::FieldValue;
    if matches!(field.value, FieldValue::Absent) {
        return None;
    }
    // `display_text` and not a decode of our own. A `/V` is raw bytes, and
    // turning them into characters is §7.9.2 / Annex D.3 text-string decoding —
    // PDFDocEncoding or UTF-16BE with a BOM, not UTF-8. `String::from_utf8_lossy`
    // over a UTF-16 value produces interleaved NULs and replacement characters,
    // which is a wrong answer that looks like a corrupt document rather than
    // like a bug in this panel.
    //
    // The engine's own helper is explicit that it is for display and that
    // export uses the raw bytes, which is exactly this use.
    let text = field.value.display_text();
    (!text.trim().is_empty()).then_some(text)
}

/// The flags that are set, named, or `None` when none are.
#[must_use]
pub fn field_flags(field: &Field) -> Option<String> {
    use pdfcer_forms::forms::FieldFlags;
    let f = field.flags;
    let mut set: Vec<&str> = Vec::new();
    if f.read_only() {
        set.push("read-only");
    }
    if f.required() {
        set.push("required");
    }
    if f.no_export() {
        set.push("not exported");
    }
    // The type-specific bits are read only for the type they belong to,
    // because the SAME BIT means different things on different field types —
    // bit 18 is `Edit` on a choice and `DoNotSpellCheck`-adjacent territory
    // elsewhere. Reporting a text flag on a check box would be inventing a
    // property from a bit that is not about it.
    if matches!(field.field_type, Some(FieldType::Text)) {
        if f.has(FieldFlags::MULTILINE) {
            set.push("multi-line");
        }
        if f.has(FieldFlags::PASSWORD) {
            set.push("hidden as typed");
        }
        if f.has(FieldFlags::COMB) {
            set.push("equal cells");
        }
    }
    if matches!(field.field_type, Some(FieldType::Choice)) {
        if f.has(FieldFlags::COMBO) {
            set.push("drop-down");
        }
        if f.has(FieldFlags::EDIT) {
            set.push("free text allowed");
        }
        if f.has(FieldFlags::MULTI_SELECT) {
            set.push("multi-select");
        }
    }
    (!set.is_empty()).then(|| set.join(", "))
}

/// The label above the rename box.
#[must_use]
pub fn rename_label() -> String {
    "Rename — its short name, with no dots".to_owned()
}

/// The rename button.
#[must_use]
pub fn rename_button() -> String {
    "Rename".to_owned()
}

/// **Why there is no rename box at all** — `EditSession::rename_refusal`
/// answered `Some` (R83).
#[must_use]
pub fn rename_refused() -> String {
    "This document does not allow its form fields to be renamed. The values below can still \
     be filled in and changed."
        .to_owned()
}

/// **Why there are no delete buttons** — `EditSession::deletion_refusal`
/// answered `Some` (R83).
#[must_use]
pub fn delete_refused() -> String {
    "This document does not allow form fields to be removed. Its structure is fixed; the \
     values in it can still be filled in and changed."
        .to_owned()
}

/// Why Rename is greyed, in the terms of the rule that actually refused it.
#[must_use]
pub fn rename_disabled(refusal: &pdfcer_forms::forms_author::FormAuthorError) -> String {
    use pdfcer_forms::forms_author::FormAuthorError as F;
    match refusal {
        // The empty box is the state this panel OPENS in, so this is the
        // sentence most often read. It asks for the thing that is missing and
        // says nothing about periods.
        F::EmptyName => "Type the new name for this field. It cannot be left blank.".to_owned(),
        // `Text.2` — a well-formed path supplied where one segment was required.
        // The consequence, not the clause: a name with a dot in it is read as a
        // path to somewhere else, so the field it would author is one nobody can
        // address.
        F::DottedPartialName { .. } => "Type a name with no dots in it. A dot separates a field from its parent, so a name containing one cannot be addressed.".to_owned(),
        // `a..b`, `.x`, `x.` — a period that starts, ends or doubles up. A
        // different rule from the one above with a different remedy, so it gets
        // its own sentence rather than being folded into the dot one.
        //
        F::EmptyNameSegment { .. } => "That name has a dot with nothing beside it. Remove the dot, or put a name on both sides of it.".to_owned(),
        // The catch-all does not guess. Reaching here means the engine refused
        // for a reason this shell has not met, and a wrong reason in a hover is
        // worse than none — it sends the operator to fix something that is not
        // broken.
        _ => "pdfcer cannot use that name. Try a different one.".to_owned(),
    }
}

/// The delete-the-field button.
#[must_use]
pub fn delete_field() -> String {
    "Delete field".to_owned()
}

/// What deleting the field will take with it.
#[must_use]
pub fn delete_field_hover(widgets: usize) -> String {
    if widgets <= 1 {
        "Removes the field from the form and the box from the page.".to_owned()
    } else {
        format!(
            "Removes the field from the form and all {widgets} of its boxes, on \
             every page they are drawn on."
        )
    }
}

/// The delete-this-box button.
#[must_use]
pub fn delete_box() -> String {
    "Delete this box".to_owned()
}

/// What deleting one box does, and the case where it does more.
#[must_use]
pub fn delete_box_hover() -> String {
    "Removes only the box you clicked. The field stays in the form, drawn \
     wherever else it appears."
        .to_owned()
}

/// Which properties stay out of reach. It names no remedy, because deleting
/// the field is the only one.
#[must_use]
pub fn not_editable_note() -> String {
    "A box's size, border and visibility belong to that one placement rather than to the field, \
     and are not editable here yet."
        .to_owned()
}

/// The heading over the editable properties.
#[must_use]
pub const fn editable_heading() -> &'static str {
    "Properties"
}

/// `/Ff` bit 2.
#[must_use]
pub const fn flag_required() -> &'static str {
    "Required"
}

/// It says what happens **at submit**, because that is the only moment the
/// flag does anything. A required field is not enforced while typing and is not
/// enforced on save; a reader checks it when the form is sent.
#[must_use]
pub const fn flag_required_hover() -> &'static str {
    "The form cannot be submitted while this field is empty. It does not stop anyone leaving it \
     empty while filling in the rest."
}

/// `/Ff` bit 1.
#[must_use]
pub const fn flag_read_only() -> &'static str {
    "Read only"
}

/// It names what read-only does **not** do, which is the half that gets
/// people: the value is still there, still exported and still printed. An
/// operator who sets this expecting the field to disappear has misread it.
#[must_use]
pub const fn flag_read_only_hover() -> &'static str {
    "Nobody filling in the form can change this field. Its value is still stored, still exported \
     and still printed."
}

/// `/Ff` bit 13, text fields only.
#[must_use]
pub const fn flag_multiline() -> &'static str {
    "Multiple lines"
}

/// See [`flag_multiline`].
#[must_use]
pub const fn flag_multiline_hover() -> &'static str {
    "Text wraps and Enter starts a new line. A single-line field ignores Enter and scrolls \
     sideways instead."
}

/// `/Ff` bit 14, text fields only.
#[must_use]
pub const fn flag_password() -> &'static str {
    "Hide as typed"
}

/// It states the security fact, because the control's name invites exactly
/// the wrong conclusion. `/Ff` bit 14 changes how a *reader draws* the value;
/// the characters are stored in the file in plain text and anyone with the file
/// can read them. An operator who used this for a password because it is called
/// one has been misled by the standard's own name for it, and this program is
/// not going to repeat the mistake silently.
#[must_use]
pub const fn flag_password_hover() -> &'static str {
    "Shows bullets instead of the characters while someone types. It does NOT protect anything \
     — the text is stored in the file in the clear and can be read out of it."
}

/// `/Ff` bit 25, text fields only.
#[must_use]
pub const fn flag_comb() -> &'static str {
    "Equal cells"
}

/// It names the maximum-length requirement, because the standard makes them
/// inseparable (Table 228) and the pane sends both — so an operator who ticks
/// this on a field with no limit will see a number appear above and should know
/// why rather than think the program changed something they did not ask for.
#[must_use]
pub const fn flag_comb_hover() -> &'static str {
    "Spreads the characters into equally-spaced boxes, the way a form asks for a postcode one \
     letter per square. It needs a maximum length, so turning it on sets one if there is none."
}

/// `/Ff` bit 15, radio groups only.
#[must_use]
pub const fn flag_no_toggle_off() -> &'static str {
    "Cannot be cleared"
}

/// See [`flag_no_toggle_off`].
#[must_use]
pub const fn flag_no_toggle_off_hover() -> &'static str {
    "Once one of these buttons is chosen, clicking it again does not clear it — the only way \
     to change the answer is to choose a different button."
}

/// `/Ff` bit 18, choice fields only.
#[must_use]
pub const fn flag_combo() -> &'static str {
    "Drop-down"
}

/// See [`flag_combo`].
#[must_use]
pub const fn flag_combo_hover() -> &'static str {
    "One line that opens a list when clicked. Turn it off for a box that shows several options \
     at once."
}

/// `/Ff` bit 22, choice fields only.
#[must_use]
pub const fn flag_multi_select() -> &'static str {
    "Allow several"
}

/// See [`flag_multi_select`].
#[must_use]
pub const fn flag_multi_select_hover() -> &'static str {
    "More than one option in the list can be chosen at the same time."
}

/// `/MaxLen`.
#[must_use]
pub const fn label_max_len() -> &'static str {
    "Maximum length"
}

/// It says what **zero** means, because that is the one thing the control's
/// appearance cannot say. A spinner reading 0 looks like a limit of nothing;
/// the pane spells zero as *no limit* because `/MaxLen` of zero is not
/// meaningful in a file and the value is free to carry the absence.
#[must_use]
pub const fn label_max_len_hover() -> &'static str {
    "How many characters this field accepts. Zero means no limit."
}

/// `/TU`.
#[must_use]
pub const fn label_tooltip() -> &'static str {
    "Tooltip"
}

/// See [`label_tooltip`].
#[must_use]
pub const fn label_tooltip_hint() -> &'static str {
    "What this field is for"
}

/// `/DV` — the value a Reset button puts back.
#[must_use]
pub const fn label_default_value() -> &'static str {
    "Default value"
}

/// See [`label_default_value`].
///
/// It says **empty** rather than *blank* or *none*, because the box being
/// empty is exactly the state it describes and the operator is looking at it.
#[must_use]
pub const fn label_default_value_hint() -> &'static str {
    "Empty — Reset will clear this field"
}

/// See [`label_default_value`].
#[must_use]
pub const fn label_default_value_hover() -> &'static str {
    "What a Reset button puts back in this field. Leave it empty and Reset clears the field \
     instead. This is separate from what the field says now."
}

/// `/Q` — which end of the box the field's text sits against.
#[must_use]
pub const fn label_alignment() -> &'static str {
    "Alignment"
}

/// The three justifications, named for the operator.
#[must_use]
pub const fn quadding_name(q: pdfcer_fonts::vartext::Quadding) -> &'static str {
    use pdfcer_fonts::vartext::Quadding as Q;
    match q {
        Q::Left => "Left",
        Q::Center => "Centred",
        Q::Right => "Right",
    }
}

/// The Alignment choice that writes no `/Q` on the field, naming the
/// justification it then takes from above.
#[must_use]
pub fn quadding_inherited(resolved: pdfcer_fonts::vartext::Quadding) -> String {
    format!("Inherited ({})", quadding_name(resolved).to_lowercase())
}

/// See [`label_alignment`].
#[must_use]
pub const fn label_alignment_hover() -> &'static str {
    "Which end of the box the text sits against. Inherited means this field states none and \
     takes its parent field's, else the form's; Left, Centred and Right state one on this field \
     that a change above it no longer reaches."
}

/// The heading over the `/DA` rows.
#[must_use]
pub const fn text_heading() -> &'static str {
    "Text"
}

/// Says the list is the fourteen faces every reader has built in, because an
/// operator who has just come from their word processor's font menu would
/// otherwise read a fourteen-entry list as pdfcer failing to find the rest.
#[must_use]
pub const fn label_text_font_hover() -> &'static str {
    "The face this field's own text is drawn in. These fourteen are built into every PDF reader, \
     so a form using them looks the same everywhere and carries no embedded font."
}

/// The size spinner's label.
#[must_use]
pub const fn label_text_size() -> &'static str {
    "Size"
}

/// Names what zero means, which is the one thing about this control that is
/// not guessable from looking at it.
#[must_use]
pub const fn label_text_size_hover() -> &'static str {
    "Points. Zero means the reader picks a size that fits the box, and re-picks it as the value \
     changes — which is what a new field normally wants."
}

/// The text-colour swatch's label.
#[must_use]
pub const fn label_text_colour() -> &'static str {
    "Text colour"
}

/// Says it is the value and not the box, for the reason the label above gives.
#[must_use]
pub const fn label_text_colour_hover() -> &'static str {
    "The ink the field's own value is drawn in — not the box behind it, which is Background."
}

/// A face the document embedded, named by the key its own `/DA` uses.
#[must_use]
pub fn text_font_embedded(key: &str) -> String {
    format!("{key} (this document's own)")
}

/// Stands in for the swatch when the file states an ink no swatch can draw.
#[must_use]
pub const fn text_colour_unshowable() -> &'static str {
    "This field's text is set in a colour space pdfcer keeps exactly as the file states it. It is \
     left as it is."
}

/// What the operator touched, for a refusal and for the receipt. Reads as a
/// sentence fragment because it is one: *"Changed the text colour."*
#[must_use]
pub const fn touched_text_colour() -> &'static str {
    "text colour"
}

/// What the operator touched, for a refusal and for the receipt.
#[must_use]
pub const fn touched_text_font() -> &'static str {
    "font"
}

/// What the operator touched, for a refusal and for the receipt.
#[must_use]
pub const fn touched_text_size() -> &'static str {
    "text size"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limitation note does not tell the operator to delete their field.
    #[test]
    fn the_limitation_note_never_advises_deleting_the_field() {
        let note = not_editable_note();
        assert!(
            !note.contains("delete this field"),
            "the note recommends a destructive workaround: {note}"
        );
        assert!(
            !note.contains("place a new one"),
            "the note recommends a destructive workaround: {note}"
        );
        assert!(
            note.contains("placement"),
            "it still says what IS out of reach: {note}"
        );
    }

    /// **A field with no type is described as a defect, not as "unknown".**
    #[test]
    fn a_typeless_field_is_described_as_unfillable() {
        let mut field = sample();
        field.field_type = None;
        let described = field_type(&field);
        assert!(
            described.contains("No type"),
            "must name the defect: {described}"
        );
        assert!(
            !described.to_lowercase().contains("unknown"),
            "\u{201c}unknown\u{201d} blames pdfcer for a property of the file: {described}"
        );
    }

    /// **A `/Btn` is told apart into its three real controls**, because the
    /// spec's one type is three different things to a person.
    #[test]
    fn the_three_button_kinds_are_named_separately() {
        use pdfcer_forms::forms::ButtonKind;
        let mut described = Vec::new();
        for kind in [ButtonKind::Check, ButtonKind::Radio, ButtonKind::Push] {
            let mut field = sample();
            field.field_type = Some(FieldType::Button);
            field.button_kind = Some(kind);
            described.push(field_type(&field));
        }
        let before = described.len();
        described.sort();
        described.dedup();
        assert_eq!(before, described.len(), "two button kinds share a name");
    }

    /// **A field with nothing set shows no flags line at all** — R9 applied to
    /// a fact: an empty row is worse than no row.
    #[test]
    fn no_flags_means_no_line() {
        assert_eq!(field_flags(&sample()), None);
    }

    /// **The box count discloses the click as well as the total**, because a
    /// field drawn three times can be changed from any of them.
    #[test]
    fn the_box_count_says_which_one_was_clicked() {
        let line = box_count(3, 1);
        assert!(line.contains('3'), "the total: {line}");
        assert!(
            line.contains("#2"),
            "1-based, as the operator counts: {line}"
        );
    }

    /// A plain text field with nothing set.
    fn sample() -> Field {
        use pdfcer_fonts::vartext::Quadding;
        use pdfcer_forms::forms::{FieldFlags, FieldValue};
        use pdfcer_model::object::ObjId;
        Field {
            id: ObjId::new(1, 0),
            fully_qualified_name: "Name".to_owned(),
            partial_name: None,
            alternate_name: None,
            mapping_name: None,
            rich_value: None,
            default_style: None,
            field_type: Some(FieldType::Text),
            button_kind: None,
            flags: FieldFlags(0),
            value: FieldValue::Absent,
            default_value: FieldValue::Absent,
            raw_value: None,
            default_appearance: None,
            quadding: Quadding::Left,
            own_quadding: None,
            max_len: None,
            options: Vec::new(),
            top_index: 0,
            selected_indices: Vec::new(),
            widgets: Vec::new(),
            merged: false,
            has_additional_actions: false,
            shares_parent_name: false,
            parent: None,
        }
    }
}
