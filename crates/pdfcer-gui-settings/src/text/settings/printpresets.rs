//! # `text::settings::printpresets` — the words on the Print presets page
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/printpresets.md`.

pub use pdfcer_gui_base::text::settings::printpresets::*;

/// Beside the default folder, which cannot be removed.
#[must_use]
pub const fn default_note() -> &'static str {
    "default: new presets are saved here"
}

/// Hover on the default folder.
#[must_use]
pub const fn default_hover() -> &'static str {
    "The print-presets folder in pdfcer's settings folder. It is always searched first and \
     cannot be removed."
}

/// In place of the default folder when the program has no settings folder.
#[must_use]
pub const fn no_default() -> &'static str {
    "pdfcer has no settings folder here, so presets cannot be saved; extra folders are still \
     searched."
}

/// The Open button beside the default folder.
#[must_use]
pub const fn open_folder() -> &'static str {
    "Open"
}

/// The Open button's hover.
#[must_use]
pub const fn open_hover() -> &'static str {
    "Show this folder in File Explorer, to copy presets in or out."
}
