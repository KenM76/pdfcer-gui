//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The words the Export-DXF window shows.
pub mod export_dxf;
/// The EMF separation-plates choice and its receipt.
pub mod export_plates;
/// Every word File ▸ Export ▸ Tables… shows, and its receipt.
pub mod export_tables;
/// Every word File ▸ Export ▸ Word document… shows, and its receipt.
pub mod export_word;
