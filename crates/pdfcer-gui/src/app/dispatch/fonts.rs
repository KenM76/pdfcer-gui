//! # `app::dispatch::fonts` — the Tools tab's font commands
//!
//! ## The seam, and why it is a subject rather than a size
//!
//! Both commands here open a **confirmation window over a plan**, and both can
//! answer *"there is nothing to do"* — which is what gives them a dispatch shape
//! nothing else in this shell has. Every other window-opening arm is one line,
//! `self.dialogs.open_x(&self.status)`, because a document is the only input
//! and opening always succeeds. These two **decline with a sentence**, and a
//! decline that is not recorded is an operator pressing a button and seeing
//! nothing happen.
//!
//! They are otherwise mirror images, and the asymmetry is worth stating
//! because it explains why only one of them depends on a preference:
//! **embedding needs an operand from outside the document** — a font file on
//! the operator's disk, found through a folder list they maintain, because
//! `EmbedRequest::supplied` is a donor map the *caller* resolves and the engine
//! never searches a disk itself — and **removal needs none**, since it deletes
//! what the document already carries.
//!
//! ## The harness seam lives here, not in the preference
//!
//! [`folders`] appends a directory named by an environment variable
//! (`pdfcer_gui_textedit::installed::search`), so
//! `ui-verify` can supply the one input an operator supplies through Settings
//! without the harness rewriting `userdata/preferences.txt` — a file that
//! belongs to whoever is running the build, and that a check has no business
//! editing. It is the same seam `PDFCER_DIAG_SAVE_PATH` is, for the same reason
//! `save_copy`'s header gives: the alternative is a check that mutates
//! persisted state and leaves it mutated.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/fonts.md`.

use std::path::PathBuf;

use crate::app::prefs::Prefs;
use crate::app::state::Status;
use crate::dialogs::DialogsState;

/// Whether this file owns `id`.
#[must_use]
pub(crate) fn handles(id: &str) -> bool {
    // ui-text-exempt: registered command ids, never displayed.
    matches!(id, "tools.embed_fonts" | "tools.unembed_fonts")
}

/// Where pdfcer may look for a donor font on this run.
#[must_use]
pub(crate) fn folders(prefs: &Prefs) -> Vec<PathBuf> {
    pdfcer_gui_textedit::installed::search(prefs, prefs.use_os_fonts)
}

/// Dispatch a font command.
pub(crate) fn dispatch(id: &str, dialogs: &mut DialogsState, status: &Status, prefs: &Prefs) {
    // The epoch is read before a window is built, so a decline is stamped with
    // the revision the operator is looking at. Nothing here edits, so it cannot
    // move underneath.
    let Status::Open(doc) = status else {
        return;
    };
    let epoch = doc.edit_epoch;
    // ui-text-exempt: registered command ids, never displayed.
    let (declined, detail) = match id {
        "tools.embed_fonts" => {
            let folders = folders(prefs);
            let note = dialogs.open_embed_fonts(status, &folders);
            (
                note,
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("embed-fonts-declined folders={}", folders.len()),
            )
        }
        // **`tools.unembed_fonts` needs its confirmation window**, because
        // most of what unembedding costs is invisible on the canvas — a broken
        // PDF/A claim, an invalidated signature, a renamed font, and a byte
        // saving an incremental save will not actually deliver.
        // `pdfcer_gui_fontembed::dialogs::unembed` is that window and the only place those are stated
        // before the press.
        //
        // => A blocker that names a SURFACE THAT DOES NOT EXIST is the reliable
        // kind, and worth preferring when one is written: it cannot go stale by
        // accident, because nothing makes a window appear except somebody
        // building one. A blocker that names an engine capability can expire
        // silently the moment the engine ships it.
        "tools.unembed_fonts" => (
            dialogs.open_unembed_fonts(status),
            // ui-text-exempt: diagnostic trace, never displayed.
            "unembed-fonts-declined".to_owned(),
        ),
        _ => return,
    };
    if let Some(note) = declined {
        crate::diag::trace(|| format!("{detail} detail=nothing-to-open"));
        crate::app::actions::record_note(epoch, note);
    }
}
