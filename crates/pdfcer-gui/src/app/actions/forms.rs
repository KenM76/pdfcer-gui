//! # `app::actions::forms` — the application's side of the field verbs
//!
//! The verbs live in `pdfcer_gui_forms::actions`, reached through a
//! [`FieldDoc`] over the open document. This module supplies the [`HOST`]
//! that handle carries — the edit funnel, the decline recorder and the undo
//! depth check — and applies the few verbs that need more than the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/actions.md`.

use crate::app::state::OpenDoc;
use pdfcer_core::edit::EditSession;
pub use pdfcer_gui_forms::actions::{
    FieldAction, FieldDoc, Host, Refused, author, delete, edit_properties, edit_widget,
    field_names, groups, paste, radiogroup, scripts, widget,
};

/// What every field verb runs against: the app's funnel, decline line and
/// undo depth.
pub(crate) const HOST: Host = Host {
    edit,
    decline: crate::app::status::decline::record_declined,
    within_undo_depth: super::foldeach::within_undo_depth,
};

/// The open document as a field verb sees it.
pub(crate) fn field_doc(doc: &mut OpenDoc) -> FieldDoc<'_> {
    FieldDoc::new(doc, HOST)
}

fn edit(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: &mut dyn FnMut(&mut EditSession) -> Result<Vec<String>, Refused>,
) {
    super::apply::vector_edit(doc, label, page, operands, |session| edit(session));
}

impl crate::app::unlock::Refusal for Refused {
    fn encrypted(&self) -> bool {
        crate::app::unlock::Refusal::encrypted(&self.error)
    }
}

/// Apply every form-field verb that needs the open document and nothing else.
pub fn apply(doc: &mut OpenDoc, action: FieldAction) {
    let Some(action) = pdfcer_gui_forms::actions::apply(&mut field_doc(doc), action) else {
        return;
    };
    match action {
        FieldAction::PickButtonIcon { field, widget } => {
            super::buttonicon::pick(doc, &field, widget);
        }
        FieldAction::ReorderAnnotations { page, order } => {
            super::reorder::reorder_annotations(doc, page, &order);
        }
        FieldAction::SetPageTabs { page, tabs } => super::reorder::set_page_tabs(doc, page, tabs),
        FieldAction::Edit(edit) => crate::panels::forms::edit::apply(doc, &edit),
        FieldAction::AdjustHandSign {
            field,
            page,
            from,
            to,
        } => super::handsign::adjust(doc, &field, page, from, to),
        // Unreachable rather than unhandled: `super::apply` holds the dialog
        // and defaults state these need.
        other => debug_assert!(
            false,
            // ui-text-exempt: a debug_assert message for a developer; never rendered.
            "{other:?} is applied in super::apply, which holds the dialog and defaults state"
        ),
    }
}

#[cfg(test)]
mod tests;
