//! # `dialogs::redacthost` — the save picker Apply redactions and Encrypt /
//! Permissions are handed
//!
//! The save picker in `app::files`, handed to `pdfcer_gui_redact` and
//! `pdfcer_gui_protect`, whose windows cannot reach it.

use std::path::{Path, PathBuf};

use crate::app::files::{self, Picked};
use pdfcer_gui_redact::host::Host;

pub(super) const HOST: Host = Host { pick_save_path };

pub(super) fn pick_save_path(suggested: &Path, title: &str) -> Option<PathBuf> {
    match files::pick_save_path(suggested, title) {
        Picked::Path(path) => Some(path),
        Picked::Cancelled | Picked::Unavailable => None,
    }
}
