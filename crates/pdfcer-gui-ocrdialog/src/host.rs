//! # `host` — what the Recognise text window is handed by the application

use std::path::PathBuf;

/// The application's half of Recognise text's word-list picker.
#[derive(Clone, Copy, Debug)]
pub struct Host {
    /// Whether a scripted word-list answer is waiting, which the window takes
    /// as a press of Add word list.
    pub words_answered: fn() -> bool,
    /// Ask for a word list: the scripted answer when set, else the native
    /// picker. `None` when dismissed.
    pub pick_words: fn() -> Option<PathBuf>,
}
