//! # `comparemark` — a comparison's changes as comments
//!
//! `pdfcer_core::compare::mark_comparison` on the open document through the
//! edit funnel: the area marks, then the text marks and the summary page, as
//! ONE undo entry the engine folds while it commits. Area marks alone go
//! through `mark_regions`, which is one entry by itself.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/comparemark.md`.

use pdfcer_core::compare::{ResultError, ResultOptions, mark_comparison, mark_regions};
use pdfcer_core::edit::EditSession;
use pdfcer_gui_base::newcomment::ComparisonMarks;
use pdfcer_session::kind::CommandKind;

use crate::text::panels::compare as t;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

/// Write `marks` to `doc` as comments.
/// `author` is the operator's name, written on every mark.
pub fn apply(
    funnel: Funnel<ResultError>,
    doc: &mut OpenDoc,
    author: &str,
    marks: &ComparisonMarks,
) {
    let page = doc.view.page_index;
    let count = marks.report.as_ref().map_or(0, |r| r.changes.len()) + marks.regions.len();
    // ui-text-exempt: the funnel's trace label, never displayed
    funnel.run(doc, "compare-mark", page, count, |session| {
        mark(session, author, marks)
    });
}

/// Mark the comparison. The sentences returned reach the status line through
/// the funnel.
///
/// A failure after the engine authored marks (`MarkComparisonError::authored`,
/// measured on the undo stack, never inferred from the variant) is returned
/// as `Ok` with the failure as a sentence, because the funnel refreshes the
/// pages only on `Ok`; one Undo removes the partial marking. `mark_regions`
/// is one entry by itself and authors nothing when it fails.
fn mark(
    session: &mut EditSession,
    author: &str,
    marks: &ComparisonMarks,
) -> Result<Vec<String>, ResultError> {
    let (older, newer) = marks.labels.clone();
    let mut options = ResultOptions::default()
        .with_summary_page(marks.summary_page)
        .with_author(author.to_owned())
        .with_labels(older, newer);
    if let Some(note) = &marks.summary_note {
        options = options.with_summary_note(note.clone());
    }
    let note = u8::from(marks.summary_note.is_some());
    let regions = (!marks.regions.is_empty()).then_some(marks.regions.as_slice());
    let outcome = match &marks.report {
        Some(changes) => mark_comparison(session, regions, changes, &options)
            .map(|done| {
                let (a, u) = done
                    .regions
                    .as_ref()
                    .map_or((0, 0), |r| (r.annotations, r.unmarked.len()));
                (
                    a + done.changes.annotations,
                    u + done.changes.unmarked.len(),
                )
            })
            .map_err(|e| (e.error, e.authored)),
        None => mark_regions(session, &marks.regions, &options)
            .map(|r| (r.annotations, r.unmarked.len()))
            .map_err(|e| (e, false)),
    };
    let top = match session.revision().undo_kinds().next() {
        Some(CommandKind::MarkComparison) => "mark-comparison", // ui-text-exempt: a trace token
        Some(_) => "other",                                     // ui-text-exempt: a trace token
        None => "none",                                         // ui-text-exempt: a trace token
    };
    let (annotations, unmarked) = match outcome {
        Ok(counts) => counts,
        Err((e, true)) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("compare-marked partial=1 top={top}")
            });
            return Ok(vec![t::mark_failed(&e.to_string())]);
        }
        Err((e, false)) => return Err(e),
    };
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "compare-marked annotations={annotations} unmarked={unmarked} top={top} note={note}"
        )
    });
    let mut notes = vec![t::marked(annotations)];
    if unmarked > 0 {
        notes.push(t::unmarked(unmarked));
    }
    Ok(notes)
}
