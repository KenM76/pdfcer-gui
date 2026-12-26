//! # `text::scale` — the words the Set-scale dialog shows
//!
//! ## The hardest job in this catalog: explaining what a ratio is *against*
//!
//! A scale is two numbers and a unit nobody names out loud. `1:100` is
//! meaningless without saying *one what*, and the answer for a PDF is
//! **1/72 inch**, which is nobody's intuition and which the operator has never
//! had to think about in any drawing package.
//!
//! So this catalog's job is to make a basis visible without making it the
//! subject. The dialog asks for it as an ordinary control with an ordinary
//! label; the explanation lives in one hint line under the ratio, in the terms
//! a drafter already has — *"1 mm on paper is 100 mm in the world"*.
//!
//! ## Rule 15 applies throughout
//!
//! What this window calibrates is a group of **ce dimensions** — the ones pdfcer
//! authors — and never a **pdf dimension**, which is CAD-exported page content
//! pdfcer reads and must not silently alter. The copy avoids the bare word and
//! says *"the dimensions you draw"*, which is unambiguous without asking the
//! operator to learn a distinction that is ours rather than theirs.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/scale.md`.

use pdfcer_dimension::Unit;

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Set scale"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "Until a scale is set, the dimensions you draw are measured in the page's \
     own units — the size on paper, not the size of the thing drawn. Setting a \
     scale here converts every dimension in this group, including ones you have \
     already placed."
}

/// The ratio row's label.
#[must_use]
pub const fn ratio_label() -> &'static str {
    "Scale"
}

/// What sits between the paper side and the world side.
#[must_use]
pub const fn ratio_separator() -> &'static str {
    "on paper ="
}

/// What follows the world side's unit.
#[must_use]
pub const fn ratio_real_suffix() -> &'static str {
    "in reality"
}

/// What the ratio means, in a drafter's terms.
#[must_use]
pub const fn ratio_hint() -> &'static str {
    "Type the scale as the title block states it, a unit on each side: 1 in on \
     paper = 20 ft in reality. The same unit on both sides is a plain ratio, \
     1 : 100. A unit typed into a box (6 m) is converted to that box's unit."
}

/// **The group picker's label** -- `OPERATOR_REQUESTS.md` O193.
#[must_use]
pub const fn group_label() -> &'static str {
    "Set the scale of"
}

/// The display-unit row's label.
#[must_use]
pub const fn unit_label() -> &'static str {
    "Show dimensions in"
}

/// A unit's name, spelled out.
#[must_use]
pub fn unit_name(unit: Unit) -> &'static str {
    match unit {
        Unit::Millimeter => "Millimetres",
        Unit::Centimeter => "Centimetres",
        Unit::Meter => "Metres",
        Unit::Kilometer => "Kilometres",
        Unit::Inch => "Inches",
        Unit::DecimalFeet => "Feet (decimal)",
        Unit::FeetInches => "Feet and inches",
        Unit::Yard => "Yards",
        Unit::Mile => "Miles",
    }
}

/// The live preview of what the entry back-calculates to.
#[must_use]
pub fn preview(ratio_label: &str, unit: Unit) -> String {
    format!(
        "Dimensions will read in {} at {ratio_label}.",
        unit_name(unit)
    )
}

/// The entry does not describe a scale.
#[must_use]
pub const fn degenerate() -> &'static str {
    "Both sides of the scale have to be more than zero."
}

/// The commit control.
#[must_use]
pub const fn accept() -> &'static str {
    "Set scale"
}

/// The abort control.
#[must_use]
pub const fn cancel() -> &'static str {
    "Cancel"
}

/// What Cancel promises.
#[must_use]
pub const fn cancel_tooltip() -> &'static str {
    "Close without changing the scale. Nothing you have typed here has taken \
     effect yet."
}

// ===========================================================================
// Calibrating by picking two points on the drawing
// ===========================================================================
//

#[cfg(test)]
mod tests {
    use super::*;

    /// The intro discloses that dimensions are currently measuring the paper.
    #[test]
    fn the_intro_says_the_numbers_currently_measure_the_paper() {
        let intro = intro();
        assert!(intro.contains("paper"), "{intro:?}");
        assert!(
            intro.contains("already placed"),
            "the intro does not say existing dimensions change too: {intro:?}"
        );
    }

    /// Every unit has a name, and no two share one.
    #[test]
    fn every_unit_is_named_distinctly() {
        let units = Unit::all();
        for i in 0..units.len() {
            assert!(!unit_name(units[i]).is_empty());
            for j in (i + 1)..units.len() {
                assert_ne!(
                    unit_name(units[i]),
                    unit_name(units[j]),
                    "{:?} and {:?} share a label",
                    units[i],
                    units[j]
                );
            }
        }
    }

    /// The commit button names its act rather than saying OK.
    #[test]
    fn the_commit_button_names_what_it_does() {
        let label = accept();
        assert!(!label.eq_ignore_ascii_case("ok"));
        assert!(label.to_lowercase().contains("scale"));
    }
}
