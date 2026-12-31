//! The prepress checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod band_cmyk;
pub mod bilevel_pictures;
pub mod blend_space;
pub mod calibrated_cmyk_setting;
pub mod field_text_cmyk;
/// File ▸ Print ▸ Ink Manager: alias and convert spot inks.
pub mod ink_manager;
pub mod link_cmyk;
/// Output Preview says whether the page uses overprint.
pub mod output_preview_press;
pub mod overprint_default;
pub mod pdfx_claim;
pub mod pen_cmyk;
/// The Preflight panel's report and profile files.
pub mod preflight_files;
/// The Preflight panel: run, jump to a finding, fix.
pub mod preflight_panel;
/// File ▸ Print's Fix hairlines, Flatten transparency and Convert colours.
pub mod prepress;
pub mod print_shop;
pub mod spots_flattened;
pub mod widget_bg_cmyk;
