//! File ▸ Straighten scans and File ▸ Enlarge scans: the window ([`dialog`]),
//! the verb it queues one page at a time ([`run`]), behind the application's
//! edit funnel, and the log through which each turn reports back ([`runlog`]).
//! `pdfcer-gui` owns the window's slot and supplies the funnel.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-deskew/lib.md`.

#![forbid(unsafe_code)]

pub mod dialog;
pub mod run;
pub mod runlog;
/// This crate's wording.
pub mod text;
