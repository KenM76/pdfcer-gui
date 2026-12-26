//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// This crate's share of the `compact` wording.
pub mod compact;
/// The compact window's per-kind picture settings.
pub mod compact_classes;
pub mod compact_compare;
/// This crate's share of the `compact_images` wording.
pub mod compact_images;
/// The compact window's settings files.
pub mod compact_profile;
/// The compact window's Brotli switch.
pub mod compact_streams;
/// The compact window's starting point and size target.
pub mod compact_target;
/// This crate's share of the `compact_version` wording.
pub mod compact_version;
/// This crate's share of the `embed` wording.
pub mod embed;
/// This crate's share of the `unembed` wording.
pub mod unembed;
