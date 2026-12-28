//! # `text::settings::snapshot` — the words on the snapshot settings
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/snapshot.md`.

pub use pdfcer_gui_base::text::settings::snapshot::*;

use pdfcer_gui_prefs::prefs::snapshot::SnapshotForm;

/// The copy-form setting's name.
#[must_use]
pub const fn form_title() -> &'static str {
    "Region copies as"
}

/// What the copy-form setting changes.
#[must_use]
pub const fn form_silence() -> &'static str {
    "What the Region tool puts on the clipboard when it copies its box."
}

/// One choice's label.
#[must_use]
pub const fn form_label(form: SnapshotForm) -> &'static str {
    match form {
        SnapshotForm::Outlines => "Drawing, with text as outlines",
        SnapshotForm::KeepText => "Drawing, with text kept as text",
        SnapshotForm::Picture => "Picture only",
    }
}

/// The line under one choice.
#[must_use]
pub const fn form_note(form: SnapshotForm) -> &'static str {
    match form {
        SnapshotForm::Outlines => {
            "Scales cleanly and looks the same everywhere; the words cannot be edited."
        }
        SnapshotForm::KeepText => {
            "The words can be edited where they are pasted; a program without the font shows \
             them in a substitute. Text that cannot be kept stays as outlines."
        }
        SnapshotForm::Picture => {
            "A picture at the resolution above, and nothing else. It cannot be scaled \
             without blurring."
        }
    }
}
