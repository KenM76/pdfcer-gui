//! The export checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// Export to DXF: the file reaches disk, and its contents agree with the
/// counts the shell reported.
pub mod export_dxf;
pub mod export_dxf_options;
pub mod export_dxf_pages;
pub mod export_form_data;
pub mod export_image_emf;
/// File ▸ Export image writes JPEG XL.
pub mod export_image_jxl;
/// File > Export image writes one EMF per separation plate.
pub mod export_image_plates;
pub mod export_image_standard;
pub mod export_keep_text;
pub mod export_remembered;
pub mod export_tables_choices;
pub mod export_tables_scripted;
pub mod export_text;
pub mod export_word_scripted;
pub mod import_text;
