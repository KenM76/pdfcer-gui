//! # `text::placing` — this crate's `placing` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objects/text/placing.md`.

pub use pdfcer_gui_base::text::placing::*;

/// The tooltip, and the only place the RETURN is promised before it is needed.
#[must_use]
pub fn place_tooltip() -> &'static str {
    "Close this window and click where it goes, or drag a box for its size. \
     pdfcer fills these numbers in and brings this window back."
}

/// The note under the button, saying when the pointer beats the keyboard.
#[must_use]
pub fn place_note() -> &'static str {
    "Easier than typing coordinates when you can see where it belongs. You can \
     still correct the numbers here afterwards."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The return is promised in BOTH places an operator can be.
    #[test]
    fn the_window_coming_back_is_promised_before_and_after() {
        assert!(
            place_tooltip().contains("brings this window back"),
            "before pressing: {}",
            place_tooltip()
        );
        assert!(
            armed_instruction().contains("brings the window back"),
            "after pressing, when the tooltip is gone: {}",
            armed_instruction()
        );
    }

    /// Both gestures are offered, in both sentences.
    #[test]
    fn both_gestures_are_offered_wherever_the_gesture_is_described() {
        // Case-insensitively: one of the two sentences begins with the
        // word, and asserting the lower-case spelling would be testing
        // capitalisation rather than the property. Caught by this test's own
        // first run, which is the cheapest place to find it.
        for s in [place_tooltip(), armed_instruction()] {
            let lower = s.to_lowercase();
            assert!(lower.contains("click"), "{s}");
            assert!(lower.contains("drag"), "{s}");
        }
    }
}
