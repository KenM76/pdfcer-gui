//! # `app::actions::funnel` — **the one place an edit passes through**
//!
//! `vector_edit`, and nothing else. Every verb in this shell that changes a
//! document calls it, and what it owns is the four-step protocol each of them
//! would otherwise write out again: cancel the render worker, take the session,
//! run the edit, and on success bump the epoch, invalidate the caches and carry
//! the disclosures to the status row.
//!
//! ## Why it is its own file
//!
//! [`super::apply`] answers *"which module handles this action?"* — it is a
//! router, and it grows when a verb is added. This answers *"what happens
//! around any edit?"* — it is a protocol, and it grows when the protocol
//! changes, which is roughly never. Two subjects, two rates of change, so two
//! files.
//!
//! [`vector_edit`] stays `pub(super)` and `apply` re-exports it, so a sibling
//! still reaches it as `apply::vector_edit`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/actions/funnel.md`.

use std::sync::Arc;

use pdfcer_core::edit::EditSession;

use super::{EditDisclosure, record_edit_disclosure};
use crate::app::state::OpenDoc;

/// **How much of the document this edit could have changed** —
/// `OPERATOR_REQUESTS.md` O74.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EditScope {
    /// **Anything might have changed**, which is the honest answer for every
    /// verb that has not been examined, and remains the answer for most of
    /// them. [`vector_edit`] uses this, so a call site that knows nothing
    /// about this enum behaves exactly as it did before the enum existed.
    Document,
    /// **Only this page's CONTENT changed**, and the caller has established it
    /// as a property of the verb rather than as an observation.
    ///
    /// Note the word *content*. A verb may narrow to a page and still be
    /// caught by the `bump_all` that `pages::resync` raises when the page
    /// SET moved — the two are independent, and the resync runs after this, so
    /// a narrowed verb that unexpectedly renumbered is still covered.
    Page(usize),
}

/// The document-scoped funnel, and the one ~78 call sites use.
pub(super) fn vector_edit<E: std::fmt::Display + crate::app::unlock::Refusal>(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    vector_edit_scoped(doc, label, page, operands, EditScope::Document, edit);
}

/// [`vector_edit`] as a feature crate's host `edit` pointer names it.
pub(super) fn host_edit<E: std::fmt::Display + crate::app::unlock::Refusal>(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: &mut dyn FnMut(&mut EditSession) -> Result<Vec<String>, E>,
) {
    vector_edit(doc, label, page, operands, |session| edit(session));
}

/// [`vector_edit_on_page`] as a feature crate's host `edit_on_page` pointer
/// names it.
pub(super) fn host_edit_on_page<E: std::fmt::Display + crate::app::unlock::Refusal>(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: &mut dyn FnMut(&mut EditSession) -> Result<Vec<String>, E>,
) {
    vector_edit_on_page(doc, label, page, operands, |session| edit(session));
}

/// This funnel as the pointers a feature crate's verbs call
/// (`pdfcer_gui_measure::funnel`), for a crate whose refusals are `E`.
pub(super) const fn funnel<E: std::fmt::Display + crate::app::unlock::Refusal>()
-> pdfcer_gui_measure::funnel::Funnel<E> {
    pdfcer_gui_measure::funnel::Funnel {
        edit: host_edit::<E>,
        edit_on_page: host_edit_on_page::<E>,
        decline: crate::app::status::decline::record_declined,
        within_undo_depth: super::foldeach::within_undo_depth,
    }
}

/// This funnel as the OCR-layer and prepress verbs call it
/// (`pdfcer_gui_ocrdialog::funnel`), for verbs whose refusals are `E`.
pub(super) const fn scan_funnel<E: std::fmt::Display + crate::app::unlock::Refusal>()
-> pdfcer_gui_ocrdialog::funnel::Funnel<E> {
    pdfcer_gui_ocrdialog::funnel::Funnel {
        edit: host_edit::<E>,
        decline: crate::app::status::decline::record_declined,
        within_undo_depth: super::foldeach::within_undo_depth,
        fold_or_say: super::foldeach::fold_or_say,
    }
}

/// The same funnel, for a verb whose effect is confined to **one page's
/// content**.
pub(super) fn vector_edit_on_page<E: std::fmt::Display + crate::app::unlock::Refusal>(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    vector_edit_scoped(doc, label, page, operands, EditScope::Page(page), edit);
}

/// How long an edit waits for a background holder of the session to let go.
const SOLE_OWNER_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// Wait, up to [`SOLE_OWNER_WAIT`], until `session` has no other owner.
///
/// A worker that has just reported its result may still be unwinding its
/// clone when the result's edit arrives; refusing that edit outright loses
/// the work. A holder that keeps the session longer is refused with a decline.
fn wait_for_sole_owner(session: &Arc<EditSession>) {
    let sole = || Arc::strong_count(session) == 1 && Arc::weak_count(session) == 0;
    if sole() {
        return;
    }
    let started = std::time::Instant::now();
    while !sole() && started.elapsed() < SOLE_OWNER_WAIT {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "session-wait ms={} sole={}",
            started.elapsed().as_millis(),
            sole()
        )
    });
}

/// The session to ask a read-only question of, once a render in flight has
/// let go; `None` while something else still holds it.
pub(crate) fn session_to_ask(doc: &mut OpenDoc) -> Option<&mut EditSession> {
    doc.render_worker.cancel_and_wait();
    wait_for_sole_owner(&doc.session);
    Arc::get_mut(&mut doc.session)
}

fn vector_edit_scoped<E: std::fmt::Display + crate::app::unlock::Refusal>(
    doc: &mut OpenDoc,
    label: &str,
    page: usize,
    operands: usize,
    scope: EditScope,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    // An edit needs the session to itself, so a render in flight holds this frame
    // until the engine notices the cancel.
    let waiting = std::time::Instant::now();
    doc.render_worker.cancel_and_wait();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("edit-cancel-wait ms={}", waiting.elapsed().as_millis())
    });
    wait_for_sole_owner(&doc.session);
    let Some(session) = Arc::get_mut(&mut doc.session) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("{label}-refused page={page} n={operands} reason=session-borrowed")
        });
        crate::app::status::decline::record_session_busy();
        return;
    };
    // The floor under the refusal below, taken **before** the verb runs so
    // that the arm can tell the verb's own sentence from a stale one left by an
    // earlier gesture. See `decline::BeforeTheVerb`, which carries the whole
    // argument for why this is a take rather than a comparison, and why it is
    // what makes two presses two events.
    let floor = crate::app::status::decline::before_the_verb();
    // The commit's own cost on the UI thread, traced as `ms=`.
    let started = std::time::Instant::now();
    match edit(session) {
        Ok(mut disclosures) => {
            // Ce dimensions that followed an anchor changed without being
            // selected, so every edit owes them a sentence.
            disclosures.extend(crate::text::measure::anchors_followed(
                session.dimensions().last_anchor_resolutions(),
            ));
            // Nothing about a successful edit changes: whatever was live goes
            // back exactly as it was, and if the verb recorded something of its
            // own during the call, that stands.
            floor.granted();
            doc.edit_epoch = doc.edit_epoch.wrapping_add(1);
            // …and the per-page answer beside it (O74). `edit_epoch`
            // above keeps its exact meaning and every one of its readers is
            // untouched; this is the finer number the three per-page caches
            // read instead of throwing all of their entries away.
            //
            // Note the ordering with `pages::resync` below: a narrowed verb
            // that unexpectedly moved the page SET is still caught, because
            // resync raises its own `bump_all` on `renumbered`. So the failure
            // mode of narrowing a verb wrongly is bounded — it can be wrong
            // about *content*, never about *which sheet an index names*.
            match scope {
                EditScope::Document => doc.page_epochs.bump_all(),
                EditScope::Page(p) => doc.page_epochs.bump(p),
            }
            // Stamped in the SAME statement group as the bump, because the
            // two are one fact — *the document changed, at this moment* — and a
            // second place that set one without the other would produce a
            // "catching up" line measured from the wrong edit. `OPERATOR_REQUESTS.md`
            // O63; see `OpenDoc::page_is_catching_up`.
            doc.last_edit_at = Some(std::time::Instant::now());
            // The texture is NOT dropped here. Dropping it is what the
            // operator reported as *"the page goes blank and flashes after
            // every change."*
            //
            // `doc.page_texture = None` does two jobs: it makes `app::settle`
            // notice the edit, and it takes the picture off the screen. Only the
            // first is wanted; the second puts an empty page in front of the
            // operator between every edit and its raster.
            //
            // `OpenDoc::page_texture_epoch` carries the third term the strip
            // cache always had, so settle gets its "no" from the epoch and the
            // stale raster stays up until the new one lands — which
            // `OpenDoc::rasterize`'s docs already promise for a slow render.
            //
            // A page-SET change is different: there the stale raster is a
            // picture of another sheet, and `pages::resync` drops it on exactly
            // that condition.
            // **Step 5, for the page verbs** — see `super::pages`' header,
            // which carries the whole argument and the table of what each kind
            // of edit invalidates.
            //
            // Here rather than in the four page arms, because `Action::Undo`
            // and `Action::Redo` come through this same function and run those
            // same engine commands **backwards**: an undone page delete puts
            // sheets back, and an arm-side resync could not see it. A
            // consequence every document change must have belongs at the one
            // place every document change already passes through — here.
            //
            // It is self-describing rather than told — it compares the page
            // vector it has against the one the session now reports — so an
            // edit that touched no page costs one page-tree walk and one `Vec`
            // comparison, per operator gesture, and does nothing else.
            super::pages::resync(doc);
            // Measured now, while the session is still exclusive: a render
            // started later this frame would make the per-frame measurement
            // miss, and the page model would be rebuilt once for the epoch and
            // again for the digest. An edit that leaves the page's content alone
            // (a markup) then rebuilds nothing.
            doc.refresh_content_generation();
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "{label} page={page} n={operands} epoch={} ms={} disclosures={}",
                    doc.edit_epoch,
                    started.elapsed().as_millis(),
                    if disclosures.is_empty() {
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        "none".to_owned()
                    } else {
                        disclosures.join(" | ")
                    }
                )
            });
            // Surfaced as well as traced — see this function's "The
            // disclosures" section. Stamped with the epoch bumped above: the
            // revision on screen from now until the next edit, so an undo
            // retires the sentence by moving past it.
            //
            // AFTER the trace, which is what lets the list travel by MOVE
            // rather than by clone: `crate::diag::trace` runs its closure only
            // when `PDFCER_DIAG` is set, and that closure only *borrows*
            // `disclosures` to join it. Recording first would have meant
            // cloning a vec on every edit to keep both readers fed.
            record_edit_disclosure(if disclosures.is_empty() {
                // The overwhelmingly common case: the surgery expressed the
                // operator's request without changing anyone's form, so there
                // is nothing to disclose and the previous edit's sentence —
                // already stale by its epoch — is dropped outright.
                None
            } else {
                Some(EditDisclosure {
                    epoch: doc.edit_epoch,
                    notes: disclosures,
                })
            });
        }
        // A refusal is the engine's, and it is structured. Reporting it and
        // leaving the document alone is the whole response here. That is a
        // *scope* statement, not an absence of anywhere to speak:
        // `app::status` draws the `Ok` arm's disclosure list.
        //
        // A refusal is deliberately not routed to it, because the two are
        // different acts. A disclosure is **after the fact** — the edit
        // happened, and the operator is owed the part they cannot see. A
        // refusal is a **decline**: nothing happened, and the sentence has to
        // arrive while the operator still believes it did. Sharing one slot
        // would mean an undone gesture and a completed one wearing the same
        // wording in the same place, which is worse than the trace-only state
        // it replaced. That is `FEATURES.md`'s "Worded decline" row, and this
        // arm is where its decision about wording and placement lands.
        //
        // **The decline channel** — `OPERATOR_REQUESTS.md` O116 — is that
        // decision: `⊗`, one sentence, no cause named. Without it the reachable
        // state on an ordinary CAD drawing is silence: the operator arms
        // Edit ▸ Edit text, places a caret, types, commits, the engine refuses
        // a symbolic font it cannot re-encode, and **nothing appears**. That is
        // this project's founding defect class.
        //
        // Three things about `floor.refused()` rather than a bare record, each
        // argued at length on `decline::BeforeTheVerb`:
        //
        // 1. **The verb speaks first.** Six recorders fire from *inside* the
        //    closure above, so their sentence is already in the slot when this
        //    arm runs. The floor yields to it — a decline that names a remedy
        //    beats one that names nothing.
        // 2. **A stale sentence does not count as the verb speaking**, because
        //    the slot was taken before the call. Two canvas gestures in a row
        //    reach that state: `decline::retire` runs at the dispatcher and a
        //    canvas-raised `Action` never passes through it.
        // 3. **Two presses are two events.** The take is what delivers it;
        //    there is no "already shown" gate anywhere on this path.
        //
        // Note also that `EditError` is `Display` output — diagnostic prose an
        // error writes about itself — and `check-ui-strings.sh`'s exclusion 3
        // says in as many words that this exclusion "is not permission to
        // route UI text through an error type". So wording a decline is
        // catalog work in `text/`, not a `format!` of this value: the sentence
        // is `crate::text::status::edit_declined_by_engine`, it names no cause
        // because `EditError` exposes no coarse discriminant a front end may
        // switch on, and **the trace line below keeps the engine's own words
        // unchanged**. Two audiences, two lines, one event — whoever is reading
        // `PDFCER_DIAG` wants §9.6.6.4, and the operator wants to know their
        // drawing is intact.
        Err(error) => {
            // An encryption refusal names its cause's remedy; `refused`
            // yields to it.
            crate::app::unlock::record(doc, &error);
            floor.refused();
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("{label}-refused page={page} n={operands} detail={error}")
            });
        }
    }
}

// ---------------------------------------------------------------------------
// Undo and redo — one function, one direction parameter
// ---------------------------------------------------------------------------
