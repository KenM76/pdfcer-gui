//! The print checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod graphics_pressure;
pub mod netprint_scripted;
/// A stand-in preview is the text's size, and the status bar says why.
pub mod preview_fallback;
pub mod preview_popout;
pub mod preview_width;
pub mod print_auto_paper;
/// Batch print sends each picked file as its own job.
pub mod print_batch;
pub mod print_clip_claim;
/// Print in grey or black only.
pub mod print_colour;
pub mod print_dialog;
/// Send the PDF itself reaching a printer that reads PDF.
pub mod print_direct;
/// Send the PDF itself handing a printer sheets the engine composed.
pub mod print_direct_compose;
pub mod print_dismissal;
/// Hard edges on printed sheets at print resolution, and Edge smoothing.
pub mod print_edges;
/// Print through an ICC printer profile, or proof a press.
pub mod print_icc;
/// Several pages per sheet, and booklets.
pub mod print_impose;
/// Several booklets per printed sheet: bands, cut marks, sides, steps.
pub mod print_impose_bands;
/// Imposition… saves the laid-out sheets as a new PDF.
pub mod print_impose_save;
/// An oversized printed sheet composites in ink, in row bands.
pub mod print_ink;
pub mod print_layout;
pub mod print_paper;
pub mod print_position;
/// Operator request O238: poster printing.
pub mod print_poster;
pub mod print_presets;
pub mod print_preview_detail;
pub mod print_preview_fit;
pub mod print_preview_plates;
pub mod print_preview_plates_answer;
/// Print obeys paper's annotation flags and the file's Print layer usage.
pub mod print_preview_rule;
pub mod print_remembered;
/// Plain pages go as vector graphics; Print as image sends pictures.
pub mod print_route;
/// A print-only header or footer reaches the printed copy.
pub mod print_running;
pub mod print_saved_presets;
/// Colour ▸ Separations printing one sheet per ink.
pub mod print_separations;
pub mod print_service;
pub mod print_slow_printer;
/// Text as text sends characters in the document's own fonts.
pub mod print_text;
pub mod print_user_unit;
