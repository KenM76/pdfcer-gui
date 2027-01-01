//! Re-wrapping one paragraph to its own box through the engine's block reflow.

use pdfcer_core::text_edit::{BlockAlignment, ReflowApplyReport, ReflowRequest};

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

use super::host::{Scope, StyleDoc, vector_edit};
use super::reflow_refusal;

/// **Re-wrap one paragraph to its own box.** `OPERATOR_REQUESTS.md` **O54**.
///
/// **The disclosures are the engine's, passed through verbatim.**
/// `ReflowApplyReport::disclosures` is already a `Vec<String>` written for an
/// operator, and it names the things this shell could not: how many lines the
/// paragraph had before and after, whether justification was applied, whether
/// the block now overflows the page. Re-wording them here would be a second
/// author for one fact — the rule this module's synthesis disclosure already
/// follows, and for the same reason.
///
/// # What reflow does to a multi-stream page
///
/// `reflow_block` re-emits the page's **first** `/Contents` object and its
/// commit sweep empties every other one. That is safe rather than lossy because
/// the plan is read from the **session's** graph and `ContentStream::from_page`
/// concatenates every `/Contents` entry, so a run appended this session is
/// inside the plan's source and is carried through verbatim. The collapse is
/// disclosed by the engine — *"multi-stream page: N additional /Contents
/// stream(s) were collapsed into the first"* — and that sentence reaches the
/// status line unchanged, which is the whole of what the operator is owed
/// about it.
///
/// ⇒ So reflow **accumulates with the other text verbs**, exactly as they
/// accumulate with each other. `super::text`'s header states that as a property
/// of the program and its test re-measures it against the pinned engine, which
/// is the only honest way to assert anything about a branch dependency.
///
/// # Nothing here forecasts a refusal
///
/// Every engine-side refusal is worded **after** the attempt, by
/// [`reflow_refusal`](super::reflow_refusal), from the engine's own discriminant. A shell-side
/// pre-flight would be a second implementation of the engine's predicate, in a
/// second crate, over the same `/Contents` list — two predicates over one
/// model, each self-consistent, and no test of either able to see them
/// disagree. The engine owns the question; the shell words the answer.
///
/// ⚠ The refusal a reader will actually meet on a CAD sheet is
/// [`ReflowRefusal::FontIsComposite`](super::ReflowRefusal::FontIsComposite): a paragraph set in a Type 0 / CIDFont is
/// refused by name, which is an engine feature not yet built rather than a
/// guard.
///
/// `alignment` is `None` to keep the paragraph's own alignment (O54) and
/// `Some` to set it (O271).
pub fn reflow(
    doc: &mut StyleDoc<'_>,
    page: usize,
    block: usize,
    alignment: Option<BlockAlignment>,
    width: Option<f64>,
) -> bool {
    let mut applied = false;
    // ⚠ **There is no pre-flight gate here, and adding one is a mistake.**
    //
    // The tempting one refuses reflow whenever the document has been edited, or
    // whenever *this* page carries a second non-empty `/Contents` stream. Both
    // are wrong, for different reasons, and both have to stay refused:
    //
    // * The wide form costs the operator reflow on every page touched this
    //   session, including the ones that were always safe. A guard whose reason
    //   nobody remembers reads as a limitation of the product.
    // * The narrow form is a **second implementation of the engine's own
    //   predicate**, in a second crate, over the same `/Contents` list — two
    //   predicates over one model, each self-consistent, with no test of either
    //   able to see them disagree.
    //
    // A structural test is also the wrong instrument for the question it looks
    // like it answers: a producer that splits page content across streams
    // (SOLIDWORKS does — one drawing's page 0 carries eight) is indistinguishable
    // from a page edited this session, so the predicate fires on the first frame
    // after `File > Open`.
    //
    // ⇒ What stands in its place is **nothing**. The call below routes the
    // engine's refusal to the host's decline as `Declined::Reflow`, so the operator meets a specific
    // sentence rather than a blanket one, and the sentence stays the engine's.
    let request = reflow_request(doc.doc(), page, alignment, width);
    let decline = doc.host().funnel.decline;
    vector_edit(doc, ("reflow-block", page, 1), Scope::Document, |session| {
        session
            .text_mut()
            .reflow_block(page, block, &request)
            // **The engine's own refusal, worded** — O127, defect 3.
            //
            // `funnel::vector_edit`'s error arm traces `detail={error}` and
            // shows `Declined::EditRefused`: *"That change was refused, and the
            // document is unchanged."* Nine words, no cause, no remedy — and
            // reflow has four engine-side causes with four different next
            // steps. An operator told only that something was refused has been
            // given the fact he already had.
            //
            // `inspect_err` rather than a `match` around the funnel, and the
            // ordering is what makes it work: `vector_edit` takes the decline
            // floor *before* running this closure, so the slot is empty when
            // this line writes to it — and `BeforeTheVerb::refused` only fills
            // the slot `if slot.is_none()`, so this specific sentence survives
            // and the generic one stands aside. That mechanism is `floor`'s
            // documented purpose (*"unless the verb already said something
            // better"*); this is the first verb to use it.
            .inspect_err(|error| {
                decline(Declined::Reflow(reflow_refusal(error)));
            })
            .map(|report| {
                applied = true;
                reflow_notes(page, block, alignment, width, report)
            })
    });
    applied
}

/// The reflow request for `page`, carrying its cropbox so overflow is disclosed.
pub(super) fn reflow_request(
    doc: &OpenDoc,
    page: usize,
    alignment: Option<BlockAlignment>,
    width: Option<f64>,
) -> ReflowRequest {
    // **The cropbox is supplied, and supplying it is the whole of the overflow
    // disclosure.**
    //
    // `ReflowRequest::page_cropbox` defaults to `None`, which means *"do not
    // check whether the re-wrapped block runs off the page"* — and a shell that
    // takes that default has silently declined a rule-4 disclosure it was
    // offered for free. Re-wrapping can only ever ADD lines when it narrows a
    // block, and lines are added downward, so *"your paragraph now ends below
    // the bottom of the sheet"* is a real outcome the operator cannot see from
    // a canvas that has scrolled.
    //
    // ⇒ It is the same argument the engine makes for its own disclosures and
    // the same shape as every other one this shell forwards: render normally,
    // report separately. The report arrives in `report.disclosures` and goes to
    // the status line verbatim.
    let request = ReflowRequest::new()
        .with_alignment_opt(alignment)
        .with_wrap_width_opt(width);
    match doc.pages.get(page) {
        Some(page_ref) => request.with_page_cropbox(page_ref.crop_box),
        // A page index this document does not have. The reflow below will
        // refuse it by name; declining to guess a cropbox is what keeps the
        // refusal ABOUT the missing page rather than about a rectangle this
        // shell invented for it.
        None => request,
    }
}

/// Trace an applied reflow and return its status-line notes, a no-change sentence first.
fn reflow_notes(
    page: usize,
    block: usize,
    alignment: Option<BlockAlignment>,
    width: Option<f64>,
    report: ReflowApplyReport,
) -> Vec<String> {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            // `-applied`, per the convention `forms::import_data`
            // records: the funnel writes its own bare-named line for
            // the same edit and `.last()` would read that one.
            "reflow-block-applied page={page} block={block} lines={}->{} \
             justified={} height_delta={:.2} alignment={alignment:?} width={width:?}",
            report.lines_before, report.lines_after, report.justified_lines, report.height_delta
        )
    });
    let mut notes = report.disclosures;
    // A reflow that changed nothing is a correct outcome — the
    // paragraph already fitted — and reads as a failure without a
    // sentence. It leads, because the engine's own notes are
    // always present and would otherwise be all he reads.
    if alignment.is_some() && report.lines_before == 1 {
        notes.insert(0, crate::text::textedit::align_single_line().to_owned());
    } else if alignment.is_none() && report.lines_before == report.lines_after {
        notes.insert(0, crate::text::textedit::reflow_unchanged().to_owned());
    }
    notes
}
