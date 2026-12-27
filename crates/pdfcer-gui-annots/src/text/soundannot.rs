//! # `text::soundannot` — this crate's `soundannot` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/soundannot.md`.

pub use pdfcer_gui_files::text::soundannot::*;

use pdfcer_forms::annot_author::SoundIcon;

/// The label over the icon chooser.
#[must_use]
pub const fn icon_heading() -> &'static str {
    "Icon"
}

/// One sound icon's name, as an operator reads it.
#[must_use]
pub const fn icon_label(icon: &SoundIcon) -> &'static str {
    match icon {
        SoundIcon::Speaker => "Speaker",
        SoundIcon::Mic => "Microphone",
        // Never offered; a file can carry one, a chooser never authors one.
        SoundIcon::Other(_) => "Another icon",
    }
}

/// The resample choice's label.
#[must_use]
pub const fn resample_label() -> &'static str {
    "Convert to a standard rate (11,025 or 22,050 Hz)"
}

/// The resample choice's hover: why it is a choice at all.
#[must_use]
pub const fn resample_hover() -> &'static str {
    "The PDF standard asks for these rates and also tells readers to convert \
     any other rate as they play. Left off, the recording keeps its own rate \
     and quality."
}

/// The downmix choice's label.
#[must_use]
pub const fn downmix_label() -> &'static str {
    "Mix more than two channels down to mono"
}

/// The downmix choice's hover.
#[must_use]
pub const fn downmix_hover() -> &'static str {
    "A PDF sound holds at most two channels. Left off, a recording with more \
     is refused rather than changed."
}
