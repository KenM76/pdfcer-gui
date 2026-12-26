//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The words for a form field's format, validate and calculate scripts.
pub mod fieldscripts;
/// The words for putting a radio button into a group: the paste
/// confirmation and the Properties row.
pub mod radiogroup;

/// This crate's panel wording, over the shared panel catalog.
pub mod panels;

/// This crate's `tool` wording, over the shared catalog's.
pub mod tool;

/// This crate's `strokestyle` wording, over the shared catalog's.
pub mod strokestyle;

/// This crate's `paint` wording, over the shared catalog's.
pub mod paint;

/// This crate's `linkedit` wording, over the shared catalog's.
pub mod linkedit;

/// This crate's `markup` wording, over the shared catalog's.
pub mod markup;

/// This crate's `textannot` wording, over the shared catalog's.
pub mod textannot;

/// This crate's `formfield` wording, over the shared catalog's.
pub mod formfield;

/// This crate's `dimension_groups` wording, over the shared catalog's.
pub mod dimension_groups;
