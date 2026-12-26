//! # `text::placing` — the words a window says when it steps aside
//!
//! `OPERATOR_REQUESTS.md` **O66**:
//!
//! > *"anything we are inserting like this should have an option in its
//! > dialogue box to place it with the mouse instead of by positional
//! > co-ordinates."*
//!
//! Four sentences, and one of them is load-bearing in a way the others are not
//! — see [`armed_instruction`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/placing.md`.

/// The button inside the dialog.
#[must_use]
pub fn place_button() -> &'static str {
    "Place it on the page…"
}

/// **The instruction on the Tool panel while a placement is armed, and it
/// is not optional.**
#[must_use]
pub fn armed_instruction() -> &'static str {
    "Click where it goes, or drag a box for its size. Escape brings the window \
     back."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The armed instruction names the way OUT, which is the sentence that
    /// stops an operator being stranded.
    #[test]
    fn the_armed_instruction_names_escape() {
        assert!(
            armed_instruction().contains("Escape"),
            "{}",
            armed_instruction()
        );
    }

    /// The button promises a picker-like disappearance with an ellipsis.
    #[test]
    fn the_button_says_the_window_steps_aside() {
        assert!(place_button().ends_with('…'), "{}", place_button());
    }
}
