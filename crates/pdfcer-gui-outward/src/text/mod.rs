//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;
/// This crate's share of the `acrobat` wording.
pub mod acrobat;
/// This crate's share of the `outward` wording.
pub mod outward;

/// The sentence a document that reaches outside itself earns — a submit
/// button, a launch action, a script that runs on open. Its header carries the
/// two opposite ways to word it wrongly.
pub mod reachout;
