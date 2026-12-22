//! The two answers the editor asks the application for: who writes the
//! clipboard, and whether a document has a file behind it. The application
//! names both once at start-up ([`set_hooks`]); the first call wins.

use std::sync::OnceLock;

use pdfcer_gui_base::opendoc::OpenDoc;

/// The application's answers.
#[derive(Clone, Copy)]
pub struct Hooks {
    /// Put `text` on the clipboard and trace it under `source`.
    pub copy: fn(&egui::Context, &str, &str),
    /// Whether `doc` has a real file behind it, so Save writes in place.
    pub has_file: fn(&OpenDoc) -> bool,
}

static HOOKS: OnceLock<Hooks> = OnceLock::new();

/// Name the application's answers. Unset, a copy places nothing and every
/// document is treated as having no file.
pub fn set_hooks(hooks: Hooks) {
    let _ = HOOKS.set(hooks);
}

/// Put `text` on the clipboard through the application.
pub(crate) fn copy(ctx: &egui::Context, text: &str, source: &str) {
    if let Some(h) = HOOKS.get() {
        (h.copy)(ctx, text, source);
    }
}

/// Whether `doc` has a file behind it, as the application judges.
pub(crate) fn has_file(doc: &OpenDoc) -> bool {
    HOOKS.get().is_some_and(|h| (h.has_file)(doc))
}
