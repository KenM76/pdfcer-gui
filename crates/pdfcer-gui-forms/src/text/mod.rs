//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The Form preview window's Reading choices.
pub mod xfachoices;

/// This crate's `forms` wording, over the shared catalog's.
pub mod forms;

/// This crate's `formfield` wording, over the shared catalog's.
pub mod formfield;

/// This crate's `buttonaction` wording, over the shared catalog's.
pub mod buttonaction;

/// This crate's `formlook` wording, over the shared catalog's.
pub mod formlook;

/// This crate's `arrange` wording, over the shared catalog's.
pub mod arrange;

/// This crate's `xfapreview` wording, over the shared catalog's.
pub mod xfapreview;

/// This crate's `fieldclip` wording, over the shared catalog's.
pub mod fieldclip;

/// The markup wording this crate reads, from the crate that owns it.
pub mod markup;
