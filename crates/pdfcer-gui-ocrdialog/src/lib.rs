//! The OCR windows: Recognise text (`dialogs::ocr`), Remove OCR text
//! (`dialogs::remove_ocr`) and Manage OCR models (`dialogs::ocr_models`), and
//! the verbs that write and remove OCR layers ([`ocrlayers`]) behind the
//! application's edit funnel. `pdfcer-gui` owns the slots, opens the windows
//! and supplies the funnel. The word-list picker comes in through
//! [`host::Host`].

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, ocr, ocrwidgets};
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod dialogs;
pub use pdfcer_gui_funnel as funnel;
pub mod host;
pub mod ocrlayers;
