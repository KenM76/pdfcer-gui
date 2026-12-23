//! What the optimisation windows need from the app: the scripted and
//! later-frame answers to the settings-file picker, which live in
//! `pdfcer-gui`'s `app::files`. The app supplies one [`Host`] when it opens
//! the compact window.

use std::path::PathBuf;

/// The answer a pick keyed by an environment-variable name already has:
/// `Some(Some(path))` a file, `Some(None)` declined, `None` no answer yet, so
/// the native picker runs.
pub type Seeded = Option<Option<PathBuf>>;

/// The app's half of the settings-file picker.
#[derive(Clone, Copy)]
pub struct Host {
    /// Whether the pick keyed `env` has an answer waiting, so a Browse button
    /// drawn every frame takes it as a second click.
    pub answered: fn(&str) -> bool,
    /// The answer the pick keyed `env` already has.
    pub seeded: fn(&'static str) -> Seeded,
}
