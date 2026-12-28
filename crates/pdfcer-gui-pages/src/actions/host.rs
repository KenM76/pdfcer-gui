//! # `actions::host` — what a page verb asks the app for
//!
//! [`PageDoc`] is the handle every page verb that edits takes: the open
//! document and the [`Host`] that answers for the application. A structural
//! edit re-establishes the whole view (see [`super::resync`]), so the handle
//! does not narrow the document; it dereferences to it and carries the host.
//! [`Host`] is the application's half, named once by `pdfcer-gui`: its edit
//! funnel, its save picker, its same-file test and the pickers the page
//! dialogs use. The funnel owns the protocol around an edit (cancel the
//! render, bump the epochs, resync the pages, carry the disclosures).

use std::ops::{Deref, DerefMut};
use std::path::Path;

use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

/// Ask for a path to write a new file to: the suggested path and the
/// picker's title.
pub type SavePathFn = fn(&Path, &str) -> SavePick;

/// What the save picker answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavePick {
    /// The operator (or the diagnostic seam) named this file.
    Path(std::path::PathBuf),
    /// The operator dismissed the picker.
    Cancelled,
    /// This build has no way to ask.
    NoPicker,
}

/// Whether two paths name the same file.
pub type SameFileFn = fn(&Path, &Path) -> bool;

/// The application's answers to a page verb.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel.
    pub funnel: Funnel<Refused>,
    /// The save picker Pages ▸ Extract asks for its new file's path.
    pub pick_save_path: SavePathFn,
    /// The test that keeps Split from writing over the open file.
    pub same_file: SameFileFn,
    /// Whether a scripted answer is waiting for a pick, which a Browse button
    /// that draws every frame takes as a second click.
    pub answered: AnsweredFn,
    /// Ask the operator for what a page dialog needs from the file system.
    pub pick: PickFn,
}

/// What a page dialog asks the file system for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The folder Pages ▸ Split writes its parts to.
    SplitFolder,
    /// The PDFs the Bates batch numbers.
    BatesSources,
    /// The folder the Bates batch writes its copies to.
    BatesFolder,
}

/// Whether a scripted answer is waiting for `Pick`.
pub type AnsweredFn = fn(Pick) -> bool;

/// The paths picked; empty when the operator dismissed the picker. A folder
/// pick returns at most one.
pub type PickFn = fn(Pick) -> Vec<std::path::PathBuf>;

/// The open document as a page verb sees it.
pub struct PageDoc<'a> {
    doc: &'a mut OpenDoc,
    host: Host,
}

impl<'a> PageDoc<'a> {
    /// Hand `doc` to the page verbs, answering through `host`.
    pub fn new(doc: &'a mut OpenDoc, host: Host) -> Self {
        Self { doc, host }
    }

    /// The application's answers.
    pub fn host(&self) -> Host {
        self.host
    }
}

impl Deref for PageDoc<'_> {
    type Target = OpenDoc;

    fn deref(&self) -> &OpenDoc {
        self.doc
    }
}

impl DerefMut for PageDoc<'_> {
    fn deref_mut(&mut self) -> &mut OpenDoc {
        self.doc
    }
}

/// Run `edit` once as one guarded edit labelled `label`.
pub(crate) fn vector_edit<E: Into<Refused>>(
    doc: &mut PageDoc<'_>,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    doc.host.funnel.run(doc.doc, label, page, operands, edit);
}

/// A page verb's refusal: the engine's, or a sentence worded here.
#[derive(Debug)]
pub enum Refused {
    /// The engine refused.
    Engine(EditError),
    /// The verb worded its own refusal.
    Worded(String),
}

impl From<EditError> for Refused {
    fn from(error: EditError) -> Self {
        Self::Engine(error)
    }
}

impl From<String> for Refused {
    fn from(sentence: String) -> Self {
        Self::Worded(sentence)
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Engine(error) => error.fmt(f),
            Self::Worded(sentence) => f.write_str(sentence),
        }
    }
}
