//! # `text::dimension_groups` — this crate's `dimension_groups` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/dimension_groups.md`.

pub use pdfcer_gui_base::text::dimension_groups::*;

use pdfcer_dimension::ArrowForm;

/// The name of an arrowhead form.
#[must_use]
pub const fn arrow_form_name(form: ArrowForm) -> &'static str {
    match form {
        ArrowForm::Filled => "Filled triangle",
        ArrowForm::Open => "Open V",
        ArrowForm::Slash => "Slash",
        ArrowForm::Dot => "Dot",
        ArrowForm::None => "None",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_dimension::Unit;

    /// Every unit and every arrow form has a name; none falls through to a
    /// debug rendering.
    #[test]
    fn every_engine_variant_is_named_in_english() {
        for unit in Unit::all().iter().copied() {
            let abbrev = unit_abbrev(unit);
            assert!(!abbrev.is_empty(), "{unit:?} has no abbreviation");
            assert!(
                !abbrev.contains(char::is_uppercase),
                "{unit:?}'s abbreviation reads as a symbol, not a proper noun"
            );
        }
        for form in [
            ArrowForm::Filled,
            ArrowForm::Open,
            ArrowForm::Slash,
            ArrowForm::Dot,
            ArrowForm::None,
        ] {
            assert!(!arrow_form_name(form).is_empty(), "{form:?} has no name");
        }
    }
}
