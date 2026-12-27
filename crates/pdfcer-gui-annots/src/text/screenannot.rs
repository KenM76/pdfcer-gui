//! # `text::screenannot` — this crate's `screenannot` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/screenannot.md`.

pub use pdfcer_gui_files::text::screenannot::*;

use pdfcer_forms::annot_author::ScreenTrigger;

/// The type a clip gets when its extension is not in the table.
pub const FALLBACK_TYPE: &str = "application/octet-stream";

/// The label over the MIME-type field.
#[must_use]
pub const fn type_label() -> &'static str {
    "Media type"
}

/// Under the MIME-type field, when the extension suggested it.
#[must_use]
pub const fn type_suggested() -> &'static str {
    "Suggested from the file's extension. The PDF standard names no required \
     formats, so whether it plays depends on the reader."
}

/// Under the MIME-type field, when the extension suggested nothing.
#[must_use]
pub const fn type_unknown() -> &'static str {
    "pdfcer does not recognise this file's extension. Type its media type \
     (for example video/mp4), or readers will not know how to play it."
}

/// The label over the trigger choice.
#[must_use]
pub const fn trigger_heading() -> &'static str {
    "Starts playing"
}

/// One trigger, as an operator reads it.
#[must_use]
pub const fn trigger_label(trigger: ScreenTrigger) -> &'static str {
    match trigger {
        ScreenTrigger::Click => "When the region is clicked",
        ScreenTrigger::PageOpen => "When the page opens",
    }
}

/// The label of the temporary-file choice.
#[must_use]
pub const fn temp_label() -> &'static str {
    "Readers may copy the clip to a temporary file"
}

/// The temporary-file choice's hover: why it is a choice at all.
#[must_use]
pub const fn temp_hover() -> &'static str {
    "Some media players can only play a clip from a file on disk. The PDF \
     standard's default is Never, which stops those players; it does not say \
     which players they are, so pdfcer starts at \"If the document allows \
     copying\"."
}
