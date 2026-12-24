//! # `actions::textcommit` — **committing an edit to text that is already
//! on the page**
//!
//! One verb: [`commit_text_edit`], the body of `Action::CommitTextEdit`.
//!
//! ## Why this is its own file
//!
//! The application's `Action` match is a **router**: almost every arm in it names a
//! function somewhere else and gets out of the way — *"the arm routes; it does
//! not compute"*, as that module's own header puts it. This verb cannot be an
//! arm of that shape. It plans the edit, traces the plan's disposition, gathers
//! a page-level form report **before** the mutation because of a borrow, reads
//! the edited line's position either side of the mutation for the same reason,
//! copies one fact out of the plan so a closure can take the rest by reference,
//! classifies the engine's refusal, and appends two independent disclosure
//! sources to the report. Seven decisions, none of which is *"which verb is
//! this?"*. So it lives here, and the arm in `apply.rs` is a single call with
//! the variant's four fields.
//!
//! ## What is NOT here, and why
//!
//! `Action::CommitAddText` and `Action::CommitTextAnnot` are elsewhere. They look
//! adjacent — all three end in text on a page — but they are different
//! subjects with different failure modes: adding a run cannot destroy content
//! that was already there, and a text *annotation* never touches the content
//! stream at all. This module is specifically about **replacing** what a
//! producer authored, which is the case where an over-eager plan silently
//! loses a drawing's labels. `crate::plan` carries that argument
//! in full; this module routes to it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/actions/textcommit.md`.

use pdfcer_gui_base::opendoc::OpenDoc;

use super::Host;

/// What the operator typed into which run.
pub struct Typed<'a> {
    pub page: usize,
    pub run: usize,
    pub original: &'a str,
    pub replacement: &'a str,
}

/// **Replace a run of text that is already on the page.** With `workarounds`
/// the engine applies the workaround it offers when the exact edit is refused,
/// and the report says which one it used.
pub fn commit_text_edit(
    host: Host,
    doc: &mut OpenDoc,
    typed: &Typed<'_>,
    reface: Option<&pdfcer_gui_base::editmodel::reface::Reface>,
    workarounds: bool,
) {
    let &Typed {
        page,
        run,
        original,
        replacement,
    } = typed;
    if let Some(reface) = reface
        && super::reface::try_commit(host, doc, page, run, original, replacement, reface)
    {
        return;
    }
    let plan = planned(doc, typed, workarounds);
    let reason = plan.reason;
    // Gathered before the edit: it borrows the decomposition cache, and the
    // funnel takes `&mut OpenDoc`. `report::PageLevelForms` says why.
    let page_forms = crate::report::PageLevelForms::of(doc);
    // O213's oracle: the line's left edge before and after the edit;
    // `report::read_line` carries the argument.
    let before_line = crate::report::read_line(doc, page, run);
    // The funnel returns `()`; the epoch advances only on a granted edit.
    let epoch_before = doc.edit_epoch;
    host.text.run(doc, "edit-text", page, 1, |session| {
        // `Plan::attempt` owns the order: the line request, then the narrowed one.
        let (result, tier) = plan.attempt("commit", |request| {
            session.text_mut().edit_text(request, &plan.options)
        });
        // O140: the refusal is classified inside the closure, so the funnel's
        // decline floor keeps the classified sentence over its generic one.
        result
            .inspect_err(|error| {
                (host.edit_text_refused)(page, run, plan.reached_one_operator(tier), error);
            })
            .map(|report| notes(page, run, workarounds, reason, &page_forms, &report))
    });
    crate::report::trace_left_edge(
        page,
        run,
        doc.edit_epoch != epoch_before,
        before_line,
        crate::report::read_line(doc, page, run),
    );
}

/// The plan for `typed`, laddered for workarounds when they are allowed, and
/// traced as `text-edit-plan`.
fn planned(doc: &OpenDoc, typed: &Typed<'_>, workarounds: bool) -> crate::Plan {
    let &Typed {
        page,
        run,
        original,
        replacement,
    } = typed;
    let mut plan = crate::plan(doc, page, run, original, replacement);
    if workarounds {
        let options = plan
            .options
            .with_workarounds(pdfcer_core::text_edit::WorkaroundPolicy::Apply);
        plan.options = crate::installed::laddered(doc, options);
    }
    let reason = plan.reason;
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        // It names the disposition AND the reason: a build reverted to
        // `EditOptions::default()` emits the same `edit-text` line, and only
        // this one carries the value such a build gets wrong.
        format!(
            "text-edit-plan page={page} run={run} disposition={:?} reason={reason:?} \
             pinned={}",
            plan.options.disposition,
            plan.request.pinned_span.is_some()
        )
    });
    plan
}

/// The commit's disclosures: the engine's, the pinned-tail sentence, then the
/// remedy for shared content (appended after the engine's sentence, never
/// rewording it). Traces the shared-content fan-out and the workaround.
fn notes(
    page: usize,
    run: usize,
    workarounds: bool,
    reason: pdfcer_gui_base::editmodel::disposition::Reason,
    page_forms: &crate::report::PageLevelForms,
    report: &pdfcer_core::text_edit::EditReport,
) -> Vec<String> {
    crate::report::trace_target(page, run, report);
    trace_workaround(page, run, workarounds, report);
    let mut notes = report.disclosures.clone();
    if reason.pins_the_tail() {
        notes.push(crate::text::textedit::pinned_tail_disclosure(reason));
    }
    notes.extend(page_forms.remedy_for(report));
    notes
}

/// `edit-text-workaround`: whether the commit allowed a workaround, the one the
/// engine used (`none` when the exact edit went through), and the face its
/// replacement-face ladder picked (`face=none` when it picked none).
fn trace_workaround(
    page: usize,
    run: usize,
    allowed: bool,
    report: &pdfcer_core::text_edit::EditReport,
) {
    if !allowed {
        return;
    }
    crate::diag::trace(|| {
        let (label, exact) = report.workaround.as_ref().map_or(("none", 1), |u| {
            (u.workaround.label(), u8::from(u.workaround.is_exact()))
        });
        let picked = report.fallback.as_ref().and_then(|f| f.chosen_by.as_ref());
        let (face, rung) = picked.map_or_else(
            || ("none".to_owned(), "none".to_owned()),
            |m| (m.face.clone(), m.rung.to_string()),
        );
        format!(
            "edit-text-workaround page={page} run={run} used={label} exact={exact} \
             face={face} rung={rung}"
        )
    });
}
