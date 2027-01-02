//! # `text::panels` — this crate's panel wording, over the shared panel catalog.

pub use pdfcer_gui_base::text::panels::*;

/// A choice field's `/Opt` list and the three `/Ff` flags that describe it.
pub mod choiceopts;

/// A text field's scrolling, spell-check and file-select flags, and every
/// field's export name.
pub mod fieldextras;

/// The delete buttons for several selected form fields.
pub mod fielddelete;

/// Tilting a form field's box, and its opacity.
pub mod widgetturn;

/// A push button's picture and where its caption sits beside it.
pub mod buttonicon;

/// The rows for one box of a form field.
pub mod fieldbox;

/// The form-field section's facts, flags and text rows.
pub mod formfield;
