//! The Embed fonts and Remove fonts windows and their wording. They read the
//! open document, preview the engine's plan and push one `Action`; the edit
//! itself is `pdfcer_gui_docprops::fontverbs`.

#![forbid(unsafe_code)]

/// The two windows.
pub mod dialogs;
/// Their wording, and the disclosures the font verbs record.
pub mod text;
