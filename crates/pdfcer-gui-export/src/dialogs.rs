//! # `dialogs` — the export windows
//!
//! One window per export that has choices: DXF, image, text, tables and
//! Word. Each opens from the document, seeds itself from the remembered
//! export habits in [`pdfcer_gui_prefs::prefs`], and on Export queues one
//! [`pdfcer_gui_base::writeaction::WriteAction`] that `pdfcer-gui` runs
//! through [`crate::ExportDoc`]. `pdfcer-gui` owns their slots and reaches
//! them as `dialogs::export_*`.

pub mod export_dxf;
pub mod export_image;
pub mod export_tables;
pub mod export_text;
pub mod export_word;
pub mod recognised;
