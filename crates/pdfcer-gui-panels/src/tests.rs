//! Design and rationale: `docs/modules/pdfcer-gui-panels/tests.md`.
#![cfg(test)]
//! # `panels::tests` — the reachability sweep and the width arithmetic
//!
//!
//! `#![cfg(test)]` is the FIRST line, an inner attribute on the file rather
//! than an outer `#[cfg(test)]` on the `mod` line. Both work; this one is the
//! shape the project uses, because it keeps the condition in the file it
//! conditions — a `mod tests;` in the parent with no attribute would compile
//! the file into release builds the day somebody forgets the attribute at the
//! declaration.

use super::*;
use pdfcer_gui_objects::elide::{ELLIPSIS, content_width, elide_to_width};

/// **The container width exceeds the viewport when a row is wider —
/// which is the whole of the no-clipping fix.**
#[test]
fn a_row_wider_than_the_viewport_widens_the_container() {
    // The measured case: a 600 pt row in a 370 pt dock pane.
    assert!((content_width([600.0], 370.0) - 600.0).abs() < f32::EPSILON);
    // The widest row wins, not the last or the first.
    assert!((content_width([120.0, 600.0, 90.0], 370.0) - 600.0).abs() < f32::EPSILON);
}

/// …and it fills the viewport when every row is narrower, rather than
/// leaving a dead strip.
#[test]
fn narrow_rows_still_fill_the_panel() {
    assert!((content_width([120.0, 90.0], 370.0) - 370.0).abs() < f32::EPSILON);
    // No rows at all — an empty page — is the viewport, not zero.
    assert!((content_width(std::iter::empty(), 370.0) - 370.0).abs() < f32::EPSILON);
}

/// A non-finite measurement is ignored rather than poisoning the width.
#[test]
fn a_non_finite_row_width_cannot_blank_the_panel() {
    let w = content_width([f32::NAN, 500.0, f32::INFINITY], 370.0);
    assert!(w.is_finite(), "container width went non-finite: {w}");
    assert!((w - 500.0).abs() < f32::EPSILON);
}

/// The focus is a toggle, so a row click is its own undo.
#[test]
fn clicking_the_focused_row_again_clears_the_focus() {
    let mut state = PanelsState::default();
    assert_eq!(state.focus(), None);
    state.set_focus(7);
    assert_eq!(state.focus(), Some(7));
    state.set_focus(9);
    assert_eq!(state.focus(), Some(9), "a different row moves the focus");
    state.set_focus(9);
    assert_eq!(state.focus(), None, "the same row clears it");
}

// ===========================================================================
// The ellipsis decision — `OPERATOR_REQUESTS.md` O123
// ===========================================================================

/// A measurer with one point per character, so a test can state widths in
/// characters and read like the thing it is asserting.
fn per_char(text: &str) -> f32 {
    text.chars().count() as f32
}

/// **A row that fits is not touched.**
///
/// The commonest case by far, and the one an over-eager implementation gets
/// wrong by always appending an ellipsis.
#[test]
fn a_row_that_fits_is_returned_unchanged() {
    assert_eq!(elide_to_width("#12 Path", 100.0, per_char), None);
    // And exactly at the boundary: eight characters into eight points fits.
    assert_eq!(elide_to_width("#12 Path", 8.0, per_char), None);
}

/// **A row that does not fit comes back shortened, ending in the ellipsis,
/// and no wider than the space it was given.**
#[test]
fn a_row_that_overflows_is_shortened_to_fit() {
    let long = "#1382 Path filled and stroked #1A73E8, 0.50 pt wide";
    let out = elide_to_width(long, 20.0, per_char).expect("the row overflows 20 pt");
    assert!(
        out.ends_with(ELLIPSIS),
        "{out:?} does not end in an ellipsis"
    );
    assert!(
        per_char(&out) <= 20.0,
        "{out:?} is {} pt wide in a 20 pt pane",
        per_char(&out)
    );
    assert!(
        long.starts_with(&out[..out.len() - ELLIPSIS.len_utf8()]),
        "{out:?} is not a prefix of the row it shortened"
    );
}

/// **It keeps as much as it can**, which is what makes the shortened row
/// worth reading.
#[test]
fn it_keeps_every_character_that_fits() {
    let long = "abcdefghijklmnopqrstuvwxyz0123456789";
    let out = elide_to_width(long, 20.0, per_char).expect("36 characters overflow 20 pt");
    assert_eq!(out.chars().count(), 20, "{out:?} left room unused");
    assert_eq!(out, "abcdefghijklmnopqrs\u{2026}");
}

/// **Multi-byte characters are never split.**
#[test]
fn a_multi_byte_row_is_never_split_mid_character() {
    let row = "#25 Path \u{b7} filled \u{d7} stroked \u{2014} 3 nodes";
    let out = elide_to_width(row, 12.0, per_char).expect("the row overflows");
    assert!(row.starts_with(&out[..out.len() - ELLIPSIS.len_utf8()]));
    assert!(out.chars().count() <= 12);
}

/// **A pane with no width makes no decision.**
#[test]
fn a_pane_with_no_width_leaves_the_row_alone() {
    assert_eq!(elide_to_width("#12 Path", 0.0, per_char), None);
    assert_eq!(elide_to_width("#12 Path", -5.0, per_char), None);
    assert_eq!(elide_to_width("#12 Path", f32::NAN, per_char), None);
}

/// A pane too narrow for even one character still gets a row, and the row still
/// says there is something in it.
#[test]
fn an_impossibly_narrow_pane_still_gets_an_ellipsis() {
    assert_eq!(
        elide_to_width("#12 Path", 1.0, per_char),
        Some("\u{2026}".to_owned())
    );
}

/// **A document opening does not throw away the operator's preview
/// preferences** — `OPERATOR_REQUESTS.md` O187, and the defect that shipped
/// inside it.
#[test]
fn opening_a_document_does_not_throw_away_the_preview_preferences() {
    use pdfcer_gui_pages::thumbnails::budget_from_millis;

    let mut state = PanelsState::default();
    assert!(
        state.pages_mut().cache.previews_on(),
        "the shipped default is previews ON, or this test is starting where it means to finish"
    );

    // The operator's two instructions, as `PdfcerApp::new` replays them out of
    // the preference file.
    state.pages_mut().cache.force_on(false);
    state.pages_mut().cache.set_budget(budget_from_millis(0));

    // And a document opens.
    state.forget_document();

    assert!(
        !state.pages_mut().cache.previews_on(),
        "opening a document turned page previews back on, so the operator's tick survives only until the first file is opened — which is never"
    );
    assert_eq!(
        state.pages_mut().cache.budget(),
        None,
        "opening a document replaced `never time out` with a number, so the second half of O187 reaches nothing the operator can see"
    );

    // And the ordinary direction too, because a carry that only ever
    // preserved the non-default values would be satisfied by a `forget` that
    // simply stopped resetting the cache at all — which would also stop
    // forgetting the THUMBNAILS, and those are document state.
    state.pages_mut().cache.force_on(true);
    state
        .pages_mut()
        .cache
        .set_budget(budget_from_millis(5_000));
    state.forget_document();
    assert!(
        state.pages_mut().cache.previews_on(),
        "the carry works in both directions"
    );
    assert_eq!(
        state.pages_mut().cache.budget(),
        budget_from_millis(5_000),
        "the carry works in both directions for the limit as well"
    );
}

/// The Redact panel's own state is forgotten with the document.
#[test]
fn the_search_query_does_not_survive_a_new_document() {
    let mut state = PanelsState::default();
    state.redact_mut().query = "MARGARETHALE".to_owned();
    state.redact_mut().pattern = true;
    state.forget_document();
    assert!(state.redact_mut().query.is_empty());
    assert!(
        !state.redact_mut().pattern,
        "the mode goes with the query: a pattern left armed would read the \
         next document's search term as a wildcard"
    );
}
