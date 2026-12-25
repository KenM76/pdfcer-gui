//! The file-optimisation windows: Save a compacted copy (`dialogs::compact`
//! and the rows it is built from) and Format ▸ Make pictures smaller
//! (`dialogs::shrink_images`). `pdfcer-gui` owns their slots, opens them and
//! applies the actions they queue; it re-exports each at `dialogs::`. The
//! scripted answers to the settings-file picker arrive through
//! [`host::Host`]. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod dialogs;
pub mod host;
