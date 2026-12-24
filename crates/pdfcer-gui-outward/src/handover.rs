//! # `handover` — the two halves of handing the document to Acrobat
//!
//! `OPERATOR_REQUESTS.md` **O122**. Two functions and one ordering.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-outward/handover.md`.

use pdfcer_gui_base::acrobat::{self, Prompt, Viewer};
use pdfcer_gui_base::acrobatprompt::Outcome;
use pdfcer_gui_base::editdisclosure::record_note;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::text::acrobat as t;
use pdfcer_gui_shelldialogs::dirty;

/// What handing the document over needs from the app.
pub trait HandoverHost {
    /// The Acrobat this machine has, if any.
    fn viewer(&self) -> Option<Viewer>;
    /// The active document's slot.
    fn status(&self) -> &Status;
    /// Raise the Open in Acrobat question.
    fn ask(&mut self, prompt: Prompt, viewer: Viewer, edits: u64, file: String);
    /// Whether the question was cancelled since the last call.
    fn take_cancelled(&mut self) -> bool;
    /// The question's answer, once given.
    fn take_answer(&mut self) -> Option<(Outcome, Viewer)>;
    /// Save `doc` over its file through the app's one save verb.
    fn save_in_place(&self, doc: &OpenDoc) -> bool;
    /// Close the active document.
    fn close_document(&mut self);
}

/// `Action::OpenInAcrobat` — ask, and do nothing else.
pub fn ask(h: &mut impl HandoverHost) {
    let Some(viewer) = h.viewer() else {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "acrobat-declined reason=no-viewer".to_owned()
        });
        return;
    };
    let Status::Open(doc) = h.status() else {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "acrobat-declined reason=no-document".to_owned()
        });
        return;
    };

    // `save::has_a_file` and `save::has_unsaved_edits` — the two
    // predicates this crate already has, asked here rather than answered
    // again. `OPERATOR_REQUESTS.md` O65 is the rule: *"does this document
    // have unsaved edits?"* has exactly one answer in this crate, and a
    // second written here would be one more thing to keep in step with the
    // tab strip's unsaved marker.
    let prompt = acrobat::prompt_for(dirty::has_a_file(doc), dirty::has_unsaved_edits(doc));
    // Measured from the last SAVE rather than from zero, for
    // `dialogs::unsaved::ask_for`'s reason: *"you have 12 unsaved changes"*
    // after saving eleven of them is a true count of the wrong thing.
    let edits = dirty::unsaved_edit_count(doc);
    // The file NAME, not the path — see the dialog's `file` field.
    let file = doc.path.file_name().map_or_else(
        || doc.path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );

    h.ask(prompt, viewer, edits, file);
}

/// Drain the Open-in-Acrobat answer and carry it out.
pub fn resume(h: &mut impl HandoverHost) {
    if h.take_cancelled() {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // Traced, because a cancel and a question nobody answered
            // leave the screen in exactly the same state — the document
            // where it was — and a driven check cannot tell them apart by
            // looking.
            "acrobat-cancelled".to_owned()
        });
        return;
    }
    let Some((Outcome::Proceed, viewer)) = h.take_answer() else {
        return;
    };
    let Status::Open(doc) = h.status() else {
        // The document went away between the question and the answer —
        // reachable only by a second window acting in the same frame, and
        // handled rather than assumed away.
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "acrobat-abandoned reason=no-document".to_owned()
        });
        return;
    };

    // 1 — SAVE, if there is anything to save. A failure stops everything;
    // see this module's header.
    let epoch = doc.edit_epoch;
    if dirty::has_unsaved_edits(doc) && !h.save_in_place(doc) {
        // `save_in_place` has already recorded its own failure sentence
        // on the DECLINE row. This one goes on the disclosure row and says
        // what did **not** follow from it — which is the part the operator
        // is waiting to find out, and which the save verb has no way to
        // know because it does not know why it was called.
        //
        // The epoch is the CURRENT one, per `record_note`'s contract: the
        // sentence stands until the next real edit moves past it, which is
        // what retires it without anything having to remember to.
        record_note(epoch, t::save_failed());
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "acrobat-abandoned reason=save-failed".to_owned()
        });
        return;
    }
    // Re-read after the save. `save_in_place` takes `&self` and the
    // engine's write verb changes nothing about the session, so the path
    // cannot have moved — but reading it once, here, is what makes the
    // launch and the save provably about the same file.
    let path = doc.path.clone();
    launch_then_close(h, epoch, &viewer, &path);
}

/// Steps 2 and 3: launch `viewer` on the saved `path`, then close.
fn launch_then_close(
    h: &mut impl HandoverHost,
    epoch: u64,
    viewer: &Viewer,
    path: &std::path::Path,
) {
    // 2 — LAUNCH, before the close. See this module's header.
    if let Err(error) = acrobat::launch(&acrobat::windows::Windows, viewer, path) {
        record_note(epoch, t::launch_failed(&error.to_string()));
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("acrobat-launch-failed detail={error:?}")
        });
        return;
    }
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "acrobat-launched edition={:?} source={:?} file={path:?}",
            viewer.edition, viewer.source
        )
    });

    // The receipt is stamped BEFORE the close, with the epoch that is
    // still current, because after the close there is no document and no
    // epoch to stamp it with. It is the one sentence in this sequence that
    // reports a success, and it is worth having: the document disappearing
    // is unambiguous once you know it was going to, and this is the line
    // that says it did what it said it would.
    record_note(epoch, t::handed_over(viewer));

    // 3 — CLOSE. pdfcer gives the file up, which is the operator's own
    // instruction and the reason the window existed.
    h.close_document();
}
