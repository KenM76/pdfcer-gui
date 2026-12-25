//! The Print window (`print`), the Imposition window it opens, Send to
//! network printer (`netprint`), Printer's marks (`printmarks`), the prepress
//! windows (`prepress`), the Preflight panel (`preflight`) and the verbs
//! their Apply and the panel's Fix run (`prepress::apply`, `preflightfix`)
//! behind the application's edit funnel. `pdfcer-gui` opens them, supplies
//! the funnel and applies what they return; it re-exports each at
//! `dialogs::`, and the panel at `panels::preflight`. See `DESIGNS.md`,
//! Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, units, viewer};
/// This crate's wording, over the shared catalog it extends.
pub mod text;
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod netprint;
pub mod preflight;
pub mod preflightfix;
pub mod prepress;
pub mod print;
pub mod printmarks;
pub mod proof;
