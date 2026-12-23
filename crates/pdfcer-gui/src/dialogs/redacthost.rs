//! # `dialogs::redacthost` — the app's half of Apply redactions
//!
//! The save picker in `app::files`, handed to `pdfcer_gui_redact`, whose
//! window cannot reach it.

use std::path::{Path, PathBuf};

use crate::app::files::{self, Picked};
use pdfcer_gui_redact::host::Host;

pub(super) const HOST: Host = Host { pick_save_path };

fn pick_save_path(suggested: &Path, title: &str) -> Option<PathBuf> {
    match files::pick_save_path(suggested, title) {
        Picked::Path(path) => Some(path),
        Picked::Cancelled | Picked::Unavailable => None,
    }
}
