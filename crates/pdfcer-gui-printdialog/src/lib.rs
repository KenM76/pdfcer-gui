//! The Print window (`print`), the Imposition window it opens, and Printer's
//! marks (`printmarks`). `pdfcer-gui` opens them and applies what they return;
//! it re-exports both at `dialogs::`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, text, units, viewer};
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod print;
pub mod printmarks;
