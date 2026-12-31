//! # `text::new_document` — this crate's share of the `new_document` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/text/new_document.md`.

pub use pdfcer_gui_files::text::new_document::*;

/// Heading over the size list.
#[must_use]
pub const fn size_heading() -> &'static str {
    "Page size"
}

/// The entry that opens the two width/height fields.
#[must_use]
pub const fn size_custom() -> &'static str {
    "Custom…"
}

/// Label for the custom height field.
#[must_use]
pub const fn custom_height() -> &'static str {
    "Height"
}

/// Why a custom size is being refused, shown in place of [`sheet_summary`].
#[must_use]
pub fn custom_refused(min_mm: i64, max_mm: i64) -> String {
    format!("Each side must be between {min_mm} and {max_mm} mm. Nothing is made until both are.")
}

/// Hover text for [`create`], stating the consequence.
#[must_use]
pub const fn create_tooltip() -> &'static str {
    "Makes the document and replaces what is open."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The refusal names the ceiling.
    #[test]
    fn the_custom_refusal_states_the_limits() {
        let message = custom_refused(1, 5080);
        assert!(message.contains("5080"), "no upper limit in {message}");
        assert!(message.contains('1'), "no lower limit in {message}");
    }
}
