//! # `dialogs::redact::commit` — sending the redacted bytes where he chose
//!
//! The two in-document destinations leave through the ACTION FUNNEL rather
//! than being performed here: they change the open document, so they need the
//! render worker cancelled, the session taken, `edit_epoch` bumped and the
//! page set resynced, which is `vector_edit`'s job and no dialog draw's. The
//! window then CLOSES and the funnel's edit disclosure reports the outcome; a
//! sentence written here would be a prediction, and false on the path where
//! the action failed.

use std::path::PathBuf;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::editactions::RedactAction;

use super::destination::Destination;
use super::{Phase, PreparedRedaction, RedactDialog, WriteRefusal, residual_lines, suggested_path};
use crate::host::Host;
use crate::redact::{ResidualAcknowledgement, Staging};
use crate::text::redact as t;

impl RedactDialog {
    /// **Send the redacted bytes to the destination the operator chose.**
    pub(super) fn commit(&mut self, actions: &mut Vec<Action>, host: Host) {
        let Phase::Prepared(prepared) = &self.phase else {
            return;
        };
        if self.destination.stages() {
            stage(actions, prepared.report.marks_applied);
            self.close_requested = true;
            return;
        }
        let acknowledgement = if self.residuals_acknowledged {
            ResidualAcknowledgement::Given
        } else {
            ResidualAcknowledgement::Withheld
        };
        // Before the path match below, which chooses a FILE: this destination
        // writes none, and falling into that match would ask for one.
        if self.destination == Destination::OpenDocumentNow {
            match apply_now(prepared, acknowledgement, actions) {
                Ok(()) => self.close_requested = true,
                Err(refusal) => self.phase = Phase::WriteFailed(refusal),
            }
            return;
        }
        let Some(target) = self.target(host) else {
            return;
        };
        let replaced = self.destination == Destination::ReplaceOriginal;
        self.phase = write(prepared, target, acknowledgement, replaced);
    }

    /// The file to write, or `None` when nothing is to be written.
    fn target(&self, host: Host) -> Option<PathBuf> {
        match self.destination {
            // Answered in `commit` and returned; spelled rather than `_` so
            // another destination is a compile error here rather than a file
            // written to the wrong place.
            Destination::OpenDocument | Destination::OpenDocumentNow => None,
            // No picker: consent for this path was taken in words, at the
            // radio and the third checkbox, before the click.
            Destination::ReplaceOriginal => Some(self.source.clone()),
            // `None` when cancelled or there is no picker: the prepared bytes
            // and the control are still there, the marks are untouched, and a
            // cancelled save is a complete outcome that needs no sentence.
            Destination::NewFile => {
                (host.pick_save_path)(&suggested_path(&self.source), t::save_dialog_title())
            }
        }
    }
}

/// Arm the removal for the next save.
fn stage(actions: &mut Vec<Action>, marks: u64) {
    actions.push(Action::Redact(RedactAction::Pending(Staging::Stage)));
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        //
        // `marks=` is the number shown at consent; the funnel's
        // `redact-staged` records what the engine's staging preview then
        // measured, so a drift between the two shows as a disagreement.
        format!("redact-apply-deferred marks={marks}")
    });
}

/// Replace the open document with the prepared one, now.
///
/// The prepared BYTES are carried rather than re-derived: they already passed
/// `proof::prove`, and re-preparing would be a second, separately verified
/// removal that could disagree. `to_verified_document` raises the same two
/// refusals on the same gates as `write_to`, so an unacknowledged residual
/// behaves identically for a file and the open document.
fn apply_now(
    prepared: &PreparedRedaction,
    acknowledgement: ResidualAcknowledgement,
    actions: &mut Vec<Action>,
) -> Result<(), WriteRefusal> {
    let marks = prepared.report.marks_applied;
    let pages = prepared.report.pages_redacted;
    let size = prepared.byte_len();
    match prepared.to_verified_document(acknowledgement) {
        Ok(document) => crate::redact::park_applied_document(document),
        Err(refusal) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("redact-apply-now-failed detail={refusal}")
            });
            return Err(refusal);
        }
    }
    actions.push(Action::Redact(RedactAction::ApplyNow {
        marks: marks as usize,
        pages,
    }));
    crate::diag::trace(move || {
        // ui-text-exempt: diagnostic trace, never displayed.
        //
        // `bytes=` is a LENGTH: `PreparedRedaction`'s hand-written `Debug`
        // keeps a redacted document out of logs, and formatting the buffer
        // here would defeat it from the other side.
        format!("redact-apply-now marks={marks} pages={pages} bytes={size}")
    });
    Ok(())
}

/// Write the file and name the phase it leaves the window in.
fn write(
    prepared: &PreparedRedaction,
    target: PathBuf,
    acknowledgement: ResidualAcknowledgement,
    replaced: bool,
) -> Phase {
    let residuals = residual_lines(prepared).len();
    let regions = prepared.report.marks_applied;
    let pages = prepared.report.pages_redacted;
    match prepared.write_to(&target, acknowledgement) {
        Ok(_) => Phase::Written {
            path: target,
            replaced,
            regions,
            pages,
            residuals,
        },
        Err(refusal) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("redact-write-failed path={target:?} detail={refusal}")
            });
            Phase::WriteFailed(refusal)
        }
    }
}
