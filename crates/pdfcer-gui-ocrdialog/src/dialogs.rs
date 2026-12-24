//! # `dialogs` — the scan-repair windows
//!
//! [`deskew`] runs Straighten scans or Enlarge scans, [`ocr`] Recognise text
//! and [`remove_ocr`] Remove OCR text, each over the pages [`page_scope`] picks.

pub mod deskew;
pub mod ocr;
mod ocr_model;
pub mod ocr_models;
mod ocr_phase;
mod ocr_reading;
pub mod page_scope;
pub mod remove_ocr;
