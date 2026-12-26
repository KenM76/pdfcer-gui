//! # `text::tool` — this crate's `tool` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/text/tool.md`.

pub use pdfcer_gui_base::text::tool::*;

/// The heading over the measure tools' own settings in Tool options.
#[must_use]
pub const fn measure_heading() -> &'static str {
    "Dimension"
}

/// The label over the linear tool's direction choice.
#[must_use]
pub const fn measure_direction_label() -> &'static str {
    "Direction"
}

/// One direction a linear dimension can measure along.
#[must_use]
pub const fn measure_direction_name(c: pdfcer_core::vector::AxisConstraint) -> &'static str {
    use pdfcer_core::vector::AxisConstraint as A;
    match c {
        A::Aligned => "Aligned",
        A::Horizontal => "Horizontal",
        A::Vertical => "Vertical",
    }
}

/// What the direction choice does.
#[must_use]
pub const fn measure_direction_hint() -> &'static str {
    "Horizontal and Vertical measure only the run across or the rise between \
     the two points; Aligned measures straight between them."
}

/// The label over the group the next dimension will join.
#[must_use]
pub const fn draw_into_label() -> &'static str {
    "Drawing into"
}

/// The button that opens the panel which owns the group picker.
#[must_use]
pub const fn manage_groups_button() -> &'static str {
    "Groups…"
}
