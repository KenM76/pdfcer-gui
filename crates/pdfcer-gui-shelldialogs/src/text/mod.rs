//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// This crate's share of the `diagnostics` wording.
pub mod diagnostics;
/// This crate's share of the `security` wording.
pub mod security;
/// This crate's share of the `status` wording.
pub mod status;
/// The words of the question `file.close` had been promising to ask since it
/// shipped, and did not.
pub mod unsaved;
