//! Sentences this crate owns beyond the shared catalog in `pdfcer_gui_base::text`.

/// Reason: `/Differences` names a glyph outside the standard Latin set.
#[must_use]
pub const fn font_reason_unknown_nonstandard_glyph_names() -> &'static str {
    "This font names glyphs outside the standard Latin set, which only its embedded program is known to contain. A substitute font might draw those characters wrongly or not at all, so pdfcer keeps the program."
}

/// Reason: `/Differences` is present but not codes followed by glyph names.
#[must_use]
pub const fn font_reason_unknown_malformed_differences() -> &'static str {
    "This font's character table is malformed, so which character each code draws is a guess. A substitute font would draw the guess, so pdfcer keeps the program."
}

/// This crate's share of the `anomalies` wording.
pub mod anomalies;
/// The keyless-open and keyless-save notes.
pub mod keyless;
/// This crate's share of the `metadata` wording.
pub mod metadata;
/// This crate's panel wording.
pub mod panels;
/// This crate's share of the `purge_passwords` wording.
pub mod purge_passwords;
/// This crate's share of the `securitynotes` wording.
pub mod securitynotes;
/// This crate's share of the `stamps` wording.
pub mod stamps;
/// This crate's share of the `structure` wording.
pub mod structure;
