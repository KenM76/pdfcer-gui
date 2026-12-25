//! The ocr checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// A 600 dpi copier scan of a legal page shows its picture.
pub mod copier_scan;
pub mod enlarge_scans;
pub mod evidence_scripted;
pub mod invisible_text_scripted;
pub mod ocr;
pub mod ocr_by_layout;
pub mod ocr_colour_setting;
pub mod ocr_edit_preview;
/// Recognise text's editable output takes the words out of the scan.
pub mod ocr_editable;
pub mod ocr_export_filter;
pub mod ocr_export_scripted;
/// A Settings OCR folder reaching the model drop-down.
pub mod ocr_extra_folder;
pub mod ocr_fetch_models;
pub mod ocr_layer_group;
pub mod ocr_layer_kept;
pub mod ocr_layer_view;
pub mod ocr_layer_wysiwyg;
pub mod ocr_live_search;
pub mod ocr_models_common;
pub mod ocr_models_install;
pub mod ocr_models_manage;
pub mod ocr_models_unwritable;
/// A Tesseract program add-on: listed, run, disclosed, and refused by policy.
pub mod ocr_program_addon;
pub mod ocr_progress;
pub mod ocr_reading_order;
pub mod ocr_scripted;
/// A Select click on recognised text takes its whole block.
pub mod ocr_select_block;
pub mod ocr_text_select;
/// A recognised line on a turned page previews upright while edited.
pub mod ocr_turned_edit;
pub mod ocr_turned_page;
pub mod ocr_upscale;
pub mod ocr_word_lists;
pub mod recognised_paragraph;
pub mod remove_ocr;
/// Remove OCR text takes only the pages chosen.
pub mod remove_ocr_pages;
/// The Straighten scans storage choice reaches the saved file.
pub mod straighten_codec;
/// Straighten scans turns the tilted pages and leaves the rest.
pub mod straighten_confidence;
pub mod straighten_scans;
