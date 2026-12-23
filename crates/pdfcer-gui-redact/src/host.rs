//! # `host` — what the redaction windows are handed by the application

use std::path::{Path, PathBuf};

/// The application's half of Apply redactions.
#[derive(Clone, Copy, Debug)]
pub struct Host {
    /// Ask where to save the redacted copy, starting at `suggested`, titled
    /// `title`. `None` when the picker was dismissed or this build has none.
    pub pick_save_path: fn(suggested: &Path, title: &str) -> Option<PathBuf>,
}
