//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The words the Export-DXF window shows.
pub mod export_dxf;
/// This crate's share of the `export_form` wording.
pub mod export_form;
/// This crate's share of the `export_image` wording.
pub mod export_image;
pub mod export_keeptext;
/// The EMF separation-plates choice and its receipt.
pub mod export_plates;
/// Every word File ▸ Export ▸ Tables… shows, and its receipt.
pub mod export_tables;
/// This crate's share of the `export_text` wording.
pub mod export_text;
/// Every word File ▸ Export ▸ Word document… shows, and its receipt.
pub mod export_word;
