//! # `host` — what an export asks the application for
//!
//! [`ExportDoc`] is the handle every export takes: the open document (it
//! dereferences to [`OpenDoc`]) and the [`Host`] that answers for the
//! application. An export never edits the document, so the host carries no
//! edit funnel; it carries the native save dialog, which only the application
//! may open.

use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use pdfcer_gui_base::opendoc::OpenDoc;

/// Ask where to write: `(suggested, title)`. `None` when the operator
/// dismissed the dialog or the build cannot ask.
pub type SavePathFn = fn(&Path, &str) -> Option<PathBuf>;

/// The application's answers to an export.
#[derive(Clone, Copy)]
pub struct Host {
    /// The save dialog.
    pub save_path: SavePathFn,
}

/// The open document as an export sees it.
pub struct ExportDoc<'a> {
    doc: &'a mut OpenDoc,
    host: Host,
}

impl<'a> ExportDoc<'a> {
    /// Hand `doc` to the exports, answering through `host`.
    pub fn new(doc: &'a mut OpenDoc, host: Host) -> Self {
        Self { doc, host }
    }

    /// The application's answers.
    pub fn host(&self) -> Host {
        self.host
    }

    /// Ask where to write, opening the dialog at `suggested`.
    pub(crate) fn save_path(&self, suggested: &Path, title: &str) -> Option<PathBuf> {
        (self.host.save_path)(suggested, title)
    }
}

impl Deref for ExportDoc<'_> {
    type Target = OpenDoc;

    fn deref(&self) -> &OpenDoc {
        self.doc
    }
}

impl DerefMut for ExportDoc<'_> {
    fn deref_mut(&mut self) -> &mut OpenDoc {
        self.doc
    }
}
