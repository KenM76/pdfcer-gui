//! The scan-repair windows: File ▸ Straighten scans and File ▸ Enlarge scans
//! (`dialogs::deskew`), the page-scope radios Recognise text shares
//! (`dialogs::page_scope`), and the log through which `pdfcer-gui`'s
//! interpreter reports each turn to the window ([`runlog`]). `pdfcer-gui`
//! owns the slots, opens the window and applies the steps it queues; it
//! re-exports each at `dialogs::`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, ocrwidgets, text};

pub mod dialogs;
pub mod runlog;
