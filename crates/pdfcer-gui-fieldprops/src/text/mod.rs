//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The words for a form field's format, validate and calculate scripts.
pub mod fieldscripts;

/// The words for putting a radio button into a group: the paste
/// confirmation and the Properties row.
pub mod radiogroup;

/// This crate's `formfield` wording, over the shared catalog's.
pub mod formfield;

/// This crate's panel wording, over the shared panel catalog.
pub mod panels;
