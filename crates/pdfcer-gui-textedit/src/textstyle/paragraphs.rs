//! Changing whole paragraphs: the one entry for an alignment or a line
//! spacing ([`paragraphs`]), and the line-spacing verb.
//!
//! Line spacing re-lays each paragraph with the engine's block reflow at the
//! chosen distance between baselines, keeping the alignment and the width the
//! paragraph has. Every paragraph of one press is one undo step. The paragraphs
//! go last-first, so a reflow never renumbers one still to come.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/textstyle/paragraphs.md`.

use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::{ReflowApplyError, ReflowRequest};
use pdfcer_gui_foundation::linespacing::{LineSpacing, ParagraphChange};
use pdfcer_session::kind::CommandKind;

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::textedit::ReflowRefusal;

use super::host::{Scope, StyleDoc, vector_edit};
use super::reflow_refusal;
use crate::{engine_model, paragraph};

/// Apply `change` to every paragraph in `blocks`, numbered as
/// [`crate::reflow::blocks_of_runs`] numbers them.
pub fn paragraphs(doc: &mut StyleDoc<'_>, page: usize, blocks: &[usize], change: ParagraphChange) {
    match change {
        ParagraphChange::Align(alignment) => super::align(doc, page, blocks, alignment),
        ParagraphChange::Spacing(spacing) => space(doc, page, blocks, spacing),
    }
}

/// One paragraph to re-lay.
struct Job {
    block: usize,
    /// The distance between baselines wanted, in points.
    leading: f64,
    lines: usize,
}

/// What the engine did with the jobs.
#[derive(Default)]
struct Outcome {
    done: usize,
    lines_before: usize,
    lines_after: usize,
    notes: Vec<String>,
}

/// Set the baselines of every paragraph in `blocks` `spacing` apart.
fn space(doc: &mut StyleDoc<'_>, page: usize, blocks: &[usize], spacing: LineSpacing) {
    let jobs = jobs(doc.doc(), page, blocks, spacing);
    if jobs.is_empty() {
        doc.decline(Declined::Reflow(ReflowRefusal::NoBlock));
        return;
    }
    let request = super::reflow::reflow_request(doc.doc(), page, None, None);
    let funnel = doc.host().funnel;
    let total = jobs.len();
    if (funnel.within_undo_depth)(total).is_err() {
        return;
    }
    let mut out = Outcome::default();
    vector_edit(
        doc,
        ("line-spacing", page, total),
        Scope::Document,
        |session| {
            let refused = relay(session, page, &jobs, &request, &mut out);
            if let Some(error) = refused {
                (funnel.decline)(Declined::Reflow(reflow_refusal(&error)));
                if out.done == 0 {
                    return Err(error);
                }
            }
            if out.lines_before != out.lines_after {
                out.notes.insert(
                    0,
                    crate::text::textedit::spacing_rewrapped(out.lines_before, out.lines_after),
                );
            }
            if out.done > 1 {
                let kind = CommandKind::ReflowBlock {
                    lines_before: out.lines_before,
                    lines_after: out.lines_after,
                };
                (funnel.fold_or_say)(session, out.done, kind, &mut out.notes);
            }
            Ok(out.notes.clone())
        },
    );
    trace_applied(page, spacing, &jobs, &out);
}

/// The paragraphs to re-lay, last first, each with its distance in points.
/// One-line paragraphs have no distance to change: they are left out when any
/// other is in the press, so a heading swept with its text is not rewritten.
fn jobs(doc: &OpenDoc, page: usize, blocks: &[usize], spacing: LineSpacing) -> Vec<Job> {
    let Some(text) = doc.provenance_page_text(page) else {
        return Vec::new();
    };
    let Some(model) = engine_model::recognise(&text, &doc.session.view(), page) else {
        return Vec::new();
    };
    let mut ordered = blocks.to_vec();
    ordered.sort_unstable();
    ordered.dedup();
    let mut jobs: Vec<Job> = ordered
        .into_iter()
        .rev()
        .filter_map(|block| {
            let (size, lines) = paragraph::size_and_lines(&model, block)?;
            Some(Job {
                block,
                leading: spacing.points(size),
                lines,
            })
        })
        .collect();
    if jobs.iter().any(|job| job.lines > 1) {
        jobs.retain(|job| job.lines > 1);
    }
    jobs
}

/// Re-lay each job in turn, stopping at the first refusal, which is returned.
fn relay(
    session: &mut EditSession,
    page: usize,
    jobs: &[Job],
    request: &ReflowRequest,
    out: &mut Outcome,
) -> Option<ReflowApplyError> {
    for job in jobs {
        let request = (*request).with_leading(job.leading);
        let report = match session.text_mut().reflow_block(page, job.block, &request) {
            Ok(report) => report,
            Err(error) => return Some(error),
        };
        out.done += 1;
        out.lines_before += report.lines_before;
        out.lines_after += report.lines_after;
        if report.lines_after < 2 {
            out.notes
                .insert(0, crate::text::textedit::spacing_single_line().to_owned());
        }
        for note in report.disclosures {
            if !out.notes.contains(&note) {
                out.notes.push(note);
            }
        }
    }
    None
}

/// `text-spacing-applied`: the choice, the distance asked of the topmost
/// paragraph done, and how many were done.
fn trace_applied(page: usize, spacing: LineSpacing, jobs: &[Job], out: &Outcome) {
    crate::diag::trace(|| {
        let leading = out
            .done
            .checked_sub(1)
            .and_then(|last| jobs.get(last))
            .map_or(0.0, |job| job.leading);
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "text-spacing-applied page={page} spacing={} leading={leading:.3} blocks={}/{} \
             lines={}->{}",
            spacing.token(),
            out.done,
            jobs.len(),
            out.lines_before,
            out.lines_after
        )
    });
}

#[cfg(test)]
mod tests;
