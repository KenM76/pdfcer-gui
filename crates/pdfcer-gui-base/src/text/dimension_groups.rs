//! # `text::dimension_groups` — the words the Manage-groups window shows
//!
//! ## Rule 15, and why this catalog says "the dimensions you draw"
//!
//! A **ce dimension** is one pdfcer authors. A **pdf dimension** is CAD-exported
//! page content pdfcer reads and must not silently alter. The distinction is
//! ours, not the operator's, and it has already sent one investigation down the
//! wrong path — so this catalog does what [`crate::text::scale`] does and avoids
//! the bare word entirely. On screen it is *"the dimensions you draw"*, which is
//! unambiguous without asking a drafter to learn a term that exists for our
//! benefit.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/dimension_groups.md`.

use pdfcer_dimension::{DimStandard, Unit};

/// The heading over the rename and delete controls.
#[must_use]
pub const fn identity_heading() -> &'static str {
    "Rename or remove this group"
}

/// The heading over the scale phrase, the Set-scale button and the unit combo.
#[must_use]
pub const fn scale_heading() -> &'static str {
    "Scale and unit"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "A group is a set of the dimensions you draw that share one scale, one \
     unit, one drafting standard and one set of appearance defaults. Changing \
     any of those redraws every dimension already in the group, on every page."
}

/// How many dimensions are in a group.
#[must_use]
pub fn member_count(n: usize) -> String {
    match n {
        0 => "no dimensions yet".to_owned(),
        1 => "1 dimension".to_owned(),
        _ => format!("{n} dimensions"),
    }
}

/// The short unit tag used inside a phrase, where the full name would read as
/// a label rather than as part of a sentence.
#[must_use]
pub const fn unit_abbrev(unit: Unit) -> &'static str {
    match unit {
        Unit::Millimeter => "mm",
        Unit::Centimeter => "cm",
        Unit::Meter => "m",
        Unit::Kilometer => "km",
        Unit::Inch => "in",
        Unit::DecimalFeet | Unit::FeetInches => "ft",
        Unit::Yard => "yd",
        Unit::Mile => "mi",
    }
}

/// The name of a drafting standard.
#[must_use]
pub const fn standard_name(standard: DimStandard) -> &'static str {
    match standard {
        DimStandard::Ansi => "ANSI / ASME",
        DimStandard::Iso => "ISO",
    }
}

/// The heading over the drafting-standard choice.
#[must_use]
pub const fn standard_heading() -> &'static str {
    "Drafting standard"
}

/// What the drafting standard governs.
#[must_use]
pub const fn standard_hint() -> &'static str {
    "Sets the terminator form, whether the dimension line breaks for its text, \
     and how the extension lines are spaced. pdfcer draws in the style of each \
     standard; it does not certify conformance to either."
}

/// The rename field's label.
#[must_use]
pub const fn rename_label() -> &'static str {
    "Name"
}

/// The button that commits a rename.
#[must_use]
pub const fn rename_button() -> &'static str {
    "Rename"
}

/// The button that removes a group.
#[must_use]
pub const fn delete_button() -> &'static str {
    "Delete group"
}

/// The label on the group's unit control.
#[must_use]
pub const fn unit_label() -> &'static str {
    "Unit"
}

/// The heading over the appearance defaults.
#[must_use]
pub const fn appearance_heading() -> &'static str {
    "Appearance defaults for this group"
}

/// The names of the group-level appearance properties.
#[must_use]
pub const fn prop_text_height() -> &'static str {
    "Text height"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_line_width() -> &'static str {
    "Line width"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_arrow_length() -> &'static str {
    "Arrow length"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_arrow_form() -> &'static str {
    "Arrow form"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_color() -> &'static str {
    "Colour"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_dash() -> &'static str {
    "Line style"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_opacity() -> &'static str {
    "Opacity"
}

/// See [`prop_text_height`].
#[must_use]
pub const fn prop_centre_mark_size() -> &'static str {
    "Centre mark size"
}

#[cfg(test)]
mod tests {}
