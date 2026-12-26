//! # `text::panels` — this crate's panel wording, over the shared panel catalog.

pub use pdfcer_gui_base::text::panels::*;

/// **A choice field's `/Opt` list**, and the three `/Ff` flags Acrobat groups
/// with it. Its own module under R2 and on the seam the code takes; the header
/// argues the Shown/Sent vocabulary.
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

/// The selected annotation's show, print and lock switches.
pub mod annotflags;

pub mod textannotstyle;
