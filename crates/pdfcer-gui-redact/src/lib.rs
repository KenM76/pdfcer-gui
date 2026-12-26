//! The redaction windows: Edit ▸ Apply redactions (`dialogs::redact`) and the
//! census of content drawn outside the page (`dialogs::offpage`).
//! `pdfcer-gui` owns the slots, opens each window and applies the edits it
//! queues; it re-exports each at `dialogs::`. The one thing the windows cannot
//! reach themselves, the save picker, comes in through [`host::Host`].
//! The Redact panel (`panel`) and the redaction verbs (`actions`) live here
//! too; the verbs reach the edit funnel through [`actions::Host`].

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, redact, viewer};
/// Where the redacted document goes.
pub mod redactdestination;
/// What a redaction looks like once applied: its fill and caption.
pub mod redactlook;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod actions;
pub mod dialogs;
pub mod host;
pub mod panel;
