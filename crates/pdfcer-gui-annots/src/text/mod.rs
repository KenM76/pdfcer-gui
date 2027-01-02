//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// Markup ▸ Attach file: a file stored in the PDF behind a marker on a page.
pub mod attachannot;
/// What making a markup part of the page says.
pub mod bakeappear;

/// Every word the review-status control says.
pub mod reviewstate;

/// What the edit verbs disclose about a markup.
pub mod markup;

/// This crate's `textannot` wording, over the shared catalog's.
pub mod textannot;

/// This crate's `flattenannot` wording, over the shared catalog's.
pub mod flattenannot;

/// This crate's `stamps` wording, over the shared catalog's.
pub mod stamps;

/// This crate's `rotating` wording, over the shared catalog's.
pub mod rotating;

/// This crate's `annotpopup` wording, over the shared catalog's.
pub mod annotpopup;

/// This crate's `linkedit` wording, over the shared catalog's.
pub mod linkedit;

/// This crate's `screenannot` wording, over the shared catalog's.
pub mod screenannot;

/// This crate's `soundannot` wording, over the shared catalog's.
pub mod soundannot;

/// What restyling a stamp or text note discloses afterwards.
pub mod textannotstyle;
