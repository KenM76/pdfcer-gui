//! # `app::files::seams` — the environment variables that answer a picker
//!
//! Set, a variable answers its picker without a dialog: a path is the
//! answer, an empty value is a cancel. See [`super::seeded`].

/// The seam that answers the **image** picker.
pub const DIAG_IMAGE_PATH: &str = "PDFCER_DIAG_IMAGE_PATH"; // ui-text-exempt: an environment variable name, never displayed

pub const DIAG_OPEN_PATH: &str = "PDFCER_DIAG_OPEN_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// Answers ONE press of Open with every `;`-separated path at once — the
/// operator's Shift/Ctrl multi-selection in the native dialog.
pub const DIAG_OPEN_PATHS: &str = "PDFCER_DIAG_OPEN_PATHS"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **attach a file** picker.
/// Answers [`pick_font_file`] without a dialog, for `ui-verify`.
pub const DIAG_FONT_FILE_PATH: &str = "PDFCER_DIAG_FONT_FILE_PATH"; // ui-text-exempt: an environment variable name, never displayed

pub const DIAG_ATTACH_PATH: &str = "PDFCER_DIAG_ATTACH_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **attach a sound** picker.
pub const DIAG_SOUND_PATH: &str = "PDFCER_DIAG_SOUND_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **place a media clip** picker.
pub const DIAG_MEDIA_PATH: &str = "PDFCER_DIAG_MEDIA_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **3D model to insert** picker.
pub const DIAG_MODEL_PATH: &str = "PDFCER_DIAG_MODEL_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **save a 3D model as a mesh** dialog.
pub const DIAG_MESH_SAVE_PATH: &str = "PDFCER_DIAG_MESH_SAVE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// Answers [`pick_picture_target`] in driven runs.
pub const DIAG_PICTURE_SAVE_PATH: &str = "PDFCER_DIAG_PICTURE_SAVE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The seam that answers the **save an attachment out** dialog.
pub const DIAG_ATTACHMENT_SAVE_PATH: &str = "PDFCER_DIAG_ATTACHMENT_SAVE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_form_data_source`].
pub const DIAG_FORM_DATA_PATH: &str = "PDFCER_DIAG_FORM_DATA_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The text file `file.import_text` reads, for a driven check.
pub const DIAG_TEXT_IMPORT_PATH: &str = "PDFCER_DIAG_TEXT_IMPORT_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_font_folder`].
pub const DIAG_FONT_FOLDER_PATH: &str = "PDFCER_DIAG_FONT_FOLDER"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_ocr_folder`].
pub const DIAG_OCR_FOLDER_PATH: &str = "PDFCER_DIAG_OCR_FOLDER"; // ui-text-exempt: an environment variable name, never displayed

/// Answers Manage OCR models' Install from file… picker when set.
pub const DIAG_OCR_ADDON_ZIP: &str = "PDFCER_DIAG_OCR_ADDON_ZIP"; // ui-text-exempt: an environment variable name, never displayed

/// Answers Manage OCR models' Install from folder… picker when set.
pub const DIAG_OCR_ADDON_FOLDER: &str = "PDFCER_DIAG_OCR_ADDON_FOLDER"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_split_folder`].
pub const DIAG_SPLIT_FOLDER_PATH: &str = "PDFCER_DIAG_SPLIT_FOLDER"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_acrobat`] — `OPERATOR_REQUESTS.md` O122.
pub const DIAG_ACROBAT_PATH: &str = "PDFCER_DIAG_ACROBAT_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The harness seam for [`pick_trust_store`] — the signature-trust work,
/// 2026-09-05.
pub const DIAG_TRUST_STORE_PATH: &str = "PDFCER_DIAG_TRUST_STORE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// The environment variable that answers the **save** dialog instead of
/// opening it.
pub const DIAG_SAVE_PATH: &str = "PDFCER_DIAG_SAVE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// **The seam for the MULTI-file picker** — `OPERATOR_REQUESTS.md` O68.
pub const DIAG_MERGE_SOURCES: &str = "PDFCER_DIAG_MERGE_SOURCES"; // ui-text-exempt: an environment variable name, never displayed

/// The multi-file picker seam for Tools ▸ Batch ▸ Bates numbering…, `;`-separated.
pub const DIAG_BATES_SOURCES: &str = "PDFCER_DIAG_BATES_SOURCES"; // ui-text-exempt: an environment variable name, never displayed

/// The multi-file picker seam for Tools ▸ Batch ▸ Batch print…, `;`-separated.
pub const DIAG_BATCH_PRINT_SOURCES: &str = "PDFCER_DIAG_BATCH_PRINT_SOURCES"; // ui-text-exempt: an environment variable name, never displayed

/// The folder picker seam for the Bates batch's copies.
pub const DIAG_BATES_FOLDER: &str = "PDFCER_DIAG_BATES_FOLDER"; // ui-text-exempt: an environment variable name, never displayed

/// The seam for [`pick_compare_source`].
pub const DIAG_COMPARE_PATH: &str = "PDFCER_DIAG_COMPARE_PATH"; // ui-text-exempt: an environment variable name, never displayed
