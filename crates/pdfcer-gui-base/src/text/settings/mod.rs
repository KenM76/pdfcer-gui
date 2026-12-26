//! # `text::settings` — every word the Settings window shows
//!
//! The catalog area for `pdfcer_gui::dialogs::settings`. Ported from the old
//! shell's `ui_text.rs`, where these strings occupied roughly 700 lines in the
//! middle of a 7,912-line file.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/mod.md`.

pub mod bytes;
pub mod extract;
pub mod keys;
pub mod look;
/// The page list and search box.
pub mod nav;
/// The extra OCR model folders.
pub mod ocrmodels;
/// The two print-ready colour controls and the field wash. Its header says
/// which of the three is there for a weak reason and should move out first if
/// the module grows.
pub mod print_colour;
/// The Print presets page.
pub mod printpresets;
/// The settings that change pdfcer's own window.
pub mod shell;
pub mod snapshot;

pub use bytes::*;
pub use extract::*;
pub use look::*;
pub use nav::*;
pub use print_colour::*;
pub use shell::*;

// ===========================================================================
// Window chrome
// ===========================================================================

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Settings"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "The PDF standard leaves some things genuinely undefined, so different \
     programs can open the same file and be equally correct while showing you \
     different results. Where that happens, pdfcer asks you rather than deciding \
     quietly. Each choice below says what the standard does not settle, what \
     pdfcer ships as its answer and why, and what changing it affects."
}

// ===========================================================================
// Buttons
// ===========================================================================

/// The commit button.
#[must_use]
pub const fn save() -> &'static str {
    "Save"
}

/// The abort button.
#[must_use]
pub const fn cancel() -> &'static str {
    "Cancel"
}

/// What Cancel promises, said plainly and unconditionally.
#[must_use]
pub const fn cancel_tooltip() -> &'static str {
    "Close without changing anything. Nothing you have clicked here has taken \
     effect yet."
}

/// The status-bar line after a successful save.
#[must_use]
pub fn saved(path: &str) -> String {
    format!("Settings saved to {path}.")
}

/// The status-bar line after a failed save.
#[must_use]
pub fn save_failed(reason: &str) -> String {
    format!(
        "Settings could NOT be saved: {reason} — this session is using your \
         choices, but they will be gone when pdfcer restarts."
    )
}

// ===========================================================================
// Group headings
// ===========================================================================

/// The folder picker's title bar.
#[must_use]
pub const fn font_folder_dialog_title() -> &'static str {
    "Choose a folder pdfcer may take fonts from"
}
