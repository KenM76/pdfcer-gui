//! The scan windows: File ▸ Straighten scans and File ▸ Enlarge scans
//! (`dialogs::deskew`), Recognise text (`dialogs::ocr`) and Remove OCR text
//! (`dialogs::remove_ocr`), the page-scope radios they share
//! (`dialogs::page_scope`), and the log through which `pdfcer-gui`'s
//! interpreter reports each turn to the window ([`runlog`]). `pdfcer-gui`
//! owns the slots, opens the windows and applies the edits they queue; it
//! re-exports each at `dialogs::`. The word-list picker comes in through
//! [`host::Host`]. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, ocr, ocrwidgets, text};

pub mod dialogs;
pub mod host;
pub mod runlog;
