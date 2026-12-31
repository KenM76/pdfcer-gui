//! # pdfcer-gui-print — the spooler adapter
//!
//! Paired with the engine's `pdfcer-print`. Depends on
//! `pdfcer-gui-foundation` and the engine only: `pdfcer-gui-prefs` stores its
//! types, so everything above preferences rebuilds when this crate changes.
//! Geometry and wording are `pdfcer-gui-printlayout`'s.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_foundation::diag;

/// The one module that knows `pdfcer-print` exists.
pub mod printspooler;

/// One sheet of a poster, as a planned page carries it.
pub mod postertile;

/// The names a saved print setting may take.
pub mod presetname;

/// What a network printer's refusals and window say.
pub mod text;
