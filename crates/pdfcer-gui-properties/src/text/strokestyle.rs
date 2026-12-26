//! # `text::strokestyle` — this crate's `strokestyle` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/strokestyle.md`.

pub use pdfcer_gui_base::text::strokestyle::*;

/// The line-width row.
#[must_use]
pub fn width_label() -> String {
    "Width".to_owned()
}

/// The dash row.
#[must_use]
pub fn dash_label() -> String {
    "Style".to_owned()
}

/// The stroking-alpha row of a shape.
#[must_use]
pub fn line_opacity_label() -> String {
    "Line opacity".to_owned()
}

/// The non-stroking-alpha row of a shape.
#[must_use]
pub fn fill_opacity_label() -> String {
    "Fill opacity".to_owned()
}

/// The one opacity row of a picture or a placed drawing.
#[must_use]
pub fn picture_opacity_label() -> String {
    "Picture opacity".to_owned()
}

/// In place of an opacity control over a member whose opacity the file does
/// not state readably.
#[must_use]
pub fn opacity_unknown() -> String {
    "(not readable from this file — left as it is)".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_is_non_empty() {
        for s in [
            heading(),
            width_label(),
            mixed(),
            dash_label(),
            line_opacity_label(),
            fill_opacity_label(),
            picture_opacity_label(),
            text_opacity_label(),
            opacity_unknown(),
            restyled(2),
            restyled_partly(2, 1),
        ] {
            assert!(!s.trim().is_empty());
        }
    }
}
