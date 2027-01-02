//! The clicked text object's colour row.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textprops/text/textobject.md`.

/// The section heading.
#[must_use]
pub const fn heading() -> &'static str {
    "Text"
}

/// **What the control is about to act on**, stated before it is used.
#[must_use]
pub fn covers(runs: usize) -> String {
    format!("The text in this shape — {runs} run(s).")
}

/// The colour row's label.
#[must_use]
pub const fn colour_label() -> &'static str {
    "Colour"
}

/// Drawn **instead of** a swatch when some of the object's text is painted
/// in a colour space this shell will not round-trip.
#[must_use]
pub fn ink_present(affected: usize, total: usize) -> String {
    if affected == total {
        "Set in a spot or calibrated colour. pdfcer will not overwrite it with a process colour, \
         because that would look right here and change what prints."
            .to_owned()
    } else {
        format!(
            "{affected} of these {total} runs are set in a spot or calibrated colour. pdfcer will \
             not overwrite those with a process colour, because that would look right here and change \
             what prints — so it offers no swatch for the shape as a whole. Sweep the runs you \
             want with the Text tool (T) to change them one at a time."
        )
    }
}

/// Drawn where the swatch would be when the object's runs **disagree**.
#[must_use]
pub const fn mixed_hint() -> &'static str {
    "These words are not all one colour. Picking one sets all of them to it."
}
