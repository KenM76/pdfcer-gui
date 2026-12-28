//! The application's edit funnel, as a feature crate's verbs reach it.
//!
//! The protocol around an edit (cancel the render worker, take the session,
//! bump the epochs, carry the disclosures, word a refusal) is `pdfcer-gui`'s
//! `app::actions::funnel`, which fills one [`Funnel`] per refusal type. This
//! crate is only its shape: the pointers, and the adapter that hands a
//! one-shot edit body to them.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-funnel/lib.md`.

#![forbid(unsafe_code)]

use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_session::kind::CommandKind;

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

/// What one edit body returns: its disclosures, or the refusal.
pub type EditResult<E> = Result<Vec<String>, E>;

/// One guarded edit: `(doc, label, page, operands, edit)`. The application
/// runs `edit` once on the session and traces it under `label`; a refusal
/// leaves the document alone.
pub type EditFn<E> =
    fn(&mut OpenDoc, &str, usize, usize, &mut dyn FnMut(&mut EditSession) -> EditResult<E>);

/// The application's edit funnel. `E` is the refusal type the verbs return;
/// the application bounds it (`Display` and its encryption test).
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
    /// Fold the last `pieces` commands into one undo entry of `kind`, or add
    /// the sentence saying the gesture takes several undo presses to `said`
    /// (which it also de-duplicates).
    pub fold_or_say: fn(&mut EditSession, usize, CommandKind, &mut Vec<String>),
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

impl<E> Funnel<E> {
    /// A funnel that runs nothing, records nothing and accepts every depth:
    /// for a test that reads what a verb or window raises, not what it edits.
    pub const fn inert() -> Self {
        Self {
            edit: inert_edit::<E>,
            edit_on_page: inert_edit::<E>,
            decline: |_| {},
            within_undo_depth: |_| Ok(()),
            fold_or_say: |_, _, _, _| {},
        }
    }
}

fn inert_edit<E>(
    _: &mut OpenDoc,
    _: &str,
    _: usize,
    _: usize,
    _: &mut dyn FnMut(&mut EditSession) -> EditResult<E>,
) {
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
