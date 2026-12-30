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
pub const fn measure_direction_name(c: pdfcer_vector::AxisConstraint) -> &'static str {
    use pdfcer_vector::AxisConstraint as A;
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

/// The operator-facing name for where a picked point came from.
#[must_use]
pub const fn measure_point_origin(origin: crate::measure::pick::PickOrigin) -> &'static str {
    use pdfcer_vector::snap::SnapKind;

    use crate::measure::pick::PickOrigin;
    match origin {
        PickOrigin::Free => "Free position",
        PickOrigin::Snapped(kind) => match kind {
            SnapKind::Node => "Node",
            SnapKind::Endpoint => "Endpoint",
            SnapKind::Center => "Centre",
            SnapKind::Quadrant => "Quadrant",
            SnapKind::Tangent => "Tangent",
            SnapKind::Midpoint => "Midpoint",
            SnapKind::Intersection => "Intersection",
            SnapKind::SegmentCenterline => "On a line",
            SnapKind::DerivedCenterline => "Centreline",
            SnapKind::RimNearest => "On a circle",
            SnapKind::Axis => "Axis",
        },
    }
}

/// One measure kind's instruction, before any pick.
#[must_use]
pub const fn measure_instruction(kind: crate::measure::MeasureKind) -> &'static str {
    use crate::measure::MeasureKind;

    match kind {
        MeasureKind::Linear => {
            "Click the first point, then the second, then where the \
                                dimension line should sit."
        }
        MeasureKind::Circular => "Click three or more points around the arc, then finish it.",
        // All three endings, in one sentence, in the order an operator meets
        // them. A tool with three ways to stop needs to say so before the first
        // click - discovering the closing convention by accident works, and
        // discovering it AFTER tracing thirty vertices the wrong way does not.
        MeasureKind::Perimeter => {
            "Click around the shape. Click the first point again to close it, or double-click to finish an open path."
        }
        // Two endings, not three - and the sentence says so, because the
        // difference between this tool and Perimeter IS the missing ending.
        MeasureKind::PathLength => {
            "Click along what you are measuring. Double-click the last point to finish."
        }
        MeasureKind::Area => {
            "Click the corners of the region. Click the first point again, or double-click the last one, to close it."
        }
        MeasureKind::TwoLine => "Click one line, then the other.",
        MeasureKind::CentreLine => {
            "Click one line, then the other. The centre line is drawn between them."
        }
        // The calibration pick, which is armed from inside the Set-scale
        // window rather than from the Measure tab — it is deliberately absent
        // from `MeasureKind::ALL` for that reason.
        //
        // It gets its own sentence rather than borrowing Linear's, even though
        // it reuses `LinearPick` verbatim, because the two picks mean opposite
        // things: Linear AUTHORS a ce dimension onto the page and this one
        // authors nothing at all — it measures a length the operator is about
        // to tell pdfcer the real-world value of. An operator who read
        // "then where the dimension line should sit" would wait for a third
        // click that never comes.
        //
        MeasureKind::Scale => {
            "Click each end of something whose real length you know. \
             The Set-scale window comes back with your entries still in it."
        }
    }
}
