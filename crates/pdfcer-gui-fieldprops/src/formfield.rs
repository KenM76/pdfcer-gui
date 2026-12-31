//! # `formfield` — the properties of a form field clicked
//! on the page
//!
//! Design and rationale: `docs/modules/pdfcer-gui-fieldprops/formfield.md`.

use egui::Ui;
use pdfcer_gui_base::fieldaction::FieldAction;

use crate::drafts::FieldDrafts;
use crate::text::panels::formfield as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// The section's rect, for `ui-verify`.
const REGION: &str = "properties.form_field";
/// The **Rename** control's rect, published only when the control is drawn.
const REGION_RENAME: &str = "properties.form_field.rename";
/// The rename box's rect, published with [`REGION_RENAME`].
const REGION_RENAME_NAME: &str = "properties.form_field.rename_name";
/// The **Delete field** control's rect, published only when the control is
/// drawn. See [`REGION_RENAME`].
const REGION_DELETE: &str = "properties.form_field.delete";
/// The per-frame census of what the two structural gates answered.
///
/// Written whether or not either control is drawn, which is what makes the
/// regions above readable as evidence rather than as noise.
const TRACE_GATES: &str = "form-field-gates";
/// The region the refusal sentence publishes, and **only** when it is drawn.
const REGION_DELETE_REFUSED: &str = "properties.form_field.delete_refused";

/// **Would deleting the selected form field be refused right now?**
#[must_use]
pub fn refuses_delete(doc: &OpenDoc) -> bool {
    doc.selected_field.is_some() && document_refuses_delete(doc)
}

/// **Would deleting ANY form field of this document be refused?** —
/// [`refuses_delete`] with the selection question taken out of it.
#[must_use]
pub fn document_refuses_delete(doc: &OpenDoc) -> bool {
    doc.session.forms().deletion_refusal().is_some()
}

/// Whether renaming and whether deleting is refused, as `(rename, delete)`,
/// written to the trace every frame.
///
/// Each control asks its own query, although the two answers agree today: a
/// Rename button gated on the deletion query would go wrong silently the day
/// they part. The delete half goes through [`refuses_delete`], which every
/// other door to the verb also asks.
fn gates(doc: &OpenDoc) -> (bool, bool) {
    let rename_refused = doc.session.forms().rename_refusal().is_some();
    let delete_refused = refuses_delete(doc);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI.
        format!(
            "{TRACE_GATES} rename_refused={} delete_refused={}",
            u8::from(rename_refused),
            u8::from(delete_refused),
        )
    });
    (rename_refused, delete_refused)
}

/// Draw the selected form field's properties, if one is selected.
pub fn section(
    ui: &mut Ui,
    doc: &OpenDoc,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) -> bool {
    let Some(selected) = doc.selected_field.clone() else {
        return false;
    };
    let view = doc.session.view();
    let Some(form) = pdfcer_forms::forms::parse_acroform(&view) else {
        return false;
    };
    let Some(field) = form
        .fields
        .iter()
        .find(|f| f.fully_qualified_name == selected.field)
    else {
        return false;
    };

    let epoch = doc.edit_epoch;

    let (rename_refused, delete_refused) = gates(doc);

    // No `.strong()` — R84 / DEFECTS.md D11: no theme this project ships
    // renders it legibly on a panel.
    ui.label(t::heading());
    ui.add_space(4.0);

    facts(ui, field, &selected);
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    rename_row(ui, &form, state, &selected, rename_refused, actions);
    crate::radiogroup::row(ui, &form, field, &selected, state, actions);
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    crate::fieldedit::section(
        ui,
        field,
        field.own_quadding.is_some(),
        &selected.field,
        state,
        epoch,
        actions,
    );
    ui.add_space(6.0);
    box_section(ui, field, &selected, state, epoch, actions);
    ui.add_space(6.0);
    crate::fieldscripts::section(ui, doc, &form, field, actions);
    ui.add_space(6.0);
    if delete_refused
        || !crate::fielddelete::row(ui, &form, &doc.field_set.all(Some(&selected)), actions)
    {
        delete_row(ui, field, &selected, delete_refused, actions);
    }
    ui.add_space(6.0);
    // What is left out of reach, and it is now the WIDGET half rather than
    // the field half. See `text::panels::formfield::not_editable_note` for the
    // sentence this replaced and why it was worse than a gap.
    ui.small(t::not_editable_note());
    ui.add_space(6.0);
    ui.separator();
    // `min_rect` after drawing, never `max_rect`: a region names where the
    // section is, not where it could have been.
    crate::diag::ui_rect(REGION, ui.min_rect());
    true
}

/// The selected widget's border dash, from the engine's `Widget::border_dash`.
fn widget_dash(
    field: &pdfcer_forms::forms::Field,
    widget: usize,
) -> pdfcer_gui_base::linestyle::DashReading {
    use pdfcer_gui_base::linestyle::{DashReading, of_widget_dash};
    let Some(w) = field.widgets.get(widget) else {
        return DashReading::Solid;
    };
    let dashed = w
        .border
        .as_ref()
        .is_some_and(|b| b.style == pdfcer_annot::style::BorderStyle::Dashed);
    of_widget_dash(w.border_dash.as_ref(), dashed)
}

/// The read-only facts: what this field is, where it is, and what it holds.
fn facts(
    ui: &mut Ui,
    field: &pdfcer_forms::forms::Field,
    selected: &pdfcer_gui_base::opendoc::SelectedField,
) {
    row(ui, &t::label_name(), &field.fully_qualified_name);
    row(ui, &t::label_type(), &t::field_type(field));
    // 1-based, because a page number in a UI is what the operator reads off the
    // page strip and every other surface in this shell states it that way.
    row(
        ui,
        &t::label_page(),
        &t::page_number(selected.page.saturating_add(1)),
    );
    // Only when there is more than one, because "1 box" is noise on the
    // overwhelming majority of fields and the number is only interesting as a
    // warning: a field drawn in three places is one an operator can change from
    // three pages without realising.
    let widgets = field.widgets.len();
    if widgets > 1 {
        row(
            ui,
            &t::label_boxes(),
            &t::box_count(widgets, selected.widget),
        );
    }
    if let Some(value) = t::field_value(field) {
        row(ui, &t::label_value(), &value);
    }
    // The flags, as a single line naming only the ones that are set. A grid of
    // greyed checkboxes would look editable and is not, which is the one
    // reading this panel must not invite.
    if let Some(flags) = t::field_flags(field) {
        row(ui, &t::label_flags(), &flags);
    }
}

/// One label-and-value line.
fn row(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::Label::new(value).truncate())
            .on_hover_text(value);
    });
}

/// The box half, drawn directly under the field half, in the engine's own
/// scope order: what belongs to the field, then what belongs to this one box.
fn box_section(
    ui: &mut Ui,
    field: &pdfcer_forms::forms::Field,
    selected: &pdfcer_gui_base::opendoc::SelectedField,
    state: &mut FieldDrafts,
    epoch: u64,
    actions: &mut Vec<Action>,
) {
    crate::widgetedit::section(
        ui,
        field,
        selected,
        crate::widgetturn::WidgetFacts::read(
            field,
            selected.widget,
            widget_dash(field, selected.widget),
        ),
        state,
        epoch,
        actions,
    );
}

/// The rename draft and its button.
fn rename_row(
    ui: &mut Ui,
    form: &pdfcer_forms::forms::AcroForm,
    state: &mut FieldDrafts,
    selected: &pdfcer_gui_base::opendoc::SelectedField,
    refused: bool,
    actions: &mut Vec<Action>,
) {
    if refused {
        ui.label(t::rename_refused());
        return;
    }
    ui.label(t::rename_label());
    // The draft is seeded from the selection and re-seeded when the selection
    // changes, so clicking a second field does not leave the first field's name
    // sitting in the box waiting to be applied to the wrong one. That is the
    // failure this two-field state exists to prevent, and it is why the key is
    // stored beside the draft rather than inferred.
    let draft = state.field_rename_mut(&selected.field);
    let response = ui.add(
        // escape-disposition: keeps-draft — typed straight into the panel's own
        // rename draft, which is re-seeded only when the selection changes.
        egui::TextEdit::singleline(draft)
            .desired_width(f32::INFINITY)
            .char_limit(pdfcer_gui_base::formdraft::NAME_MAX),
    );
    // The partial name, NOT the qualified one. `rename_field` takes a
    // partial name and rebuilds the qualified one from the parent chain, so a
    // dotted string typed here would author a `/T` containing a dot — a field
    // no reader, including pdfcer, can address again.
    let typed = draft.trim().to_owned();
    // The engine's own rule, asked rather than enforced, so the hover can name
    // the case that applies. The verb's refusal is still handled behind this
    // gate (`Declined::DottedPartialName`).
    //
    // Greying is R9-legal: *you have not typed a usable name yet* is temporary
    // and operator-fixable, and it is explained on hover a few lines down.
    let refusal = pdfcer_forms::forms_author::validate_partial_name(&typed).err();
    let ready = refusal.is_none();
    let commit = ui.add_enabled(ready, egui::Button::new(t::rename_button()));
    // Published only on the path where the control exists.
    crate::diag::ui_rect(REGION_RENAME, commit.rect);
    crate::diag::ui_rect(REGION_RENAME_NAME, response.rect);
    let pressed = commit.clicked();
    // `if let` rather than `if !ready`: the two are the same condition, and
    // binding the refusal is what makes it impossible to word a hover for a
    // state the engine did not report.
    if let Some(refusal) = &refusal {
        commit.on_disabled_hover_text(t::rename_disabled(refusal));
    }
    // Enter in the box commits, because a single-field form with a button
    // beside it is the one place an operator always tries Enter first.
    let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if ready && (pressed || entered) {
        // A radio renamed to another radio group's name joins that group,
        // as in Acrobat; `rename_field` would refuse the name as taken.
        let action = crate::radiogroup::rename_joins(form, selected, &typed).unwrap_or(
            FieldAction::Rename {
                from: selected.field.clone(),
                to: typed,
            },
        );
        actions.push(action.into());
    }
}

/// The two delete controls.
fn delete_row(
    ui: &mut Ui,
    field: &pdfcer_forms::forms::Field,
    selected: &pdfcer_gui_base::opendoc::SelectedField,
    refused: bool,
    actions: &mut Vec<Action>,
) {
    if refused {
        // A SENTENCE, never a silence — and it is published as a named
        // region so the withholding is *provable* from outside the process.
        //
        // `REGION_DELETE` above is declared only when the button is drawn and
        // this one only when it is not, so exactly one of the pair appears on
        // any frame this section runs. That is what makes the harness's
        // absence assertion admissible (`ui-verify`'s `checks` rule 4): "no delete
        // button" and "the panel never opened" are otherwise the same trace,
        // and `TRACE_GATES` — written unconditionally a few lines up — is the
        // third fact that tells them apart.
        let sentence = ui.label(t::delete_refused());
        crate::diag::ui_rect(REGION_DELETE_REFUSED, sentence.rect);
        return;
    }
    ui.horizontal(|ui| {
        let remove = ui
            .button(t::delete_field())
            .on_hover_text(t::delete_field_hover(field.widgets.len()));
        crate::diag::ui_rect(REGION_DELETE, remove.rect);
        if remove.clicked() {
            actions.push(
                FieldAction::DeleteField {
                    field: selected.field.clone(),
                }
                .into(),
            );
        }
        if field.widgets.len() > 1
            && ui
                .button(t::delete_box())
                .on_hover_text(t::delete_box_hover())
                .clicked()
        {
            actions.push(
                FieldAction::DeleteWidget {
                    field: selected.field.clone(),
                    widget: selected.widget,
                }
                .into(),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_base::opendoc::SelectedField;
    use pdfcer_gui_base::opendoc::fixtures::open_local_fixture;

    /// The `/Sig` field both fixtures carry, merged with its widget on page 1.
    fn certifier() -> SelectedField {
        SelectedField {
            field: "Certifier".to_owned(),
            widget: 0,
            page: 0,
        }
    }

    /// **A certified document refuses to delete its form fields, and the
    /// derivation says so.**
    #[test]
    fn a_certified_document_refuses_to_delete_a_selected_field() {
        let mut doc = open_local_fixture("certified-comments.pdf");
        doc.selected_field = Some(certifier());
        assert!(
            refuses_delete(&doc),
            "the delete gate is open on a document carrying an enforced \
             certification — either `deletion_refusal` is not being asked or its \
             answer is being dropped, which is exactly the state that left four \
             live Delete controls on a form nothing could change"
        );
    }

    /// **The uncertified twin permits it**, which is what makes the test
    /// above evidence rather than a tautology.
    #[test]
    fn an_uncertified_document_permits_deleting_a_selected_field() {
        let mut doc = open_local_fixture("threaded-comments.pdf");
        doc.selected_field = Some(certifier());
        assert!(
            !refuses_delete(&doc),
            "the gate refused on the uncertified twin, which differs from the \
             certified fixture only in the catalog's /Perms entry — so this build \
             withholds Delete from every signed document"
        );
    }

    /// **`false` when nothing is selected, on the document that refuses.**
    #[test]
    fn no_field_selected_is_not_a_refusal() {
        let doc = open_local_fixture("certified-comments.pdf");
        assert!(doc.selected_field.is_none());
        assert!(
            !refuses_delete(&doc),
            "an empty field selection is not a refusal; it is nothing to refuse"
        );
    }
}
