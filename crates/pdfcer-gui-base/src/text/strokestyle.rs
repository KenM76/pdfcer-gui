//! # `text::strokestyle` — the words of the line-width, dash and opacity rows
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/strokestyle.md`.

/// The section heading.
#[must_use]
pub fn heading() -> String {
    "Line and opacity".to_owned()
}

/// Beside a width, dash or opacity control whose members disagree.
#[must_use]
pub fn mixed() -> String {
    "(mixed — a new value sets them all)".to_owned()
}

/// The one opacity row of a text object.
#[must_use]
pub fn text_opacity_label() -> String {
    "Opacity".to_owned()
}

/// The status line after a restyle that changed everything sent.
#[must_use]
pub fn restyled(changed: usize) -> String {
    format!("Restyled {changed} object(s).")
}

/// The status line when some objects were left alone.
#[must_use]
pub fn restyled_partly(changed: usize, refused: usize) -> String {
    format!(
        "Restyled {changed} object(s). {refused} were left alone — text, or a picture the change \
         does not apply to."
    )
}

/// The status line's clause for objects that already had the style asked for,
/// so nothing was written to them.
#[must_use]
pub fn already_styled(unchanged: usize) -> String {
    format!("{unchanged} already had that opacity, so they were left as they were.")
}

#[cfg(test)]
mod tests {}
