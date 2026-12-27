//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// Every word File ▸ Enlarge scans says that Straighten does not. Consumed by
/// `pdfcer_gui::dialogs::deskew`.
pub mod enlarge;

/// Every word File ▸ Straighten scans says. Consumed by
/// `pdfcer_gui::dialogs::deskew`.
pub mod deskew;
