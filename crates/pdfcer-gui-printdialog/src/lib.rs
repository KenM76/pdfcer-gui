//! The Print window (`print`), the Imposition window it opens, Printer's
//! marks (`printmarks`), the prepress windows (`prepress`) and the verbs
//! their Apply and the Preflight panel's Fix run (`prepress::apply`,
//! `preflightfix`) behind the application's edit funnel. `pdfcer-gui` opens
//! them, supplies the funnel and applies what they return; it re-exports each
//! at `dialogs::`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, text, units, viewer};
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod preflightfix;
pub mod prepress;
pub mod print;
pub mod printmarks;
