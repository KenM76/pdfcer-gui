//! # `textstyle::host` — what a restyle may touch, and what it asks the app for
//!
//! [`StyleDoc`] is the handle every restyle verb takes instead of the whole
//! open document: the document to read, the text selection and the style
//! donors to write, and the edit funnel. [`Host`] is the application's half,
//! named once by `pdfcer-gui`: its edit funnel, its decline slot, its text
//! selection resolver and its font-file picker. Every document write goes
//! through the funnel, which owns the protocol around an edit (cancel the
//! render, bump the epochs, resync the pages, carry the disclosures).

use std::fmt;
use std::path::PathBuf;

use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::{FormatError, ReflowApplyError, TextPosition};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::textselection::TextSelection;

/// How far one edit's effect reaches, for the funnel's invalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Anything in the document may have changed.
    Document,
    /// Only the edited page's content changed.
    Page,
}

/// One guarded edit: `(doc, label, page, operands, scope, edit)`. The
/// application runs `edit` once on the session through its funnel and traces it
/// under `label`; a refusal leaves the document alone.
pub type EditFn =
    fn(&mut OpenDoc, &str, usize, usize, Scope, &mut dyn FnMut(&mut EditSession) -> EditResult);

/// What one edit returns: its disclosures, or the refusal.
pub type EditResult = Result<Vec<String>, Refused>;

/// The text selection on `page` covering `from..to`, resolved against the
/// provenance text cache; `None` when the span no longer resolves.
pub type SpanFn = fn(&OpenDoc, usize, TextPosition, TextPosition) -> Option<TextSelection>;

/// `previous` re-resolved against the page text after an edit; `None` when the
/// sweep no longer resolves.
pub type ReselectFn = fn(&OpenDoc, usize, &TextSelection) -> Option<TextSelection>;

/// The application's answers to a restyle.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel.
    pub edit: EditFn,
    /// Put a decline on the status line.
    pub decline: fn(Declined),
    /// Resolve a character span to a selection.
    pub select_span: SpanFn,
    /// Re-resolve the operator's sweep after an edit.
    pub reselect: ReselectFn,
    /// Ask the operator for a font file; `None` when he cancels.
    pub pick_font_file: fn() -> Option<PathBuf>,
}

/// The part of the open document a restyle uses.
pub struct StyleDoc<'a> {
    doc: &'a mut OpenDoc,
    host: Host,
}

impl<'a> StyleDoc<'a> {
    /// Narrow `doc` for the restyle verbs, answering through `host`.
    pub fn new(doc: &'a mut OpenDoc, host: Host) -> Self {
        Self { doc, host }
    }

    /// The application's answers.
    pub fn host(&self) -> Host {
        self.host
    }

    /// The document, to read.
    pub fn doc(&self) -> &OpenDoc {
        self.doc
    }

    /// The operator's text sweep.
    pub fn text_selection(&mut self) -> &mut Option<TextSelection> {
        &mut self.doc.text_selection
    }

    /// The face files Bold and Italic may borrow a real face from.
    pub fn style_donors(&mut self) -> &mut Vec<PathBuf> {
        &mut self.doc.style_donors
    }

    /// Put `declined` on the status line.
    pub(crate) fn decline(&self, declined: Declined) {
        (self.host.decline)(declined);
    }

    /// Run `edit` through the application's funnel.
    pub(crate) fn funnel(
        &mut self,
        (label, page, operands): (&str, usize, usize),
        scope: Scope,
        edit: &mut dyn FnMut(&mut EditSession) -> EditResult,
    ) {
        (self.host.edit)(self.doc, label, page, operands, scope, edit);
    }
}

/// Run `edit` once as one guarded edit labelled `label`, scoped to `scope`.
pub(crate) fn vector_edit<E: Into<Refused>>(
    doc: &mut StyleDoc<'_>,
    (label, page, operands): (&str, usize, usize),
    scope: Scope,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    let mut once = Some(edit);
    doc.funnel(
        (label, page, operands),
        scope,
        &mut |session| match once.take() {
            Some(edit) => edit(session).map_err(Into::into),
            None => Ok(Vec::new()),
        },
    );
}

/// An engine refusal from a restyle or a reflow.
#[derive(Debug)]
pub enum Refused {
    /// `format_text` and its siblings refused.
    Format(FormatError),
    /// `reflow_block` refused.
    Reflow(ReflowApplyError),
}

impl From<FormatError> for Refused {
    fn from(error: FormatError) -> Self {
        Self::Format(error)
    }
}

impl From<ReflowApplyError> for Refused {
    fn from(error: ReflowApplyError) -> Self {
        Self::Reflow(error)
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(error) => error.fmt(f),
            Self::Reflow(error) => error.fmt(f),
        }
    }
}
