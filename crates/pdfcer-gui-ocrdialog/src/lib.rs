//! The scan windows: File ▸ Straighten scans and File ▸ Enlarge scans
//! (`dialogs::deskew`), Recognise text (`dialogs::ocr`) and Remove OCR text
//! (`dialogs::remove_ocr`), the page-scope radios they share
//! (`dialogs::page_scope`), and the log through which the
//! verbs report each turn to the window ([`runlog`]), and the verbs that
//! straighten and enlarge scans ([`deskew`]) and write and remove OCR layers
//! ([`ocrlayers`]) behind the application's edit funnel ([`funnel`]). `pdfcer-gui` owns the slots, opens the windows
//! and supplies the funnel; it re-exports each at `dialogs::`. The word-list picker comes in through
//! [`host::Host`]. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, ocr, ocrwidgets};
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod deskew;
pub mod dialogs;
pub use pdfcer_gui_funnel as funnel;
pub mod host;
pub mod ocrlayers;
pub mod runlog;
