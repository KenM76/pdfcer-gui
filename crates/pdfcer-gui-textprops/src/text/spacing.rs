//! Wording of the line-spacing chooser and the paragraph-width field.

/// Label of the line-spacing row.
#[must_use]
pub const fn label() -> &'static str {
    "Line spacing"
}

/// Label of the alignment of text not placed yet.
#[must_use]
pub const fn pen_alignment_label() -> &'static str {
    "Alignment"
}

/// What the alignment and spacing of text not placed yet reach.
#[must_use]
pub const fn pen_lines_hint() -> &'static str {
    "For a text box you drag, or text you type on more than one line. One line on its own has \
     nothing to align or space."
}

/// A multiple of single spacing, by name.
#[must_use]
pub fn preset(times: f64) -> String {
    if (times - 1.0).abs() < f64::EPSILON {
        "Single".to_owned()
    } else if (times - 2.0).abs() < f64::EPSILON {
        "Double".to_owned()
    } else {
        format!("{times}")
    }
}

/// A multiple of single spacing with the distance it comes to.
#[must_use]
pub fn preset_at(times: f64, distance: f64) -> String {
    format!("{} ({})", preset(times), points(distance))
}

/// A distance in points, to a hundredth.
#[must_use]
pub fn points(distance: f64) -> String {
    format!("{} pt", (distance * 100.0).round() / 100.0)
}

/// Shown when the paragraphs are not spaced alike.
#[must_use]
pub const fn mixed() -> &'static str {
    "Mixed"
}

/// Label of the exact distance.
#[must_use]
pub const fn exact_label() -> &'static str {
    "Exactly"
}

/// What the exact distance measures.
#[must_use]
pub const fn exact_hint() -> &'static str {
    "The distance from one line's baseline to the next. Single spacing is 1.2 times the font size."
}

/// Why the spacing of one-line paragraphs cannot be set.
#[must_use]
pub const fn one_line_only() -> &'static str {
    "This paragraph is one line, so there is no space between lines to change."
}

/// Why neither field has a value.
#[must_use]
pub const fn no_paragraph() -> &'static str {
    "pdfcer cannot make out a paragraph here, so it has no line spacing or width to change."
}

/// Label of the paragraph-width row.
#[must_use]
pub const fn width_label() -> &'static str {
    "Paragraph width"
}

/// What the paragraph width does.
#[must_use]
pub const fn width_hint() -> &'static str {
    "How wide the paragraph's lines may run before the words wrap. Changing it re-wraps the \
     paragraph, as dragging its edge on the page does."
}

/// Why the width cannot be typed over several paragraphs.
#[must_use]
pub const fn width_one_at_a_time() -> &'static str {
    "More than one paragraph is selected. Select one to set its width."
}

/// Shown in a control with no value.
#[must_use]
pub const fn absent() -> &'static str {
    "—"
}
