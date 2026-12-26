//! # `text::stamps` — this crate's `stamps` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/stamps.md`.

pub use pdfcer_gui_base::text::stamps::*;

/// The filename stem used when the category cannot make one.
#[must_use]
pub const fn default_category_file_stem() -> &'static str {
    "Stamps"
}

/// The line under [`intro`] when the open document already **is** a stamp
/// collection.
#[must_use]
pub const fn reopened_note() -> &'static str {
    "This document is already a stamp collection — the names below are the \
     ones it carries."
}

/// The category field's label.
#[must_use]
pub const fn category_label() -> &'static str {
    "Category"
}

/// The category field's hint.
#[must_use]
pub const fn category_hint() -> &'static str {
    "The heading this set appears under in Acrobat's stamp menu."
}

/// The heading over the per-page rows.
#[must_use]
pub fn stamps_heading(count: usize) -> String {
    if count == 1 {
        "1 stamp".to_owned()
    } else {
        format!("{count} stamps")
    }
}

/// The tooltip on a row's include checkbox.
#[must_use]
pub const fn include_hint() -> &'static str {
    "Uncheck to leave this page out of the collection. It stays in your \
     document either way — nothing here changes the file you have open."
}

/// Why the Save button is greyed, when it is.
///
/// **R9**: greying is for *temporarily* unavailable, and both of these are
/// fixed by typing. Both are explained on hover, which is what this is for.
#[must_use]
pub const fn blocked_no_stamps() -> &'static str {
    "Every page is unchecked. A collection needs at least one stamp."
}

/// The second refusal — see [`blocked_no_stamps`].
#[must_use]
pub const fn blocked_no_category() -> &'static str {
    "Type a category name. Acrobat uses it as the heading for this set."
}

/// The heading over the adjustment list.
#[must_use]
pub const fn adjustments_heading() -> &'static str {
    "What pdfcer changed"
}

/// The explanation under [`adjustments_heading`].
#[must_use]
pub const fn adjustments_intro() -> &'static str {
    "Each stamp is stored under a hidden identifier as well as the name you \
     typed. Your names are written exactly as you typed them; these are the \
     identifiers pdfcer had to adjust."
}

/// The disclosure when the engine named fewer stamps than were planned.
#[must_use]
pub fn short_by(missing: usize) -> String {
    format!(
        "pdfcer wrote {missing} fewer stamps than planned. This is a fault in \
         pdfcer, not in your document — the collection is incomplete."
    )
}

/// The heading over one collection's stamps in the Markup ▸ Stamp gallery.
#[must_use]
pub fn gallery_category(name: &str) -> String {
    name.to_owned()
}

/// The fallback heading for a collection whose file names no category.
#[must_use]
pub const fn gallery_category_unnamed() -> &'static str {
    "Stamps"
}

/// The pre-commit sentence for a **dynamic** stamp, shown in the dialog
/// beside the gallery once one is chosen.
#[must_use]
pub const fn gallery_dynamic_note() -> &'static str {
    "This stamp was made to fill in its own date and name when it is placed. \
     pdfcer places the artwork as it was drawn, so any date or name on it will \
     be the one its author typed."
}

/// **The artwork was stretched to fit the rectangle that was dragged.**
#[must_use]
pub fn placed_distorted(scale_x: f64, scale_y: f64) -> String {
    // Guarded against a zero or negative factor, which the engine cannot
    // produce from a normalised `/Rect` and a non-empty box, but which would
    // print `inf%` if it ever did.
    let ratio = if scale_y > 0.0 && scale_x > 0.0 {
        scale_x / scale_y
    } else {
        1.0
    };
    let (percent, direction) = if ratio >= 1.0 {
        ((ratio - 1.0) * 100.0, "wider")
    } else {
        ((1.0 / ratio - 1.0) * 100.0, "taller")
    };
    format!(
        "Stamp placed, and stretched: the rectangle you drew is a different \
         shape from the stamp, so the artwork is {percent:.0}% {direction} than \
         it was drawn. Drawing a rectangle with the same proportions places it \
         undistorted."
    )
}

/// The dynamic stamp's words were frozen at design time — said again, after
/// the fact.
#[must_use]
pub const fn placed_dynamic() -> &'static str {
    "The date and name on this stamp are the ones its author typed when the \
     stamp was made, not today's."
}

/// Form-field widgets on the stamp's own page did not travel with the artwork.
#[must_use]
pub fn placed_widgets_ignored(count: usize) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!(
        "The stamp's page carried {count} form field{plural}, which are not \
         part of its artwork and were not placed."
    )
}

/// Annotations on the stamp's own page did not travel with the artwork.
#[must_use]
pub fn placed_annotations_ignored(count: usize) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!(
        "The stamp's page carried {count} annotation{plural}, which are not \
         part of its artwork and were not placed."
    )
}
