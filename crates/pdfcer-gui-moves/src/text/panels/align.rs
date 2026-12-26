//! # `text::panels::align` — what an Align and Distribute press says
//!
//! The panel's own labels and tooltips live in `pdfcer_gui_align`; these are
//! the sentences about this document that the status line and the panel show.

/// `1 thing` or `n things`.
fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// Nothing on the page in view is selected.
#[must_use]
pub const fn nothing_selected() -> &'static str {
    "Nothing on this page is selected, so nothing moved."
}

/// Parts inside an object are selected rather than the object.
#[must_use]
pub const fn parts_rung() -> &'static str {
    "Parts inside an object can't be lined up. Press Esc to select the object itself."
}

/// Everything selected is on other pages.
#[must_use]
pub fn all_on_other_pages(n: usize) -> String {
    format!(
        "Only this page's objects can be lined up, and the selection ({}) is elsewhere.",
        count(n, "item")
    )
}

/// Some of the selection is on other pages.
#[must_use]
pub fn left_on_other_pages(n: usize) -> String {
    format!("Left alone: {} on other pages.", count(n, "item"))
}

/// Parts selected together with the drawing that holds them.
#[must_use]
pub fn parts_ride_with_drawing(n: usize) -> String {
    format!(
        "{} will move with the drawing that holds them.",
        count(n, "selected part")
    )
}

/// The press asked for where everything already is.
#[must_use]
pub const fn already_aligned() -> &'static str {
    "Nothing needed to move."
}

/// Path points selected on paths other than the one being edited.
#[must_use]
pub fn nodes_elsewhere(n: usize) -> String {
    format!("Left alone: {} on other paths.", count(n, "selected point"))
}

/// A ring on the selected ellipse, with no one ellipse selected.
#[must_use]
pub const fn not_an_ellipse() -> &'static str {
    "Select exactly one ellipse or circle, along with the objects to put around it."
}

/// A turning ring with parts of a placed drawing selected.
#[must_use]
pub const fn rotate_in_form() -> &'static str {
    "Parts of a placed drawing can be moved but not turned. Untick Turn to follow ring."
}

/// A turning ring with form fields or markups selected.
#[must_use]
pub const fn rotate_fields() -> &'static str {
    "Form fields and markups can be moved but not turned. Untick Turn to follow ring."
}

/// Parts of only some placed drawings moved.
#[must_use]
pub fn drawings_partly_moved(moved: usize, of: usize, reason: &str) -> String {
    format!("Parts moved in {moved} of {of} placed drawings. The rest stayed: {reason}")
}

/// Only some form fields moved.
#[must_use]
pub fn fields_partly_moved(moved: usize, of: usize, reason: &str) -> String {
    format!("{moved} of {of} form fields moved. The rest stayed: {reason}")
}

/// Only some markups, links or dimensions moved.
#[must_use]
pub fn annots_partly_moved(moved: usize, of: usize, reason: &str) -> String {
    format!("{moved} of {of} markups moved. The rest stayed: {reason}")
}

/// A ce dimension moved along with the geometry it measures.
#[must_use]
pub const fn dimensions_stay_attached() -> &'static str {
    "A dimension you placed was moved. It still measures the same geometry."
}

/// The change landed as more than one undo step.
#[must_use]
pub const fn not_one_undo() -> &'static str {
    "This change takes more than one Undo to take back."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_as_english() {
        assert_eq!(count(1, "item"), "1 item");
        assert_eq!(count(0, "item"), "0 items");
        assert!(left_on_other_pages(3).contains("3 items"));
    }
}
