//! # `app::actions::export` — the app's side of `pdfcer_gui_export`
//!
//! The export actions live in `pdfcer-gui-export`; this file supplies the one
//! thing they cannot reach from there, the native save dialog, as [`HOST`].
//! Design and rationale: `docs/modules/pdfcer-gui-export/lib.md`.

use std::path::{Path, PathBuf};

pub use pdfcer_gui_export::{ExportDoc, Host, page_list};

use crate::app::state::OpenDoc;

/// The app's half of the export seam.
pub(crate) const HOST: Host = Host { save_path };

/// The operator's chosen file, or `None` when the dialog was dismissed or this
/// build has no way to ask.
fn save_path(suggested: &Path, title: &str) -> Option<PathBuf> {
    match crate::app::files::pick_save_path(suggested, title) {
        crate::app::files::Picked::Path(path) => Some(path),
        crate::app::files::Picked::Cancelled | crate::app::files::Picked::Unavailable => None,
    }
}

/// `doc` as the export crate's handle.
pub(crate) fn export_doc(doc: &mut OpenDoc) -> ExportDoc<'_> {
    ExportDoc::new(doc, HOST)
}
