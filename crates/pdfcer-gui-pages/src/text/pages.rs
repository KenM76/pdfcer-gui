//! # `text::pages` — this crate's share of the `pages` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/text/pages.md`.

pub use pdfcer_gui_base::text::pages::*;

/// How many pages the operator has picked, shown only when that is not zero.
#[must_use]
pub fn pages_selected(selected: usize) -> String {
    if selected == 1 {
        "1 page selected".to_owned()
    } else {
        format!("{selected} pages selected")
    }
}

/// A document with a page tree that resolved to nothing.
#[must_use]
pub fn pages_none() -> &'static str {
    "This document has no pages."
}

/// A tile's caption on a labelled document: the label, then the page number
/// when the label is something else.
#[must_use]
pub fn page_caption(page_index: usize, label: Option<&str>) -> String {
    match label {
        Some(label) => format!("{label} ({})", page_index + 1),
        None => page_number(page_index),
    }
}

/// A tile's tooltip: which page, how big it is, and what a click does.
#[must_use]
pub fn page_tile_tooltip(page_index: usize, width_pts: f64, height_pts: f64) -> String {
    let width_mm = pdfcer_gui_base::units::whole_mm_from_points(width_pts);
    let height_mm = pdfcer_gui_base::units::whole_mm_from_points(height_pts);
    format!(
        "Page {} — {width_mm} × {height_mm} mm. Click to go there, \
         Ctrl+click to add it to the selection, Shift+click to extend.",
        page_index + 1
    )
}

/// A tile whose page has not been rasterized yet.
///
/// See this module's header: the alternative is a blank rectangle, which is
/// a picture of an empty page and therefore a lie about the document.
#[must_use]
pub fn thumbnail_not_drawn_yet() -> &'static str {
    "Not drawn yet"
}

/// A tile whose page will not be rasterized, because previews are off.
#[must_use]
pub fn thumbnail_previews_off() -> &'static str {
    "Preview off"
}

/// A tile whose render pdfcer started and abandoned.
#[must_use]
pub fn thumbnail_abandoned() -> &'static str {
    "Not finished"
}

/// A tile whose page the renderer refused.
#[must_use]
pub fn thumbnail_failed() -> &'static str {
    "Would not draw"
}

/// The label of the control that turns page previews on and off.
#[must_use]
pub fn previews_label() -> &'static str {
    "Draw page previews"
}

/// …and its tooltip, which states the cost rather than hiding it.
#[must_use]
pub fn previews_tooltip() -> &'static str {
    "Draw a picture of each page. A dense drawing can take most of a second \
     per page whatever size it is drawn at, because the cost is in reading \
     the page rather than in filling the pixels — so pdfcer stops on its own \
     when it meets one."
}

/// **The suffix on the time-limit box** — the unit, and nothing else.
#[must_use]
pub fn previews_budget_suffix() -> &'static str {
    " s"
}

/// The prefix on the time-limit box, which is what makes an unlabelled number
/// box readable.
#[must_use]
pub fn previews_budget_prefix() -> &'static str {
    "≤ "
}

/// **What the time-limit box does, with the measurement that makes the
/// number choosable.**
#[must_use]
pub fn previews_budget_tooltip() -> &'static str {
    "How long pdfcer may spend drawing one page. Set it to 0 and there is no \
     limit at all: every page finishes however long it takes, and the window \
     does not respond while one is drawing. An ordinary drawing sheet \
     takes well under a tenth of a second; the densest CAD page measured takes \
     nearly one second. A page that runs over is skipped on its own — the rest \
     of the document still draws — and raising this draws it again."
}

/// **What the time-limit box shows when it is set to nothing** —
/// `OPERATOR_REQUESTS.md` **O187**, 2026-09-12: *“setting it to 0 should set
/// it to infinity (never time out)”*.
#[must_use]
pub fn previews_budget_never() -> &'static str {
    "no limit"
}

/// Which page was skipped, what it was given, and how to give it more.
#[must_use]
pub fn previews_skipped_note(page_index: usize, millis: u128) -> String {
    let seconds = millis as f32 / 1000.0;
    format!(
        "Page {} needed more than {seconds:.1} s to draw and was skipped. \
         Raise the time beside “{}” to draw it.",
        page_index + 1,
        previews_label()
    )
}

/// The label before the thumbnail-size buttons.
#[must_use]
pub fn thumb_size_label() -> &'static str {
    "Size"
}

/// Hover on the smaller-thumbnails button.
#[must_use]
pub fn thumb_smaller() -> &'static str {
    "Smaller thumbnails (Ctrl+wheel over the pages)"
}

/// Why the smaller-thumbnails button is greyed.
#[must_use]
pub fn thumb_smallest() -> &'static str {
    "The thumbnails are at their smallest"
}

/// Hover on the larger-thumbnails button.
#[must_use]
pub fn thumb_larger() -> &'static str {
    "Larger thumbnails (Ctrl+wheel over the pages)"
}

/// Why the larger-thumbnails button is greyed.
#[must_use]
pub fn thumb_largest() -> &'static str {
    "The thumbnails are at their largest"
}
