//! The Print window (`print`), the Imposition window it opens, Printer's
//! marks (`printmarks`) and the prepress windows (`prepress`). `pdfcer-gui`
//! opens them and applies what they return; it re-exports each at `dialogs::`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, text, units, viewer};
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod prepress;
pub mod print;
pub mod printmarks;
