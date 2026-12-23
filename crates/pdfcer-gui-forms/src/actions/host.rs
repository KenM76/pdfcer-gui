//! # `actions::host` — what a field verb may touch, and what it asks the app for
//!
//! [`FieldDoc`] is the narrow handle every verb in [`super`] takes instead of
//! the whole open document: the session to read, the edit epoch, the field
//! selection and the page in view. [`Host`] is the application's half, named
//! once by `pdfcer-gui`: its edit funnel, its decline slot, its undo-depth
//! check and the canvas tool switch the placement dialog uses. The handle
//! holds the document only to hand it to the funnel, which owns the protocol
//! around an edit (cancel the render, bump the epochs, resync the pages, carry
//! the disclosures).

use std::sync::Arc;

use pdfcer_core::edit::{EditError, EditSession};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::fieldset::FieldSet;
use pdfcer_gui_base::opendoc::{OpenDoc, SelectedField};

/// One guarded edit: `(doc, label, page, operands, edit)`. The application
/// runs `edit` once on the session through its funnel and traces it under
/// `label`; a refusal leaves the document alone.
pub type EditFn =
    fn(&mut OpenDoc, &str, usize, usize, &mut dyn FnMut(&mut EditSession) -> EditResult);

/// What one edit returns: its disclosures, or the refusal.
/// Refuses a fold of more steps than one undo entry may hold.
pub type DepthFn = fn(usize) -> Result<(), EditError>;

pub type EditResult = Result<Vec<String>, Refused>;

/// The application's answers to a field verb.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel.
    pub edit: EditFn,
    /// Put a decline on the status line.
    pub decline: fn(Declined),
    /// Refuse a gesture of this many commands that one undo step cannot hold,
    /// recording the decline.
    pub within_undo_depth: DepthFn,
    /// Arm the select tool, as placing a field does once it commits.
    pub put_tool_down: fn(&egui::Context),
}

/// The part of the open document a field verb uses.
pub struct FieldDoc<'a> {
    doc: &'a mut OpenDoc,
    host: Host,
}

impl<'a> FieldDoc<'a> {
    /// Narrow `doc` for the field verbs, answering through `host`.
    pub fn new(doc: &'a mut OpenDoc, host: Host) -> Self {
        Self { doc, host }
    }

    /// The application's answers.
    pub fn host(&self) -> Host {
        self.host
    }

    /// The document revision on screen.
    pub fn edit_epoch(&self) -> u64 {
        self.doc.edit_epoch
    }

    /// The session, to read.
    pub fn session(&self) -> &EditSession {
        &self.doc.session
    }

    /// The 0-based page in view.
    pub fn page_index(&self) -> usize {
        self.doc.view.page_index
    }

    /// The focused field.
    pub fn selected(&mut self) -> &mut Option<SelectedField> {
        &mut self.doc.selected_field
    }

    /// The focused field and the rest of a multi-field selection.
    pub fn selection(&mut self) -> (&mut Option<SelectedField>, &mut FieldSet) {
        (&mut self.doc.selected_field, &mut self.doc.field_set)
    }

    /// Whether the document's structure refuses a field delete.
    pub fn refuses_delete(&self) -> bool {
        pdfcer_gui_properties::formfield::document_refuses_delete(self.doc)
    }

    /// The session to itself for a query that changes no document, once the
    /// render worker has let go; `None` while something else holds it.
    pub fn session_for_query(&mut self) -> Option<&mut EditSession> {
        self.doc.render_worker.cancel_and_wait();
        Arc::get_mut(&mut self.doc.session)
    }

    /// Run `edit` through the application's funnel.
    pub(crate) fn funnel(
        &mut self,
        label: &str,
        page: usize,
        operands: usize,
        edit: &mut dyn FnMut(&mut EditSession) -> EditResult,
    ) {
        (self.host.edit)(self.doc, label, page, operands, edit);
    }
}

/// Run `edit` once as one guarded edit labelled `label`.
pub(crate) fn vector_edit<E: Into<Refused>>(
    doc: &mut FieldDoc<'_>,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    let mut once = Some(edit);
    doc.funnel(label, page, operands, &mut |session| match once.take() {
        Some(edit) => edit(session).map_err(Into::into),
        None => Ok(Vec::new()),
    });
}

/// An engine refusal from a field verb, worded for the operator where the
/// engine's sentence names a verb or a key.
#[derive(Debug)]
pub struct Refused {
    /// The engine's refusal.
    pub error: EditError,
    worded: bool,
}

impl Refused {
    /// A refusal from turning a widget, whose three appearance refusals are
    /// worded here rather than by the engine.
    pub(crate) fn worded(error: EditError) -> Self {
        Self {
            error,
            worded: true,
        }
    }
}

impl From<EditError> for Refused {
    fn from(error: EditError) -> Self {
        Self {
            error,
            worded: false,
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::text::panels::widgetturn as t;
        if !self.worded {
            return self.error.fmt(f);
        }
        match &self.error {
            EditError::WidgetTurnNeedsAppearance { .. } => f.write_str(t::needs_appearance()),
            EditError::WidgetTurnSharedAppearance { .. } => f.write_str(t::shared_appearance()),
            EditError::WidgetTurned { degrees, .. } => f.write_str(&t::needs_upright(*degrees)),
            other => other.fmt(f),
        }
    }
}
