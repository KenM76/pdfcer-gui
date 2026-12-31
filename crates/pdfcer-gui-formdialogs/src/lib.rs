//! The form windows (`dialogs`: field placement and the XFA preview) and the
//! verbs that change a form field (`actions`), above `pdfcer-gui-forms`, whose
//! model, panel and style band they read. A verb takes a narrow handle and
//! reaches the app's edit funnel through `actions::Host`.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;

pub mod actions;
pub mod dialogs;
/// This crate's wording, over the shared catalog it extends.
pub mod text;
