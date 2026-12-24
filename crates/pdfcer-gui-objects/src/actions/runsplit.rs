//! Commit `VectorAction::SplitTextLines`: plan the line cuts, then cut, on a
//! page text object or a text object inside a placed drawing (`G158`).
//!
//! The plan (`text_object_split_plan`, or `text_object_split_plan_in_form` for
//! a leaf) and the cut run inside one funnel call, so the plan is read from
//! the same session state the cut applies to, and the plan's inference
//! disclosure (the file does not record where its lines are) goes to the
//! status line in the engine's words with the piece count. One undo entry,
//! `CommandKind::SplitTextObject`.

use pdfcer_core::edit::EditError;
use pdfcer_core::vector::SplitGranularity;

use pdfcer_gui_base::canvastarget::TargetId;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::runsplit::{RunSplitRefusal, split_into};

/// Split the text object `target` on `page` into one text object per line.
pub(super) fn apply(host: &crate::actions::Host, doc: &mut OpenDoc, page: usize, target: TargetId) {
    match (target.page_object_index(), target.leaf_index()) {
        (Some(object), _) => page_object(host, doc, page, object),
        (None, Some(leaf)) => form_leaf(host, doc, page, leaf),
        (None, None) => {
            decline(host, RunSplitRefusal::Stale);
        }
    }
}

fn refused(host: &crate::actions::Host, e: &EditError) {
    decline(host, RunSplitRefusal::of_edit(e));
}

fn page_object(host: &crate::actions::Host, doc: &mut OpenDoc, page: usize, object: usize) {
    host.edit
        .run_on_page(doc, "split-text-lines", page, 1, |session| {
            let (cuts, mut said) = session
                .text_mut()
                .text_object_split_plan(page, object, SplitGranularity::Line)
                .inspect_err(|e| refused(host, e))?;
            let inferred = said.len();
            said.extend(
                session
                    .text_mut()
                    .split_text_object(page, object, &cuts)
                    .inspect_err(|e| refused(host, e))?,
            );
            trace_applied(page, object, false, cuts.len(), inferred);
            said.push(split_into(cuts.len() + 1));
            Ok::<_, EditError>(said)
        });
}

fn form_leaf(host: &crate::actions::Host, doc: &mut OpenDoc, page: usize, leaf: usize) {
    host.edit
        .run_on_page(doc, "split-text-lines", page, 1, |session| {
            let (cuts, mut said) = session
                .text_mut()
                .text_object_split_plan_in_form(page, leaf, SplitGranularity::Line)
                .inspect_err(|e| refused(host, e))?;
            let inferred = said.len();
            let outcome = session
                .text_mut()
                .split_text_object_in_form(page, leaf, &cuts)
                .inspect_err(|e| refused(host, e))?;
            trace_applied(page, leaf, true, cuts.len(), inferred);
            said.extend(outcome.disclosures);
            said.push(split_into(cuts.len() + 1));
            said.extend(pdfcer_gui_base::text::unshare::remedy_if_shared(
                outcome.invocations,
                outcome.pages,
            ));
            Ok::<_, EditError>(said)
        });
}

fn trace_applied(page: usize, object: usize, in_form: bool, cuts: usize, disclosed: usize) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "split-text-lines-applied page={page} object={object} in_form={in_form} cuts={cuts} \
             pieces={} disclosed={disclosed}",
            cuts + 1,
        )
    });
}

/// Record why the split changed nothing, and trace it.
fn decline(host: &crate::actions::Host, why: RunSplitRefusal) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("split-text-lines-declined reason={}", why.token())
    });
    host.decline(pdfcer_gui_base::declined::Declined::RunSplit(why));
}
