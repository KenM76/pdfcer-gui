//! # `dialogs` — the file-optimisation windows
//!
//! Save a compacted copy ([`compact`]) is built from the picture rows
//! ([`compact_images`], [`compact_classes`]), the starting point and size
//! target ([`compact_target`]), the Brotli switch ([`compact_streams`]), the
//! version list ([`compact_version`]), the settings files
//! ([`compact_profile`]), the per-picture comparison ([`compact_compare`]) and
//! the recompression job ([`recompress`]). [`shrink_images`] reuses the
//! picture rows on a selection. [`embed`] and [`unembed`] put font programs
//! into a document and take them out.

pub mod compact;
pub mod compact_classes;
pub mod compact_compare;
pub mod compact_images;
pub mod compact_profile;
pub mod compact_streams;
pub mod compact_target;
pub mod compact_version;
pub mod embed;
pub mod recompress;
pub mod shrink_images;
pub mod unembed;
