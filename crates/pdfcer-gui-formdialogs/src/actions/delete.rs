//! # `pdfcer_gui_formdialogs::actions::delete` — the structural delete verbs, and the
//! gate that is the last door to them
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions/delete.md`.

use super::host::{FieldDoc, vector_edit};

/// **Delete a whole field, with every widget it draws.**
pub fn field(doc: &mut FieldDoc<'_>, field: &str) {
    if refused(doc, "delete-field", field) {
        return;
    }
    let before = doc.edit_epoch();
    vector_edit(doc, "delete-field", 0, 1, |session| {
        session.forms_mut().delete_field(field).map(|outcome| {
            let mut lines = vec![crate::text::forms::form_field_deleted(
                outcome.widgets_removed,
            )];
            // Rule 4, and the sharper half of it: pdfcer knows it just
            // broke buttons elsewhere and CANNOT repair them.
            //
            // A rename can repoint an action, because the field still exists
            // under a known name. A deletion cannot — there is no name left to
            // point at — so the engine counts the references and repairs
            // nothing. Its own words: *"each one is a button that will do less
            // than it says when pressed."*
            //
            // Nothing in the saved file records that pdfcer knew. Without
            // this sentence the operator discovers it when a Reset button
            // quietly stops resetting one field, which is not a thing anybody
            // notices until it matters.
            if outcome.action_targets_orphaned > 0 {
                lines.push(crate::text::forms::form_field_actions_orphaned(
                    outcome.action_targets_orphaned,
                ));
            }
            lines
        })
    });
    clear_selection_if_edited(doc, before);
}

/// **Delete one widget, leaving the field.**
pub fn widget(doc: &mut FieldDoc<'_>, field: &str, widget: usize) {
    if refused(doc, "delete-widget", field) {
        return;
    }
    let before = doc.edit_epoch();
    vector_edit(doc, "delete-widget", 0, 1, |session| {
        session
            .forms_mut()
            .delete_widget(field, widget)
            .map(|outcome| {
                vec![if outcome.field_removed {
                    crate::text::forms::form_widget_deleted_last()
                } else {
                    crate::text::forms::form_widget_deleted()
                }]
            })
    });
    clear_selection_if_edited(doc, before);
}

/// **Delete several boxes as one undo step** — the selected fields of a
/// multi-field selection, by one `EditSession::delete_widgets`. Indices are
/// as selected; the engine orders the deletions so renumbering never shifts
/// a target.
pub fn widgets(doc: &mut FieldDoc<'_>, widgets: &[pdfcer_gui_base::opendoc::SelectedField]) {
    let Some(first) = widgets.first() else {
        return;
    };
    if refused(doc, "delete-widgets", &first.field) {
        return;
    }
    let mut order: Vec<(&str, usize)> = widgets
        .iter()
        .map(|w| (w.field.as_str(), w.widget))
        .collect();
    order.sort_by(|a, b| a.0.cmp(b.0).then(b.1.cmp(&a.1)));
    order.dedup();
    let before = doc.edit_epoch();
    let mut report = (0_usize, false);
    let depth = doc.host().funnel.within_undo_depth;
    vector_edit(doc, "delete-widgets", first.page, order.len(), |session| {
        commit(session, &order, depth, &mut report)
    });
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "delete-widgets-applied deleted={}/{} one_step={} engine=delete_widgets",
            report.0,
            order.len(),
            report.1
        )
    });
    clear_selection_if_edited(doc, before);
}

/// One `delete_widgets` call over `order`; all-or-nothing, one undo entry.
/// `report` is (deleted, folded).
fn commit(
    session: &mut pdfcer_core::edit::EditSession,
    order: &[(&str, usize)],
    within_undo_depth: fn(usize) -> Result<(), pdfcer_edit_error::EditError>,
    report: &mut (usize, bool),
) -> Result<Vec<String>, pdfcer_edit_error::EditError> {
    within_undo_depth(order.len())?;
    let gone = session.forms_mut().delete_widgets(order)?;
    let fields_removed = gone.iter().filter(|d| d.field_removed).count();
    let orphaned: usize = gone.iter().map(|d| d.action_targets_orphaned).sum();
    *report = (gone.len(), true);
    let mut said = vec![crate::text::forms::form_widgets_deleted(
        gone.len(),
        fields_removed,
    )];
    if orphaned > 0 {
        said.push(crate::text::forms::form_fields_actions_orphaned(orphaned));
    }
    Ok(said)
}

/// **Delete several whole fields as one undo step**, every box of each. The
/// engine deletes one field per command, so each goes by `delete_field` and
/// the commands pushed are folded by `coalesce_last`.
pub fn fields(doc: &mut FieldDoc<'_>, fields: &[String], page: usize) {
    let Some(first) = fields.first() else {
        return;
    };
    if refused(doc, "delete-fields", first) {
        return;
    }
    let before = doc.edit_epoch();
    let mut report = (0_usize, false);
    let depth = doc.host().funnel.within_undo_depth;
    vector_edit(doc, "delete-fields", page, fields.len(), |session| {
        commit_fields(session, fields, depth, &mut report)
    });
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "delete-fields-applied deleted={}/{} one_step={}",
            report.0,
            fields.len(),
            report.1
        )
    });
    clear_selection_if_edited(doc, before);
}

/// Delete each field in `fields`, then fold. `report` is (deleted, folded).
fn commit_fields(
    session: &mut pdfcer_core::edit::EditSession,
    fields: &[String],
    within_undo_depth: fn(usize) -> Result<(), pdfcer_edit_error::EditError>,
    report: &mut (usize, bool),
) -> Result<Vec<String>, pdfcer_edit_error::EditError> {
    use pdfcer_edit_error::EditError;
    use pdfcer_gui_foundation::foldeach::{OnRefusal, fold_each};
    use pdfcer_session::kind::CommandKind;
    let (mut boxes, mut orphaned) = (0_usize, 0_usize);
    let done = fold_each(
        session,
        fields.iter().map(String::as_str),
        CommandKind::DeleteFormField,
        OnRefusal::Stop,
        within_undo_depth,
        |session, field| {
            let gone = session.forms_mut().delete_field(field)?;
            boxes += gone.widgets_removed;
            orphaned += gone.action_targets_orphaned;
            Ok::<_, EditError>(Some(Vec::new()))
        },
    )?;
    let (pushed, folded, failure) = (done.run.pushed, done.folded, done.run.failure);
    *report = (pushed, folded);
    let mut said = vec![crate::text::forms::form_fields_deleted(pushed, boxes)];
    if let Some(e) = failure {
        if pushed == 0 {
            return Err(e);
        }
        said.push(crate::text::forms::form_fields_partly_deleted(
            pushed,
            fields.len(),
            &e.to_string(),
        ));
    }
    if orphaned > 0 {
        said.push(crate::text::forms::form_fields_actions_orphaned(orphaned));
    }
    if !folded {
        said.push(pdfcer_gui_properties::text::markup::deleted_not_one_undo().to_owned());
    }
    Ok(said)
}

/// **Decline a structural form delete in WORDS, and keep the selection.**
fn refused(doc: &FieldDoc<'_>, label: &str, field: &str) -> bool {
    if !doc.refuses_delete() {
        return false;
    }
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI.
            // `-declined`, NOT the bare `{label}`: `tools/gates/check-trace-names.py`
            // forbids a module's own line from sharing its first token with a
            // `vector_edit` funnel label, and both labels passed here are such
            // labels. A harness asking `last("delete-widget")` would otherwise
            // read whichever of the two lines came last.
            "{label}-declined field={field} reason=structural-form-refusal"
        )
    });
    (doc.host().funnel.decline)(pdfcer_gui_base::declined::Declined::FieldDeleteRefused);
    true
}

/// **Clear the field selection only if the edit actually landed.**
fn clear_selection_if_edited(doc: &mut FieldDoc<'_>, epoch_before: u64) {
    if doc.edit_epoch() != epoch_before {
        *doc.selected() = None;
    }
}
