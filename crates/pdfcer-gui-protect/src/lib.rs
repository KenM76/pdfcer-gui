//! Encrypt and Permissions: putting a password on a document, changing what it
//! allows, and taking the protection off. [`job`] decides and writes; [`dialog`]
//! is the window that asks. `pdfcer-gui` owns the window's slot and supplies the
//! save picker as a [`PickSave`].

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

pub(crate) use pdfcer_gui_base::diag;

/// The Encrypt / Permissions window.
pub mod dialog;
/// The engine verbs, their refusals and the atomic write, with no window.
pub mod job;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// The application's save picker: the suggested path and the window title in,
/// the chosen path out. `None` when it was cancelled or the build has none.
pub type PickSave = fn(&Path, &str) -> Option<PathBuf>;
