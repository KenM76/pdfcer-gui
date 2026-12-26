//! Document properties ▸ Security notes, and the open-time wrapper warning.
//!
//! Every sentence says what the file CAN do and that pdfcer does none of it;
//! `text::reachout`'s header carries why both halves are needed.

/// The section heading.
#[must_use]
pub const fn heading() -> &'static str {
    "Security notes"
}

/// The answer to *does it reach outside the file?*
#[must_use]
pub const fn reaches_outside(yes: bool) -> &'static str {
    if yes {
        "It reaches outside the file: it can send data somewhere or start a program."
    } else {
        "It does not reach outside the file: no submit, web link or program launch."
    }
}

/// Runs a script the moment it opens.
#[must_use]
pub const fn script_on_open() -> &'static str {
    "Runs a script as soon as it is opened"
}

/// One census row: what, then how many.
#[must_use]
pub fn row(label: &str, count: usize) -> String {
    format!("{label}: {count}")
}

/// The status-line warning for a §7.6.7 wrapper: the engine's sentence, then
/// where the rest is written.
#[must_use]
pub fn wrapper_status(engine: &str) -> String {
    format!("{engine} File > Document properties > Security notes says the same.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_answers_about_reaching_outside_differ() {
        assert_ne!(reaches_outside(true), reaches_outside(false));
    }
}
