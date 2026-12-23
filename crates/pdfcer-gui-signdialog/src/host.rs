//! # `host` — what a signature window asks the application for
//!
//! The file pickers, their scripted answers and the canvas's grip painter live
//! in `pdfcer-gui`, above this crate. [`Host`] carries them as function
//! pointers; `pdfcer-gui` names it once and hands it to the Sign and *Sign
//! here* windows when they open.

use std::path::{Path, PathBuf};

use egui::{Painter, Rect, Visuals};
use pdfcer_gui_base::handles::GripSet;

/// The application's answers to a signature window.
#[derive(Clone, Copy)]
pub struct Host {
    /// Whether a scripted answer is waiting for `Seam`'s picker, which a
    /// window takes as a press of its Browse control.
    pub answered: fn(Seam) -> bool,
    /// Ask the operator for a path; `None` when the picker was dismissed or
    /// this build cannot open one.
    pub pick: fn(Pick<'_>) -> Option<PathBuf>,
    /// Paint the canvas's grips around a screen-space box.
    pub draw_grips: fn(&Painter, &Visuals, Rect, GripSet),
}

/// A picker a driven check can answer without a dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seam {
    #[cfg(feature = "signing")]
    /// The digital ID the Sign window opens.
    Certificate,
    /// The picture a signature is drawn with.
    Image,
}

/// What a signature window asks the file system for.
#[derive(Clone, Copy, Debug)]
pub enum Pick<'a> {
    #[cfg(feature = "signing")]
    /// The digital ID (`.pfx`/`.p12`) to sign with.
    Certificate,
    /// A picture, under the picker title `title`.
    Image { title: &'a str },
    /// Where the signed copy is written, suggesting `suggested`.
    SaveCopy { suggested: &'a Path, title: &'a str },
    #[cfg(feature = "signing")]
    /// Where a newly created digital ID is written.
    NewDigitalId { suggested: &'a Path },
    #[cfg(feature = "signing")]
    /// Where the shareable certificate of a digital ID is written.
    SharedCertificate { suggested: &'a Path },
}

/// A host that answers nothing and paints nothing, for headless tests.
#[cfg(test)]
pub(crate) const INERT: Host = Host {
    answered: |_| false,
    pick: |_| None,
    draw_grips: |_, _, _, _| {},
};
