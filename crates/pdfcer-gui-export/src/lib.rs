//! # `pdfcer-gui-export` — what leaves the document
//!
//! Every export reads the open document, unsaved edits included, and writes a
//! different file: DXF, an image per page, plain text, form data, tables and a
//! Word document. None edits the document, so none records an undo entry or
//! bumps an epoch; each declines before the save dialog when it would write
//! nothing, and reports what it wrote, inferred or left out off-canvas (R8b).
//!
//! The windows that gather an export's choices are in [`dialogs`].
//!
//! Each takes an [`ExportDoc`]; `pdfcer-gui` builds one in
//! `app::actions::export` with the save dialog as its [`Host`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-export/lib.md`.

pub mod dialogs;
mod dxf;
/// What the export windows remember between jobs.
pub mod exportremembered;
mod form;
mod host;
mod image;
mod plaintext;
mod region;
mod tables;
/// This crate's wording, over the shared catalog it extends.
pub mod text;
mod word;

pub use dxf::{dxf, page_list};
pub use form::form_data;
pub use host::{ExportDoc, Host, SavePathFn};
pub use image::image;
pub use plaintext::{honesty_notes, text};
pub use region::region_counts;
pub use tables::tables;
pub use word::word;
