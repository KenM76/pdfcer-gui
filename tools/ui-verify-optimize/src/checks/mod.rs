//! The optimize checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// A letter a subset lacks is added from its installed face.
pub mod augment_subset;
pub mod compact_brotli;
pub mod compact_classes;
pub mod compact_closeness;
pub mod compact_compare;
pub mod compact_content;
pub mod compact_fonts;
pub mod compact_pictures;
pub mod compact_profile;
pub mod compact_profile_fonts;
pub mod compact_reach;
pub mod compact_round;
pub mod compact_save;
pub mod compact_target;
pub mod compact_version;
pub mod compact_web;
pub mod embed_bundled;
pub mod embed_fonts;
pub mod shrink_pictures;
pub mod smooth_pictures;
/// A letter an embedded subset outlines but never showed can be typed.
pub mod subset_glyph;
pub mod unembed_fonts;
