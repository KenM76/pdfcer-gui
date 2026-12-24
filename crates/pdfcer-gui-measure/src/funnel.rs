//! # `funnel` — the application's edit funnel, as a feature crate reaches it
//!
//! The protocol around an edit (cancel the render worker, take the session,
//! bump the epochs, carry the disclosures, word a refusal) is the
//! application's `app::actions::funnel`. This is only its shape: four
//! pointers a feature crate's verbs call, generic over the crate's own
//! refusal type, and the adapter that hands a one-shot edit body to them.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/funnel.md`.

use pdfcer_core::edit::{EditError, EditSession};

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

/// What one edit body returns: its disclosures, or the refusal.
pub type EditResult<E> = Result<Vec<String>, E>;

/// One guarded edit: `(doc, label, page, operands, edit)`. The application
/// runs `edit` once on the session and traces it under `label`; a refusal
/// leaves the document alone.
pub type EditFn<E> =
    fn(&mut OpenDoc, &str, usize, usize, &mut dyn FnMut(&mut EditSession) -> EditResult<E>);

/// The application's edit funnel. `E` is the refusal type the crate's verbs
/// return; the application bounds it (`Display` and its encryption test).
pub struct Funnel<E> {
    /// An edit that may change anything in the document.
    pub edit: EditFn<E>,
    /// An edit confined to the content of its `page` argument.
    pub edit_on_page: EditFn<E>,
    /// Put a decline on the status line.
    pub decline: fn(Declined),
    /// Refuse a gesture of this many commands that one undo step cannot hold,
    /// recording the decline.
    pub within_undo_depth: fn(usize) -> Result<(), EditError>,
}

impl<E> Clone for Funnel<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E> Copy for Funnel<E> {}

impl<E> Funnel<E> {
    /// Run `edit` once through [`Self::edit`].
    pub fn run<F: Into<E>>(
        self,
        doc: &mut OpenDoc,
        label: &str,
        page: usize,
        operands: usize,
        edit: impl FnOnce(&mut EditSession) -> EditResult<F>,
    ) {
        once(self.edit, doc, label, page, operands, edit);
    }

    /// Run `edit` once through [`Self::edit_on_page`].
    pub fn run_on_page<F: Into<E>>(
        self,
        doc: &mut OpenDoc,
        label: &str,
        page: usize,
        operands: usize,
        edit: impl FnOnce(&mut EditSession) -> EditResult<F>,
    ) {
        once(self.edit_on_page, doc, label, page, operands, edit);
    }
}

/// Hand a one-shot body to a funnel pointer, which takes `FnMut`; a second
/// call, which the funnel never makes, would change nothing.
fn once<E, F: Into<E>>(
    run: EditFn<E>,
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> EditResult<F>,
) {
    let mut once = Some(edit);
    run(
        doc,
        label,
        page,
        operands,
        &mut |session| match once.take() {
            Some(edit) => edit(session).map_err(Into::into),
            None => Ok(Vec::new()),
        },
    );
}
