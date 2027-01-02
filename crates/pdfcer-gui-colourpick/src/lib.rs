//! # `pdfcer-gui-colourpick` — the controls that choose a document colour
//!
//! [`colourpick`] is the picker every colour in a document is chosen with,
//! [`swatch`] the form-box control over one `/MK` key, and [`mkcolour`] the
//! labelled row that reads that key. The colour itself is
//! `pdfcer_gui_base::ink::Ink`, so code that only holds a colour needs no
//! picker.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-colourpick/lib.md`.

#![forbid(unsafe_code)]

/// A document colour in Grey, RGB or CMYK, with its opacity.
pub mod colourpick;
/// One labelled `/MK` colour row, for the placement dialog and the panes.
pub mod mkcolour;
/// The swatch over one `/MK` colour key.
pub mod swatch;
/// This crate's wording.
pub mod text;
