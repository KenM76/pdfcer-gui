//! # `pdfcer-gui-shelldialogs` — the shell's own windows
//!
//! The password prompt, the unsaved-changes question, render
//! diagnostics and the status bar's render notes. Each window queues an
//! `Action` or returns its answer; `pdfcer-gui` owns their slots in
//! `DialogsState` and re-exports them at `dialogs::`.
//!
//! Depends on base, never on `pdfcer-gui`.

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod diagnostics;
pub mod dirty;
pub mod notes;
pub mod password;
pub mod unsaved;
