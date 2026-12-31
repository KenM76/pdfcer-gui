//! Move one or several text lines, on a page object or a form part.
//!
//! Every run of every line is resolved BEFORE the edit opens: the provider
//! borrows the document, and resolving inside the edit would ask the model
//! about a revision the edit is replacing. A line index the decomposition
//! does not have moves nothing, and so does a set of lines with no run.

use pdfcer_gui_base::opendoc::OpenDoc;

use super::VectorAction;
use crate::actions::Host;
use pdfcer_gui_base::objectprovider::TargetId;

/// Apply one of the four text-line moves.
pub(super) fn apply(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    match action {
        VectorAction::MoveTextLine {
            page,
            object,
            line,
            dx,
            dy,
        } => {
            let runs = line_runs(doc, TargetId::Object(object as u64), line);
            on_object(host, doc, "move-text-line", page, object, runs, (dx, dy));
        }
        VectorAction::MoveTextLines {
            page,
            object,
            lines,
            dx,
            dy,
        } => {
            let runs = lines_runs(doc, TargetId::Object(object as u64), &lines);
            on_object(host, doc, "move-text-lines", page, object, runs, (dx, dy));
        }
        VectorAction::MoveTextLineInForm {
            page,
            leaf,
            line,
            dx,
            dy,
        } => {
            let runs = line_runs(doc, TargetId::Leaf(leaf as u64), line);
            in_form(
                host,
                doc,
                "move-text-line-in-form",
                page,
                leaf,
                runs,
                (dx, dy),
            );
        }
        VectorAction::MoveTextLinesInForm {
            page,
            leaf,
            lines,
            dx,
            dy,
        } => {
            let runs = lines_runs(doc, TargetId::Leaf(leaf as u64), &lines);
            in_form(
                host,
                doc,
                "move-text-lines-in-form",
                page,
                leaf,
                runs,
                (dx, dy),
            );
        }
        _ => {}
    }
}

/// The runs of one line; `None` when the decomposition has no such line.
fn line_runs(doc: &OpenDoc, target: TargetId, line: usize) -> Option<Vec<usize>> {
    let provider = doc.page_objects()?;
    let runs = match target {
        TargetId::Object(object) => provider.text_line_runs(object as usize, line),
        TargetId::Leaf(_) => provider.text_line_runs_of(target, line),
    };
    runs.map(Iterator::collect)
}

/// Every run of `lines`; `None` when none of them resolves to a run.
fn lines_runs(doc: &OpenDoc, target: TargetId, lines: &[usize]) -> Option<Vec<usize>> {
    let runs: Vec<usize> = lines
        .iter()
        .filter_map(|&line| line_runs(doc, target, line))
        .flatten()
        .collect();
    (!runs.is_empty()).then_some(runs)
}

fn on_object(
    host: &Host,
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    object: usize,
    runs: Option<Vec<usize>>,
    (dx, dy): (f64, f64),
) {
    let Some(runs) = runs else {
        return;
    };
    host.edit
        .run_on_page(doc, label, page, runs.len(), |session| {
            session
                .text_mut()
                .move_text_runs(page, object, &runs, dx, dy)
        });
}

fn in_form(
    host: &Host,
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    leaf: usize,
    runs: Option<Vec<usize>>,
    (dx, dy): (f64, f64),
) {
    let Some(runs) = runs else {
        return;
    };
    host.edit
        .run_on_page(doc, label, page, runs.len(), |session| {
            session
                .text_mut()
                .move_text_runs_in_form(page, leaf, &runs, dx, dy)
                .map(|outcome| outcome.disclosures)
        });
}
