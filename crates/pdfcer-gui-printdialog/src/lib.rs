//! The Print window (`print`), the Imposition window it opens, Send to
//! network printer (`netprint`) and Printer's marks (`printmarks`).
//! `pdfcer-gui` opens them and applies what they return; it re-exports each
//! at `dialogs::`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, units, viewer};
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod netprint;
pub mod print;
pub mod printmarks;
