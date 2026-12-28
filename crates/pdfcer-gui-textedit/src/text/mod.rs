//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// Every ribbon command's label and tooltip.
pub mod commands;
/// What a text edit says when some of its characters were set in another face.
pub mod reface;
/// The notice naming every key a run's font refused.
pub mod refusedkeys;
/// This crate's share of the `replace` wording.
pub mod replace;
/// This crate's share of the `status` wording.
pub mod status;
/// This crate's share of the `textedit` wording.
pub mod textedit;
pub mod workaround;

pub mod draftnote;
pub mod find;
/// Why a text edit's live preview is in a stand-in font, for the status bar.
pub mod previewfallback;
