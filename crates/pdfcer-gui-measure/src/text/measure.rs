//! # `text::measure` — this crate's `measure` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/text/measure.md`.

pub use pdfcer_gui_base::text::measure::*;

use pdfcer_dimension::{CentreLineRefusal, TwoLineRefusal};

/// Why a two-line pick could not author anything.
#[must_use]
pub const fn two_line_refused(refusal: TwoLineRefusal) -> &'static str {
    match refusal {
        TwoLineRefusal::Collinear => {
            "Those two lines lie along the same line, so there is no distance \
             between them and no angle. Pick a line somewhere else on the \
             drawing."
        }
        TwoLineRefusal::Degenerate => {
            "One of those lines has no length, so it has no direction to \
             measure from. Pick a line with two distinct ends."
        }
        // The engine's enum is not `#[non_exhaustive]` today, and a `_` arm
        // would silently swallow a third refusal if it became so. Spelled as a
        // panic-free fallback rather than omitted, because a blank status line
        // is the exact failure this module exists to end.
        #[allow(unreachable_patterns, reason = "belt to the enum's braces")]
        // ui-text-exempt: lint justification, never displayed
        _ => "Those two lines cannot be dimensioned together.",
    }
}

/// Why a centre-line pick drew nothing.
#[must_use]
pub const fn centre_line_refused(refusal: CentreLineRefusal) -> &'static str {
    match refusal {
        CentreLineRefusal::Collinear => {
            "Those two lines lie along the same line, so there is nothing between them to draw a centre line through."
        }
        CentreLineRefusal::Degenerate => {
            "One of those lines has no length, so it has no direction. Pick a line with two distinct ends."
        }
        CentreLineRefusal::NoOverlap => {
            "Those two lines do not run alongside each other anywhere, so there is no stretch to draw a centre line over."
        }
        CentreLineRefusal::BadOvershoot => {
            "The centre line could not be drawn: its overshoot past the lines is not a valid length."
        }
    }
}

/// What the centre-line tool read the pair as, when that is not the plain
/// midline of two parallel lines.
#[must_use]
pub fn centre_line_reading(
    forced_parallel: bool,
    measured_angle_degrees: Option<f64>,
    angled: bool,
) -> Option<String> {
    if forced_parallel {
        return two_line_reading(true, measured_angle_degrees, false);
    }
    if !angled {
        return None;
    }
    Some(match measured_angle_degrees {
        Some(degrees) => format!(
            "Those lines are {degrees:.2}° apart, so the centre line bisects the angle between them."
        ),
        None => "Those lines are not parallel, so the centre line bisects the angle between them."
            .to_owned(),
    })
}

/// **What the two-line tool read the pair as** — the disclosure obligation
/// this build was not meeting.
#[must_use]
pub fn two_line_reading(
    forced_parallel: bool,
    measured_angle_degrees: Option<f64>,
    virtual_apex: bool,
) -> Option<String> {
    match (forced_parallel, virtual_apex) {
        (false, false) => None,
        (true, _) => Some(match measured_angle_degrees {
            // The number the override overrode. Two decimals because the
            // interesting values are fractions of a degree — a 0.8° pair read
            // as parallel is the case the threshold exists for, and "1°" would
            // round away the fact being disclosed.
            Some(degrees) => format!(
                "Read as parallel because you asked — the two lines are {degrees:.2}° apart."
            ),
            // Unreachable through the engine's own path, which populates the
            // angle whenever it forces. Worded rather than unwrapped: a panic
            // in a disclosure would take the window with it, and half the fact
            // beats none.
            None => "Read as parallel because you asked.".to_owned(),
        }),
        (false, true) => Some(
            "Those two lines do not actually meet — the angle is measured at \
             the point where they would cross if extended."
                .to_owned(),
        ),
    }
}

/// **The disclosure a dragged perimeter vertex owes**: what the dimension
/// read before, and what it reads now.
#[must_use]
pub fn vertex_remeasured(previous: &str, current: &str) -> String {
    format!("That corner changed the measurement: {previous} is now {current}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The number an override overrode is in the sentence.**
    #[test]
    fn a_forced_parallel_reading_states_the_angle_it_overrode() {
        let note = two_line_reading(true, Some(0.8), false)
            .expect("a forced reading always says something");
        assert!(
            note.contains("0.80"),
            "the overridden angle is missing: {note}"
        );
        assert!(note.contains("because you asked"), "{note}");
    }

    /// An ordinary angular reading says nothing.
    ///
    /// Deliberate, and worth pinning: a sentence on every commit is a sentence
    /// nobody reads, and it would bury the two that matter.
    #[test]
    fn an_ordinary_reading_is_silent() {
        assert_eq!(two_line_reading(false, Some(37.0), false), None);
    }

    /// A virtual apex is disclosed, unasked.
    #[test]
    fn a_virtual_apex_says_the_lines_do_not_meet() {
        let note = two_line_reading(false, Some(37.0), true)
            .expect("a virtual apex is a fact the operator may not have noticed");
        assert!(note.contains("do not actually meet"), "{note}");
    }

    /// Both refusals are worded, and both say what to do next.
    ///
    /// The second half is the assertion with teeth. A refusal an operator
    /// cannot act on leaves them clicking the same two lines again.
    #[test]
    fn every_refusal_says_what_to_do_next() {
        for refusal in [TwoLineRefusal::Collinear, TwoLineRefusal::Degenerate] {
            let text = two_line_refused(refusal);
            assert!(!text.is_empty(), "{refusal:?} has no wording");
            assert!(
                text.contains("Pick a line"),
                "{refusal:?} states the problem and not the corrective: {text}"
            );
        }
    }
}
