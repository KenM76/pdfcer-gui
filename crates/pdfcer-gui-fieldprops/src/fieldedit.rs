//! # `pdfcer_gui_fieldprops::fieldedit` — a placed form field's properties, and
//! the controls that change them
//!
//! Design and rationale: `docs/modules/pdfcer-gui-fieldprops/fieldedit.md`.

use egui::Ui;
use pdfcer_fonts::vartext::Quadding;
use pdfcer_forms::forms::{Field, FieldFlags, FieldType};
use pdfcer_forms::verbs::field_edit_types::FieldEdit;
use pdfcer_gui_base::entry;

use crate::drafts::FieldDrafts;
use crate::text::panels::formfield as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::fieldaction::FieldAction;

mod textlook;

/// The section's rect, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const REGION: &str = "properties.field_edit";
/// The Required checkbox's own region.
///
/// Published per control rather than leaving a driven check to divide
/// [`REGION`] by eye — `panels::properties::text`'s note on this is the
/// precedent, and the reason is that a check computing a control's position
/// from a section's bounds passes on a build where the controls moved.
// ui-text-exempt: trace region name, never displayed
pub const REQUIRED_REGION: &str = "properties.field_edit.required";
/// The Max length field's own region.
// ui-text-exempt: trace region name, never displayed
pub const MAX_LEN_REGION: &str = "properties.field_edit.max_len";
/// The Default value box's own region, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const DEFAULT_VALUE_REGION: &str = "properties.field_edit.default_value";
/// The Alignment chooser's own region, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const ALIGNMENT_REGION: &str = "properties.field_edit.alignment";
/// The Font chooser's own region, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const TEXT_FONT_REGION: &str = "properties.field_edit.text_font";
/// The text Size spinner's own region, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const TEXT_SIZE_REGION: &str = "properties.field_edit.text_size";
/// The Text colour swatch's own region, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const TEXT_COLOUR_REGION: &str = "properties.field_edit.text_colour";

/// Draw the editable properties of the selected field.
pub fn section(
    ui: &mut Ui,
    field: &Field,
    own_q: bool,
    fqn: &str,
    state: &mut FieldDrafts,
    epoch: u64,
    actions: &mut Vec<Action>,
) -> bool {
    let draft = state.field_props_mut();
    draft.read(field, fqn, epoch);

    ui.label(t::editable_heading());
    ui.add_space(2.0);

    common_flags(ui, field, fqn, actions);

    // -- Text fields --------------------------------------------------------
    //
    // Gated on the field's TYPE, and the gate is not cosmetic: `/Ff` is one
    // shared 32-bit word whose bits mean **different things per type** — bit 26
    // is `RadiosInUnison` on a `/Btn` and `RichText` on a `/Tx` — so a
    // mis-typed edit does not do nothing, it does something else. The engine
    // refuses it by name (`FieldPropertyTypeMismatch`), and a pane that drew
    // the control anyway would be offering a press that always fails.
    if matches!(field.field_type, Some(FieldType::Text)) {
        text_rows(ui, field, own_q, fqn, state, actions);
    }

    // -- Radio buttons ------------------------------------------------------
    if matches!(field.field_type, Some(FieldType::Button)) && field.widgets.len() > 1 {
        no_toggle_off_row(ui, field, fqn, actions);
    }

    // -- Choice fields ------------------------------------------------------
    if matches!(field.field_type, Some(FieldType::Choice)) {
        choice_rows(ui, field, fqn, state, epoch, actions);
    }

    // -- The field's own text ----------------------------------------------
    //
    // `/DA` is variable-text apparatus: a `/Tx` draws its value with it, a `/Ch`
    // draws the chosen option with it, and a `/Btn` draws its caption with it. A
    // `/Sig` has no text of its own, so the rows do not exist for one — R9, an
    // unavailable capability renders nothing.
    if matches!(
        field.field_type,
        Some(FieldType::Text | FieldType::Choice | FieldType::Button)
    ) {
        textlook::text_appearance_rows(ui, field, fqn, state, actions);
    }

    tooltip_row(ui, fqn, state, actions);
    crate::fieldextras::sent_row(ui, field, fqn, actions);
    crate::fieldextras::export_name_row(ui, field, fqn, state, actions);

    // `ui_rect`, not `ui_rect_visible`: a section is taller than its dock slot
    // by construction, so a visibility gate would drop its region whenever it
    // is long. The visible form is for the controls a check clicks.
    crate::diag::ui_rect(REGION, ui.min_rect());
    true
}

/// The flags every field type carries: Required and Read only.
fn common_flags(ui: &mut Ui, field: &Field, fqn: &str, actions: &mut Vec<Action>) {
    flag_row(
        ui,
        t::flag_required(),
        t::flag_required_hover(),
        field.flags.required(),
        REQUIRED_REGION,
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "required",
        FieldEdit::new,
        |edit, on| edit.with_required(on),
        actions,
    );
    flag_row(
        ui,
        t::flag_read_only(),
        t::flag_read_only_hover(),
        field.flags.read_only(),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.read_only",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "read only",
        FieldEdit::new,
        |edit, on| edit.with_read_only(on),
        actions,
    );
}

/// A text field's flags, length, default value and alignment.
fn text_rows(
    ui: &mut Ui,
    field: &Field,
    own_q: bool,
    fqn: &str,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) {
    flag_row(
        ui,
        t::flag_multiline(),
        t::flag_multiline_hover(),
        field.flags.has(FieldFlags::MULTILINE),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.multiline",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "multi-line",
        FieldEdit::new,
        |edit, on| edit.with_multiline(on),
        actions,
    );
    flag_row(
        ui,
        t::flag_password(),
        t::flag_password_hover(),
        field.flags.has(FieldFlags::PASSWORD),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.password",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "hidden as typed",
        FieldEdit::new,
        |edit, on| edit.with_password(on),
        actions,
    );
    max_len_row(ui, field, fqn, state, actions);
    comb_row(ui, field, fqn, state, actions);
    // Text fields only, and the gate is the same one the `/Ff` rows
    // above carry: `/DV` is a **text string** on a `/Tx` and a **name** on
    // a `/Btn` (`/Yes`, `/Off`). `FieldEdit::with_default_value` takes a
    // `String`, so drawing this box for a checkbox would offer the operator
    // a control that writes the wrong PDF type — not nothing, something
    // else, which is the failure mode that gate exists for.
    default_value_row(ui, fqn, state, actions);
    alignment_row(ui, field, own_q, fqn, actions);
    crate::fieldextras::text_flags(ui, field, fqn, actions);
}

/// A radio group's *cannot be turned off* flag.
fn no_toggle_off_row(ui: &mut Ui, field: &Field, fqn: &str, actions: &mut Vec<Action>) {
    flag_row(
        ui,
        t::flag_no_toggle_off(),
        t::flag_no_toggle_off_hover(),
        field.flags.has(FieldFlags::NO_TOGGLE_TO_OFF),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.no_toggle_off",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "cannot be turned off",
        FieldEdit::new,
        |edit, on| edit.with_no_toggle_to_off(on),
        actions,
    );
}

/// A choice field's flags and its option list.
fn choice_rows(
    ui: &mut Ui,
    field: &Field,
    fqn: &str,
    state: &mut FieldDrafts,
    epoch: u64,
    actions: &mut Vec<Action>,
) {
    flag_row(
        ui,
        t::flag_combo(),
        t::flag_combo_hover(),
        field.flags.has(FieldFlags::COMBO),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.combo",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "drop-down",
        FieldEdit::new,
        |edit, on| edit.with_combo(on),
        actions,
    );
    flag_row(
        ui,
        t::flag_multi_select(),
        t::flag_multi_select_hover(),
        field.flags.has(FieldFlags::MULTI_SELECT),
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.multi_select",
        fqn,
        // ui-text-exempt: a control name carried for a refusal message.
        "multi-select",
        FieldEdit::new,
        |edit, on| edit.with_multi_select(on),
        actions,
    );
    // The `/Opt` list, and the three flags that describe it. Its own module
    // under R2, and drawn last in this branch because the two rows above
    // decide which of its controls are live.
    crate::choiceopts::section(ui, field, fqn, state, epoch, actions);
}

/// One boolean property, as a checkbox that commits on click.
#[allow(clippy::too_many_arguments)]
fn flag_row(
    ui: &mut Ui,
    label: &str,
    hover: &str,
    checked: bool,
    region: &str,
    fqn: &str,
    touched: &'static str,
    new: fn() -> FieldEdit,
    set: fn(FieldEdit, bool) -> FieldEdit,
    actions: &mut Vec<Action>,
) {
    let mut on = checked;
    let response = ui.checkbox(&mut on, label);
    crate::diag::ui_rect_visible(region, response.rect, ui.clip_rect());
    if response.on_hover_text(hover).changed() {
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit: set(new(), on),
                touched,
            }
            .into(),
        );
    }
}

/// `/MaxLen` — the outer option is *touched or not*, the inner *present or
/// absent*.
fn max_len_row(
    ui: &mut Ui,
    field: &Field,
    fqn: &str,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) {
    let draft = state.field_props_mut();
    ui.horizontal(|ui| {
        ui.label(t::label_max_len());
        let (widget, refusal) = entry::drag_value(ui, &mut draft.max_len, entry::Kind::Count);
        let response = refusal.show(ui.add(widget.speed(1.0).range(0..=32_767)));
        crate::diag::ui_rect_visible(MAX_LEN_REGION, response.rect, ui.clip_rect());
        let response = response.on_hover_text(t::label_max_len_hover());
        // Committed on release or on losing focus, never on `.changed()`.
        // Each commit is one `edit_field` and one undo entry, so a drag across
        // the spinner would author one edit per pixel — the same rule the text
        // style and markup width rows follow.
        if response.drag_stopped() || response.lost_focus() {
            let want = (draft.max_len > 0).then_some(draft.max_len);
            let have = field.max_len;
            if want != have {
                actions.push(
                    FieldAction::EditProperties {
                        field: fqn.to_owned(),
                        edit: FieldEdit::new().with_max_len(want),
                        // ui-text-exempt: a control name carried for a refusal message.
                        touched: "maximum length",
                    }
                    .into(),
                );
            }
        }
    });
}

/// Comb — the one control whose edit is **two** properties, because the
/// standard makes it indivisible.
fn comb_row(
    ui: &mut Ui,
    field: &Field,
    fqn: &str,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) {
    let held = state.field_props_mut().max_len;
    let mut on = field.flags.has(FieldFlags::COMB);
    let response = ui.checkbox(&mut on, t::flag_comb());
    crate::diag::ui_rect_visible(
        // ui-text-exempt: trace region name, never displayed
        "properties.field_edit.comb",
        response.rect,
        ui.clip_rect(),
    );
    if response.on_hover_text(t::flag_comb_hover()).changed() {
        let mut edit = FieldEdit::new().with_comb(on);
        if on && field.max_len.is_none() {
            // The spinner's value when it has one, and `DEFAULT_COMB_CELLS`
            // when it does not. Never zero: `.with_comb(true)` plus
            // `.with_max_len(None)` is the refusal this branch exists to avoid,
            // and it would be a press that always fails.
            let cells = if held > 0 { held } else { DEFAULT_COMB_CELLS };
            edit = edit.with_max_len(Some(cells));
        }
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit,
                // ui-text-exempt: a control name carried for a refusal message.
                touched: "equal cells",
            }
            .into(),
        );
    }
}

/// The cell count a comb field gets when it is turned on with no `/MaxLen`.
const DEFAULT_COMB_CELLS: i64 = 10;

/// `/TU`, the accessibility name.
fn tooltip_row(ui: &mut Ui, fqn: &str, state: &mut FieldDrafts, actions: &mut Vec<Action>) {
    ui.label(t::label_tooltip());
    let draft = state.field_props_mut();
    let response = ui.add(
        // escape-disposition: commits — committed on `lost_focus`, which Escape
        // triggers. An empty draft commits `Declined` and removes `/TU`.
        egui::TextEdit::singleline(&mut draft.tooltip)
            .desired_width(f32::INFINITY)
            .hint_text(t::label_tooltip_hint()),
    );
    let typed = draft.tooltip.trim().to_owned();
    let stored = draft.tooltip_stored.clone();
    let lost = response.lost_focus();
    if lost && typed != stored {
        let choice = if typed.is_empty() {
            pdfcer_forms::verbs::author_spec::TooltipChoice::Declined
        } else {
            pdfcer_forms::verbs::author_spec::TooltipChoice::Text(typed)
        };
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit: FieldEdit::new().with_tooltip(choice),
                // ui-text-exempt: a control name carried for a refusal message.
                touched: "tooltip",
            }
            .into(),
        );
    }
}

/// `/DV`, the value a Reset button restores.
fn default_value_row(ui: &mut Ui, fqn: &str, state: &mut FieldDrafts, actions: &mut Vec<Action>) {
    ui.label(t::label_default_value());
    let draft = state.field_props_mut();
    let response = ui.add(
        // escape-disposition: commits — `lost_focus` and a changed value, and
        // Escape is one of the ways focus is lost.
        egui::TextEdit::singleline(&mut draft.default_value)
            .desired_width(f32::INFINITY)
            .hint_text(t::label_default_value_hint()),
    );
    //
    // The first version published unconditionally, and a driven run showed
    // exactly the failure the rule prevents: `properties.field_edit.default_value`
    // appeared in the declared list while the pane had not scrolled to it, so a
    // check asserting the box exists would have passed against a build where it
    // was drawn off-screen and unreachable. Its sibling `required` — publishing
    // correctly — was absent from the same list, which is what made the
    // discrepancy visible.
    crate::diag::ui_rect_visible(DEFAULT_VALUE_REGION, response.rect, ui.clip_rect());
    let response = response.on_hover_text(t::label_default_value_hover());

    let typed = draft.default_value.trim().to_owned();
    let stored = draft.default_value_stored.trim().to_owned();
    if response.lost_focus() && typed != stored {
        let edit = if typed.is_empty() {
            FieldEdit::new().clearing_default_value()
        } else {
            FieldEdit::new().with_default_value(typed)
        };
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit,
                // ui-text-exempt: a control name carried for a refusal message.
                touched: "default value",
            }
            .into(),
        );
    }
}

/// `/Q` — which end of the box the field's text sits against. `own_q` is
/// whether the field's dictionary states one: `field.quadding` is resolved up
/// the `/Parent` chain and the `/AcroForm`, so it cannot tell *Left* written
/// here from nothing written anywhere. `None` in the chooser is *Inherited*.
fn alignment_row(ui: &mut Ui, field: &Field, own_q: bool, fqn: &str, actions: &mut Vec<Action>) {
    let resolved = field.quadding;
    let current = own_q.then_some(resolved);
    let mut chosen = current;
    let shown = |q: Option<Quadding>| match q {
        Some(q) => t::quadding_name(q).to_owned(),
        None => t::quadding_inherited(resolved),
    };
    let row = ui.horizontal(|ui| {
        ui.label(t::label_alignment());
        egui::ComboBox::from_id_salt("properties-field-alignment")
            .selected_text(shown(current))
            .show_ui(ui, |ui| {
                let option = ui.selectable_value(&mut chosen, None, shown(None));
                crate::diag::ui_rect(
                    // ui-text-exempt: trace region name, never displayed
                    &format!("{ALIGNMENT_REGION}.option.inherit"),
                    option.rect,
                );
                for q in ALL_QUADDINGS {
                    let option = ui.selectable_value(&mut chosen, Some(q), shown(Some(q)));
                    crate::diag::ui_rect(
                        // ui-text-exempt: trace region name, never displayed
                        &format!("{ALIGNMENT_REGION}.option.{}", q.code()),
                        option.rect,
                    );
                }
            })
            .response
            .rect
    });
    let response = row.response;
    crate::diag::ui_rect_visible(ALIGNMENT_REGION, response.rect, ui.clip_rect());
    crate::diag::ui_rect_visible(
        &format!("{ALIGNMENT_REGION}.combo"), // ui-text-exempt: trace region name, never displayed
        row.inner,
        ui.clip_rect(),
    );
    response.on_hover_text(t::label_alignment_hover());
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "field-alignment-read field={fqn} own={} q={}",
            u8::from(own_q),
            resolved.code()
        )
    });

    if chosen != current {
        let edit = match chosen {
            Some(q) => FieldEdit::new().with_quadding(q.code()),
            None => FieldEdit::new().clearing_quadding(),
        };
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit,
                // ui-text-exempt: a control name carried for a refusal message.
                touched: "alignment",
            }
            .into(),
        );
    }
}

/// Every justification `/Q` can state, in the order the chooser offers them.
///
/// Left first because Table 222 fixes it as `/Q`'s default, so the list reads
/// in the order a document's own values do rather than in an invented one.
const ALL_QUADDINGS: [Quadding; 3] = [Quadding::Left, Quadding::Center, Quadding::Right];

/// What the typed controls hold, and the field they were read for.
#[derive(Default)]
pub struct FieldPropsDraft {
    /// `(fully-qualified name, edit epoch)` the values below were read at.
    stamp: Option<(String, u64)>,
    /// `/MaxLen`, with **0 meaning absent** — see [`max_len_row`].
    max_len: i64,
    /// The tooltip being typed.
    tooltip: String,
    /// The tooltip as the document holds it, so a commit can tell whether the
    /// operator changed anything.
    ///
    /// Its own field rather than a re-read, because the commit happens on
    /// `lost_focus` — a frame in which the draft has already been typed into
    /// and the document has not changed. Comparing the draft against a fresh
    /// read would work; keeping the read is what makes the comparison
    /// obviously against *the value this draft was seeded from*.
    tooltip_stored: String,
    /// `/DV`, the value a Reset button restores, being typed.
    default_value: String,
    /// `/DV` as the document holds it, for the same reason
    /// [`Self::tooltip_stored`] exists: the commit happens on `lost_focus`, a
    /// frame in which the draft has been typed into and the document has not
    /// changed, so the comparison must be against *what this draft was seeded
    /// from*.
    default_value_stored: String,
    /// The `/DA` text size being dragged, with **0.0 meaning auto** —
    /// Table 224's own convention. A draft because the spinner commits on
    /// release rather than on every frame of a drag.
    font_size: f64,
    /// `/TM`, the export name, being typed.
    pub(super) export_name: String,
    /// `/TM` as the document holds it, for the reason
    /// [`Self::tooltip_stored`] gives.
    pub(super) export_name_stored: String,
}

/// What a draft is seeded from: the field as the document holds it.
#[derive(Default)]
struct Stored {
    max_len: Option<i64>,
    tooltip: String,
    default_value: String,
    export_name: String,
    font_size: f64,
}

impl FieldPropsDraft {
    /// Re-read from the document when the stamp has moved.
    fn sync(&mut self, stored: Stored, fqn: &str, epoch: u64) {
        let Stored {
            max_len,
            tooltip,
            default_value,
            export_name,
            font_size,
        } = stored;
        let stamp = (fqn.to_owned(), epoch);
        if self.stamp.as_ref() == Some(&stamp) {
            return;
        }
        self.stamp = Some(stamp);
        self.max_len = max_len.unwrap_or(0);
        self.tooltip_stored = tooltip;
        self.tooltip.clone_from(&self.tooltip_stored);
        self.default_value_stored = default_value;
        self.default_value.clone_from(&self.default_value_stored);
        self.export_name_stored = export_name;
        self.export_name.clone_from(&self.export_name_stored);
        self.font_size = font_size;
    }

    /// Pull the typed values off a real field, and sync.
    fn read(&mut self, field: &Field, fqn: &str, epoch: u64) {
        let text_string = |raw: Option<&[u8]>| {
            raw.map(|raw| pdfcer_core::edit::decode_text_string(raw).text)
                .unwrap_or_default()
        };
        let tooltip = text_string(field.alternate_name.as_deref());
        let export_name = text_string(field.mapping_name.as_deref());
        // `display_text()` rather than a match on `FieldValue`. The enum is
        // `#[non_exhaustive]` and the engine owns the decoding rule (§7.9.2);
        // re-deriving it here would be a second statement of what a field's
        // value READS AS, which is exactly the drift `R221` forbids elsewhere.
        //
        // ⚠ For a text field the answer is a `FieldValue::Text`, which is the
        // only shape [`default_value_row`] offers to edit — see the type gate
        // at its call site.
        let default_value = field.default_value.display_text();
        let size = textlook::current_appearance(field).size;
        self.sync(
            Stored {
                max_len: field.max_len,
                tooltip,
                default_value,
                export_name,
                font_size: size,
            },
            fqn,
            epoch,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every justification the engine has is offered**, and a fourth one
    /// fails to compile here rather than going quietly unoffered.
    #[test]
    fn the_alignment_list_covers_every_variant_the_engine_has() {
        for q in ALL_QUADDINGS {
            match q {
                Quadding::Left | Quadding::Center | Quadding::Right => {}
            }
        }
        for want in [Quadding::Left, Quadding::Center, Quadding::Right] {
            assert!(
                ALL_QUADDINGS.contains(&want),
                "{want:?} is a justification the engine can write and the chooser does not offer, \
                 so a field already using it would be shown a list that cannot restore it"
            );
        }
    }

    /// **The three choices map onto the three `/Q` codes the engine accepts**,
    /// which is what makes `EditError::QuaddingInvalid` unreachable from this
    /// pane rather than merely unhandled.
    #[test]
    fn every_offered_alignment_is_a_code_the_engine_accepts() {
        for q in ALL_QUADDINGS {
            let code = q.code();
            assert!(
                (0..=2).contains(&code),
                "{q:?} maps to /Q {code}, which `with_quadding` refuses — the chooser would be \
                 offering a press that always fails"
            );
        }
        let codes: Vec<i64> = ALL_QUADDINGS.iter().map(|q| q.code()).collect();
        assert_eq!(
            codes,
            vec![0, 1, 2],
            "the three offered choices must be the three distinct codes; a repeat here means two \
             rows of the chooser write the same value"
        );
    }

    /// **A draft seeded from one field does not survive onto another.**
    #[test]
    fn a_draft_is_reseeded_when_the_selection_moves() {
        let mut draft = FieldPropsDraft::default();

        draft.sync(
            Stored {
                max_len: Some(8),
                tooltip: "first".to_owned(),
                default_value: "100".to_owned(),
                export_name: String::new(),
                font_size: 0.0,
            },
            "A",
            0,
        );
        assert_eq!(draft.tooltip, "first");
        assert_eq!(draft.max_len, 8);
        assert_eq!(draft.default_value, "100");

        // The operator types in BOTH boxes without committing…
        draft.tooltip = "half typed".to_owned();
        draft.default_value = "999".to_owned();
        // …and clicks a different field.
        draft.sync(
            Stored {
                max_len: None,
                tooltip: "second".to_owned(),
                default_value: "0".to_owned(),
                export_name: String::new(),
                font_size: 0.0,
            },
            "B",
            0,
        );
        assert_eq!(
            draft.tooltip, "second",
            "the half-typed tooltip must not survive onto another field"
        );
        assert_eq!(draft.max_len, 0, "absent /MaxLen reads as zero");
        // The new box is covered by the same rule, and it is the one where
        // leaking would be worst: a half-typed DEFAULT VALUE carried onto
        // another field and committed writes a `/DV` the operator never typed
        // for a field they were not looking at — and unlike a tooltip, nothing
        // on screen shows a `/DV` until somebody presses Reset.
        assert_eq!(
            draft.default_value, "0",
            "the half-typed default value must not survive onto another field"
        );
        assert_eq!(
            draft.default_value_stored, "0",
            "…and the stored copy must move with it, or the next commit compares against the \
             PREVIOUS field's value and decides nothing changed"
        );
    }

    /// **An edit to the same field re-reads it**, which is the term that
    /// stops the pane showing a stale value for ever.
    #[test]
    fn an_edit_to_the_same_field_reseeds_the_draft() {
        let mut draft = FieldPropsDraft::default();
        draft.sync(
            Stored {
                max_len: Some(8),
                tooltip: String::new(),
                default_value: String::new(),
                export_name: String::new(),
                font_size: 0.0,
            },
            "A",
            0,
        );
        assert_eq!(draft.max_len, 8);

        // Same name, same epoch — the pane has not been told anything changed.
        draft.sync(
            Stored {
                max_len: Some(12),
                tooltip: String::new(),
                default_value: String::new(),
                export_name: String::new(),
                font_size: 0.0,
            },
            "A",
            0,
        );
        assert_eq!(draft.max_len, 8, "no epoch change, no re-read");

        draft.sync(
            Stored {
                max_len: Some(12),
                tooltip: String::new(),
                default_value: String::new(),
                export_name: String::new(),
                font_size: 0.0,
            },
            "A",
            1,
        );
        assert_eq!(
            draft.max_len, 12,
            "the epoch moved, so the value is re-read"
        );
    }
}
