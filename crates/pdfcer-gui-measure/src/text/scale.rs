//! # `text::scale` — this crate's `scale` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/text/scale.md`.

pub use pdfcer_gui_base::text::scale::*;

use pdfcer_dimension::FractionMode;

/// Why the ratio path is what a cold-opened dialog offers.
#[must_use]
pub const fn ratio_only_note() -> &'static str {
    "With no line drawn yet, the scale is given as a ratio. To set it by pointing at a dimension the drawing already states, measure it first."
}

/// **The current-scale line** -- `OPERATOR_REQUESTS.md` O192.
#[must_use]
pub fn current_scale(phrase: &str) -> String {
    format!("Currently: {phrase}")
}

/// The fraction row's label.
#[must_use]
pub const fn fraction_label() -> &'static str {
    "Number style"
}

/// A number style's name, including the *"use the unit's own default"* state.
#[must_use]
pub fn fraction_name(fraction: Option<FractionMode>) -> &'static str {
    match fraction {
        None => "Whatever suits the unit",
        Some(FractionMode::Decimal { places: 0 }) => "Whole numbers",
        Some(FractionMode::Decimal { places: 1 }) => "One decimal place",
        Some(FractionMode::Decimal { places: 2 }) => "Two decimal places",
        Some(FractionMode::Decimal { places: 3 }) => "Three decimal places",
        Some(FractionMode::Decimal { .. }) => "Decimal",
        Some(FractionMode::Fraction { denominator: 8, .. }) => "Eighths (1/8)",
        Some(FractionMode::Fraction {
            denominator: 16, ..
        }) => "Sixteenths (1/16)",
        Some(FractionMode::Fraction {
            denominator: 32, ..
        }) => "Thirty-seconds (1/32)",
        Some(FractionMode::Fraction { .. }) => "Fractions",
    }
}

/// A length the parser could not read.
#[must_use]
pub fn parse_failed(detail: &str) -> String {
    format!("pdfcer could not read that length: {detail}")
}

/// Why the commit control is greyed.
#[must_use]
pub const fn accept_disabled_tooltip() -> &'static str {
    "Enter a scale with both sides above zero first."
}

/// The button that starts the two-point pick.
#[must_use]
pub const fn calibrate_button() -> &'static str {
    "Measure it on the drawing..."
}

/// What the button will do, on hover.
#[must_use]
pub const fn calibrate_tooltip() -> &'static str {
    "Close this window and click two points on the page. pdfcer measures the distance between them, then asks what that distance is on the real thing."
}

/// Why the button is worth pressing, under it.
#[must_use]
pub const fn calibrate_note() -> &'static str {
    "Easier than a ratio if the drawing already states a dimension: point at it, type what it says, and pdfcer works the scale out."
}

/// What pdfcer measured, once the two points are picked.
#[must_use]
pub fn calibrated_note(measured_pt: f64) -> String {
    format!(
        "You picked a line {measured_pt:.2} points long on the page. What is that distance on the real thing?"
    )
}

/// The real-length field's label.
#[must_use]
pub const fn real_length_label() -> &'static str {
    "That distance is"
}

/// The real-length field's placeholder.
///
/// An example rather than a unit name, because the grammar accepts several
/// shapes and the fastest way to say so is to show one that is not obvious.
#[must_use]
pub const fn real_length_hint() -> &'static str {
    "e.g. 4'-7 1/2\" or 2500mm"
}

/// What the field accepts, under it.
#[must_use]
pub const fn real_length_hint_long() -> &'static str {
    "Feet and inches, fractions, or a plain number with a unit. Leave the unit off and pdfcer uses the one selected below."
}

/// A length pdfcer could not read.
///
/// Quotes the engine's own message rather than replacing it: the parser knows
/// which character it stopped at and this module does not.
#[must_use]
pub fn length_parse_error(engine_message: &str) -> String {
    format!("pdfcer could not read that length: {engine_message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default number style reads as a choice, not as an absence.
    #[test]
    fn the_default_number_style_is_worded_as_a_choice() {
        let name = fraction_name(None);
        assert!(!name.is_empty());
        assert!(
            !name.eq_ignore_ascii_case("default") && !name.eq_ignore_ascii_case("none"),
            "the default number style reads as an absence: {name:?}"
        );
    }

    /// The fraction entries write the fraction the way a drawing does.
    #[test]
    fn the_fraction_styles_show_the_fraction() {
        for (denominator, needle) in [(8_u32, "1/8"), (16, "1/16"), (32, "1/32")] {
            let name = fraction_name(Some(FractionMode::Fraction {
                denominator,
                reduce: false,
            }));
            assert!(name.contains(needle), "{name:?} does not show {needle}");
        }
    }
}
