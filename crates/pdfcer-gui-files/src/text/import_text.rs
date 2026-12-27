//! # `text::import_text` — every word the **Import text as pages** window says
//!
//!
//! > *"also the engine can export PDFs as text. we should have export/import
//! > for that."*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-files/text/import_text.md`.

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Import text as pages"
}

/// The sheet-size chooser's label.
#[must_use]
pub const fn size_label() -> &'static str {
    "Sheet size"
}

/// After every existing page.
#[must_use]
pub const fn at_end() -> &'static str {
    "At the end"
}

/// The commit button.
#[must_use]
pub const fn import() -> &'static str {
    "Import"
}

/// Cancel.
#[must_use]
pub const fn cancel() -> &'static str {
    "Cancel"
}

/// **The label for one Standard-14 face**, as the chooser shows it.
#[must_use]
pub const fn face_name(face: pdfcer_fonts::fontdata::Std14) -> &'static str {
    match face {
        pdfcer_fonts::fontdata::Std14::HelveticaBold => "Helvetica Bold",
        pdfcer_fonts::fontdata::Std14::TimesRoman => "Times Roman",
        pdfcer_fonts::fontdata::Std14::TimesBold => "Times Bold",
        pdfcer_fonts::fontdata::Std14::Courier => "Courier",
        _ => "Helvetica",
    }
}
