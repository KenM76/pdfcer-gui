//! The page windows and the page verbs: [`dialogs`] gathers an operator's
//! choices, [`actions`] applies them to a document through a
//! [`Host`](actions::Host) the application supplies.
//!
//! Depends on `pdfcer-gui-pages`, never the reverse.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, units};

pub mod actions;
pub mod dialogs;
/// Whether a page's crop box hides part of its sheet.
pub mod pagebox;
/// This crate's wording, over the shared catalog it extends.
pub mod text;
