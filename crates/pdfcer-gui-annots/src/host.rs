//! # `host` — what an annotation verb asks the application for
//!
//! [`AnnotDoc`] is the handle every verb takes: the open document (it
//! dereferences to [`OpenDoc`]) and the [`Host`] that answers for the
//! application. [`Host`] is named once by `pdfcer-gui`: its two edit funnels,
//! its decline slot, its undo-depth check, the draw layer a new mark goes on
//! and the text-box overflow test. The funnel owns the protocol around
//! an edit (cancel the render, bump the epochs, resync the pages, carry the
//! disclosures); every verb here refuses with the engine's [`EditError`].

use std::ops::{Deref, DerefMut};

use pdfcer_core::annot_author::TextAnnotSpec;
use pdfcer_core::edit::{EditError, EditSession, MarkupOptions};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

/// One guarded edit: `(doc, label, page, operands, edit)`. The application
/// runs `edit` once on the session through its funnel and traces it under
/// `label`; a refusal leaves the document alone.
pub type EditFn =
    fn(&mut OpenDoc, &str, usize, usize, &mut dyn FnMut(&mut EditSession) -> EditResult);

/// What one edit returns: its disclosures, or the engine's refusal.
pub type EditResult = Result<Vec<String>, EditError>;

/// Put a decline on the status line.
pub type DeclineFn = fn(Declined);

/// Refuses a fold of more steps than one undo entry may hold, recording the
/// decline.
pub type DepthFn = fn(usize) -> Result<(), EditError>;

/// Put a new mark on the operator's draw layer: `(doc, label, options)` →
/// the options with `/OC` set and the receipt sentence. `None` when the draw
/// layer is hidden, which the application has already declined.
pub type DrawLayerFn = fn(&OpenDoc, &str, MarkupOptions) -> Option<(MarkupOptions, Option<String>)>;

/// Whether a text box's words overflow the box its commit authors.
pub type ClipsFn = fn(&TextAnnotSpec) -> bool;

/// The application's answers to an annotation verb.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel.
    pub edit: EditFn,
    /// The edit funnel for an edit confined to one page's content.
    pub edit_on_page: EditFn,
    /// The decline slot.
    pub decline: DeclineFn,
    /// The undo-depth check.
    pub within_undo_depth: DepthFn,
    /// The draw layer a new mark goes on.
    pub draw_layer: DrawLayerFn,
    /// The text-box overflow test.
    pub text_box_clips: ClipsFn,
}

/// The open document as an annotation verb sees it.
pub struct AnnotDoc<'a> {
    doc: &'a mut OpenDoc,
    host: Host,
}

impl<'a> AnnotDoc<'a> {
    /// Hand `doc` to the annotation verbs, answering through `host`.
    pub fn new(doc: &'a mut OpenDoc, host: Host) -> Self {
        Self { doc, host }
    }

    /// The application's answers.
    pub fn host(&self) -> Host {
        self.host
    }

    /// The decline recorder, copied out so an edit closure can call it.
    pub(crate) fn decline(&self) -> DeclineFn {
        self.host.decline
    }

    /// Run `edit` through `funnel`.
    fn funnel(
        &mut self,
        funnel: EditFn,
        label: &str,
        (page, operands): (usize, usize),
        edit: &mut dyn FnMut(&mut EditSession) -> EditResult,
    ) {
        funnel(self.doc, label, page, operands, edit);
    }

    /// The text-box overflow test, copied out so an edit closure can call it.
    pub(crate) fn clips(&self) -> ClipsFn {
        self.host.text_box_clips
    }

    /// `options` on the draw layer, with its receipt; `None` when refused.
    pub(crate) fn onto_draw_layer(
        &self,
        label: &str,
        options: MarkupOptions,
    ) -> Option<(MarkupOptions, Option<String>)> {
        (self.host.draw_layer)(self.doc, label, options)
    }
}

impl Deref for AnnotDoc<'_> {
    type Target = OpenDoc;

    fn deref(&self) -> &OpenDoc {
        self.doc
    }
}

impl DerefMut for AnnotDoc<'_> {
    fn deref_mut(&mut self) -> &mut OpenDoc {
        self.doc
    }
}

/// Run `edit` once as one guarded edit labelled `label`.
pub(crate) fn vector_edit(
    doc: &mut AnnotDoc<'_>,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> EditResult,
) {
    let funnel = doc.host.edit;
    run_once(doc, funnel, label, (page, operands), edit);
}

/// [`vector_edit`] for an edit confined to `page`'s content.
pub(crate) fn vector_edit_on_page(
    doc: &mut AnnotDoc<'_>,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> EditResult,
) {
    let funnel = doc.host.edit_on_page;
    run_once(doc, funnel, label, (page, operands), edit);
}

/// Run `edit` once through `funnel`.
fn run_once(
    doc: &mut AnnotDoc<'_>,
    funnel: EditFn,
    label: &str,
    at: (usize, usize),
    edit: impl FnOnce(&mut EditSession) -> EditResult,
) {
    let mut once = Some(edit);
    doc.funnel(funnel, label, at, &mut |session| match once.take() {
        Some(edit) => edit(session),
        None => Ok(Vec::new()),
    });
}
