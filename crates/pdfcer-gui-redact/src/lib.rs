//! The redaction windows: Edit ▸ Apply redactions (`dialogs::redact`) and the
//! census of content drawn outside the page (`dialogs::offpage`).
//! `pdfcer-gui` owns the slots, opens each window and applies the edits it
//! queues; it re-exports each at `dialogs::`. The one thing the windows cannot
//! reach themselves, the save picker, comes in through [`host::Host`].

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, redact, text};

pub mod dialogs;
pub mod host;
