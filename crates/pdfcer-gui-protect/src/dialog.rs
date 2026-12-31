//! # `dialog` — the window behind **Encrypt…** and **Permissions…**
//!
//! `OPERATOR_REQUESTS.md` **O119**, approved 2026-09-04: *"yes add encryption
//! and permissions"*, under the standing instruction *"Always add new features.
//! never ask. just do."*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-protect/dialog.md`.

use std::path::PathBuf;

use crate::job::{
    Job, Passwords, PrepareFailure, Refusal, Standing, Task, always_granted, prepare,
    suggested_path,
};
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::secret::Secret;
use pdfcer_model::crypto::PermissionBit;

use crate::PickSave;
use crate::text::protect as t;
use crate::text::protectdestcopy as tp;

mod form;

// ---------------------------------------------------------------------------
// Named regions
//
// Matched LITERALLY by `tools/ui-verify`, so renaming one silently un-aims the
// check that measures it — `pdfcer_gui_redact::dialogs::redact`'s block records why a
// dialog needs these when a ribbon control gets its rect for free.
// ---------------------------------------------------------------------------

/// The whole window.
const REGION_DIALOG: &str = "protect-dialog"; // ui-text-exempt: trace region name, never displayed

/// The read-back of what the document says today — §1's first section.
const REGION_STANDING: &str = "protect-standing"; // ui-text-exempt: trace region name, never displayed

/// The signed refusal, declared **only while it is on screen** — so its presence
/// in a trace is evidence about the document rather than about the build.
const REGION_SIGNED_REFUSAL: &str = "protect-signed-refusal"; // ui-text-exempt: trace region name, never displayed

/// The permissions-advisory disclosure — O119's first.
const REGION_ADVISORY: &str = "protect-advisory"; // ui-text-exempt: trace region name, never displayed

/// The owner-password note — O119's third. Declared only while the job needs it.
const REGION_OWNER_NOTE: &str = "protect-owner-note"; // ui-text-exempt: trace region name, never displayed

/// The *replace the original* destination choice, declared only while the
/// document has an original to replace.
const REGION_DESTINATION_REPLACE: &str = "protect-destination-replace"; // ui-text-exempt: trace region name, never displayed

/// The extra acknowledgement, declared only while it is being asked for.
const REGION_OVERWRITE_ACK: &str = "protect-overwrite-ack"; // ui-text-exempt: trace region name, never displayed

/// The control that commits.
const REGION_CONFIRM: &str = "protect-confirm"; // ui-text-exempt: trace region name, never displayed

/// Height kept clear below the scrolling body for the button row.
const FOOTER_RESERVE: f32 = 96.0;

/// The least height the scrolling body may be given.
const BODY_FLOOR: f32 = 160.0;

/// Where one protect transaction has got to.
#[derive(Debug)]
enum Phase {
    /// The form is being filled in. Nothing has been computed and nothing has
    /// been written.
    ///
    /// Unlike the redaction dialog there IS a *ready* state here, and the
    /// asymmetry is not an oversight. That dialog runs the whole removal on
    /// open so the numbers on screen are measurements of the exact bytes that
    /// will be written; this one **cannot**, because what it would compute
    /// depends on passwords the operator has not typed yet. There is nothing to
    /// measure until the form is complete.
    Filling,
    /// The document itself is out of scope, and the window says why instead of
    /// drawing a form.
    Refused(Refusal),
    /// The bytes reached the path.
    Written {
        /// Where the operator put it.
        path: PathBuf,
        /// Whether that path was the document that is open.
        ///
        /// Carried rather than re-derived by comparing paths later, exactly as
        /// `pdfcer_gui_redact::dialogs::redact::Phase::Written` carries it: the sentence
        /// must describe **what happened**, and it is the difference between
        /// two sentences that say opposite things about the window the operator
        /// is looking at.
        replaced: bool,
        /// Which job produced them, for the outcome sentence.
        job: Job,
    },
    /// The engine, the file system or the owner password refused. The form is
    /// still behind it — see [`ProtectDialog::body`].
    Failed(String),
}

/// **Where the protected document goes.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Destination {
    /// A new file, chosen in the save picker. The default.
    NewFile,
    /// The document that is open, replaced in place.
    ///
    /// Offered only when the source is a real file on disk — a document created
    /// in this session has no original to replace, and a control meaning
    /// "replace nothing" is worse than an absent one.
    ReplaceOriginal,
}

/// The Encrypt / Permissions window.
pub struct ProtectDialog {
    /// Which ribbon control opened it. Decides the title, which jobs are
    /// offered, and which section the window opens on.
    task: Task,
    /// The document's own path, for the suggestion and for the replace branch.
    ///
    /// Captured on construction rather than read per frame, for
    /// `pdfcer_gui_redact::dialogs::redact`'s reason: nothing can change it while the
    /// dialog is open.
    source: PathBuf,
    /// **What the document said when the window opened.**
    ///
    /// Read once, at construction, and never re-read. That is deliberate: the
    /// read-back in §1 is a statement about the document the operator chose to
    /// act on, and a value re-read per frame would let the sentence under the
    /// heading change out from under the ticks that were seeded from it.
    standing: Standing,
    /// The transaction's state.
    phase: Phase,
    /// Which job the operator has selected, out of [`Standing::jobs`].
    job: Job,
    /// The owner password that authorises a change to an already-protected
    /// document, as typed.
    ///
    /// A `String` because that is what `egui::TextEdit` binds to; it becomes
    /// a [`Secret`] the instant it leaves this struct, at [`Self::commit`].
    /// `pdfcer_gui_shelldialogs::password` sets the same rule and for the same reason —
    /// nothing traced about a password on this surface is ever its value.
    current_owner: String,
    /// The new user password, and its confirmation.
    user: String,
    /// See [`Self::user`].
    user_again: String,
    /// The new owner password, and its confirmation.
    owner: String,
    /// See [`Self::owner`].
    owner_again: String,
    /// The permission ticks, seeded from [`Standing::initial_ticks`] and never
    /// from a constant.
    ticks: Vec<(PermissionBit, bool)>,
    /// `/EncryptMetadata`. Seeded `true`, which is the engine's own default and
    /// the safe direction — see
    /// [`crate::text::protect::encrypt_metadata_note`] for the trade.
    encrypt_metadata: bool,
    /// Where the bytes go. [`Destination::NewFile`] until the operator says
    /// otherwise.
    destination: Destination,
    /// The acknowledgement asked for **only** while the operator has chosen to
    /// replace the open file.
    ///
    /// Conditional for `pdfcer_gui_redact::dialogs::redact`'s standing reason: a box that
    /// is always there is a box that is always ticked.
    overwrite_acknowledged: bool,
    /// Set by the confirm control, consumed after the window's closure returns.
    ///
    /// The two-step every dialog here uses, and load-bearing rather than
    /// stylistic: an `rfd` modal opened from inside an `egui::Window` closure
    /// blocks the frame it is being drawn in, and the write itself is a full
    /// rewrite of the document.
    confirm_requested: bool,
    /// Set by the Close control; same two-step, because a widget drawn from the
    /// state cannot drop the state it is being drawn from.
    close_requested: bool,
    /// The save picker, which lives above this crate.
    pick: PickSave,
}

impl std::fmt::Debug for ProtectDialog {
    /// **Hand-written, and the whole point of it is what it omits.**
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProtectDialog") // ui-text-exempt: a Debug type name, never displayed.
            .field("task", &self.task)
            .field("source", &self.source)
            .field("phase", &self.phase)
            .field("job", &self.job)
            .field("current_owner_len", &self.current_owner.len())
            .field("user_len", &self.user.len())
            .field("owner_len", &self.owner.len())
            .field("ticks", &self.ticks)
            .field("encrypt_metadata", &self.encrypt_metadata)
            .field("destination", &self.destination)
            .field("overwrite_acknowledged", &self.overwrite_acknowledged)
            .finish()
    }
}

impl ProtectDialog {
    /// **Read the document, then build the window around what it said.**
    fn open(doc: &OpenDoc, task: Task, pick: PickSave) -> Self {
        let standing = Standing::read(&doc.session, &doc.path);
        let phase = standing
            .refusal(task)
            .map_or(Phase::Filling, Phase::Refused);
        // The first offered job, not a constant. On **Encrypt…** over a
        // protected document that is `ChangePassword`; over a plain one it is
        // `SetPassword`; on **Permissions…** it is `SetPermissions`. A
        // hard-coded default would be a radio group whose selection disagrees
        // with the list it is drawn from on some documents.
        let job = standing
            .jobs(task)
            .first()
            .copied()
            .unwrap_or(Job::SetPassword);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // The document's OWN state, so a harness can tell "the form opened
            // seeded from the file" from "the form opened with a default".
            format!(
                "protect-opened task={} encrypted={} revision={} signatures={} on_disk={} \
                 granted={} refused={}",
                task_token(task),
                u8::from(standing.encrypted),
                standing.revision,
                standing.signatures,
                u8::from(standing.on_disk),
                standing.preserved_grants().len(),
                u8::from(matches!(phase, Phase::Refused(_))),
            )
        });
        Self {
            task,
            source: doc.path.clone(),
            job,
            ticks: standing.initial_ticks(),
            standing,
            phase,
            current_owner: String::new(),
            user: String::new(),
            user_again: String::new(),
            owner: String::new(),
            owner_again: String::new(),
            encrypt_metadata: true,
            destination: Destination::NewFile,
            overwrite_acknowledged: false,
            confirm_requested: false,
            close_requested: false,
            pick,
        }
    }

    /// Draw one frame. Returns `false` when the dialog should close.
    pub fn show(&mut self, ctx: &egui::Context, doc: &OpenDoc) -> bool {
        // Read BEFORE the body draws its fields, so a box ticked or a
        // character typed on this frame does not enable the confirm control
        // until the next one. `pdfcer_gui_redact::dialogs::redact` §4's rule, and it is
        // owed here for the replace branch, which writes over the operator's
        // file with no picker in between.
        let ready = self.ready_to_confirm();
        let title = match self.task {
            Task::Password => t::title_password(),
            Task::Permissions => t::title_permissions(),
        };
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "protect", // ui-text-exempt: a viewport key, never displayed.
            title,
            egui::vec2(720.0, 640.0),
            egui::vec2(460.0, 340.0),
        )
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_DIALOG, ui.max_rect());
            self.body(ui, ready);
        });
        let open = !frame.closed;
        // The write, after the closure. See `confirm_requested`.
        if std::mem::take(&mut self.confirm_requested) {
            self.commit(doc);
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    /// **Whether the confirm control may be enabled.**
    fn ready_to_confirm(&self) -> bool {
        if !matches!(self.phase, Phase::Filling | Phase::Failed(_)) {
            return false;
        }
        let g = self.gates();
        !g.current_owner_missing
            && !g.owner_missing
            && !g.mismatch
            && !g.same
            && !g.overwrite_unacknowledged
    }

    /// The **outstanding** conditions, as flags.
    fn gates(&self) -> Gates {
        Gates {
            current_owner_missing: self.job.needs_current_owner() && self.current_owner.is_empty(),
            owner_missing: self.job.sets_new_passwords() && self.owner.is_empty(),
            mismatch: self.job.sets_new_passwords()
                && (self.user != self.user_again || self.owner != self.owner_again),
            // Compared only when the owner password is non-empty, so a form
            // with both boxes still blank reports "the owner password is
            // required" rather than the confusing "they must differ".
            same: self.job.sets_new_passwords()
                && !self.owner.is_empty()
                && self.user == self.owner,
            overwrite_unacknowledged: self.destination == Destination::ReplaceOriginal
                && !self.overwrite_acknowledged,
        }
    }

    /// Whether replacing the open document is an option at all.
    fn can_replace_original(&self) -> bool {
        self.source.is_file()
    }

    /// **Take the destination choice, and retire the acknowledgement given
    /// about the previous one.**
    ///
    /// `pdfcer_gui_redact::dialogs::redact::choose_destination`'s rule, pure for the same
    /// reason. Changing the destination un-ticks
    /// [`Self::overwrite_acknowledged`]: without it, an operator could tick the
    /// box, think better of it, select *a new file*, change their mind again,
    /// and arrive back at *replace* with the button already live — the consent
    /// standing from a decision they had explicitly withdrawn in between.
    ///
    /// It fires on **any** change rather than only on leaving the replace
    /// choice. Retiring a tick that was not needed costs nothing; deciding
    /// which changes matter is where a future edit gets it wrong.
    fn choose_destination(&mut self, choice: Destination) {
        if choice != self.destination {
            self.overwrite_acknowledged = false;
            self.destination = choice;
        }
    }

    /// **Take the job, and re-seed the permission ticks from the document.**
    fn choose_job(&mut self, choice: Job) {
        if choice != self.job {
            self.job = choice;
            self.ticks = self.standing.initial_ticks();
        }
    }

    /// The permission bits currently ticked, as the engine wants them.
    fn granted(&self) -> Vec<PermissionBit> {
        self.ticks
            .iter()
            .filter(|(bit, on)| *on || always_granted(*bit))
            .map(|(bit, _)| *bit)
            .collect()
    }

    /// Whether either typed password carries a non-ASCII byte.
    fn has_non_ascii_password(&self) -> bool {
        !self.user.is_ascii() || !self.owner.is_ascii()
    }

    /// **Run the job and send the bytes where the operator chose.**
    fn commit(&mut self, doc: &OpenDoc) {
        // The passwords become [`Secret`]s here, at the one place they leave
        // the text fields, and `Passwords` is dropped at the end of this
        // function. `pdfcer_gui_base::secret`'s rule: the value never enters a trace, a
        // queue or an `Action` unwrapped.
        let passwords = Passwords {
            current_owner: Secret::new(self.current_owner.clone()),
            user: Secret::new(self.user.clone()),
            owner: Secret::new(self.owner.clone()),
        };
        let prepared = match prepare(
            doc,
            self.job,
            &passwords,
            &self.granted(),
            self.encrypt_metadata,
        ) {
            Ok(prepared) => prepared,
            Err(failure) => {
                // `Failed` rather than `Refused`: the form stays on screen.
                // Every one of these is something the operator can act on with
                // the boxes they are looking at — a mistyped owner password
                // being much the commonest — and taking the form away would
                // make them re-open the window and re-enter everything.
                self.phase = Phase::Failed(failure_line(&failure));
                return;
            }
        };
        let target = match self.destination {
            // No picker: the consent for this path was taken in words, at the
            // radio and the checkbox, before the click. A picker pre-filled
            // with the source would be a dialog whose safe answer is to change
            // the field.
            Destination::ReplaceOriginal => self.source.clone(),
            Destination::NewFile => {
                let suggested = suggested_path(&self.source, self.job);
                let Some(chosen) = (self.pick)(&suggested, tp::save_dialog_title()) else {
                    // Cancelled, or a build with no picker. Nothing is lost and
                    // nothing is said: a cancelled save is a complete and
                    // uninteresting outcome, and the form is still filled in.
                    return;
                };
                chosen
            }
        };
        self.phase = match prepared.write_to(&target) {
            Ok(_) => Phase::Written {
                path: target,
                replaced: self.destination == Destination::ReplaceOriginal,
                job: prepared.job(),
            },
            Err(refusal) => Phase::Failed(t::write_failed(&refusal.to_string())),
        };
    }
}

/// **The sentence for a preparation that did not produce bytes.**
#[must_use]
fn failure_line(failure: &PrepareFailure) -> String {
    match failure {
        // Reachable only if the document changed between opening the window and
        // pressing — the pre-flight `refusal` drew a form, so it said none of
        // these at the time.
        PrepareFailure::Refused(Refusal::Signed { signatures }) => t::signed_refusal(*signatures),
        PrepareFailure::Refused(Refusal::NotEncrypted) => t::not_encrypted_refusal().to_owned(),
        PrepareFailure::Refused(Refusal::NoFile) => t::no_file_refusal().to_owned(),
        PrepareFailure::Reopen(detail) => t::reopen_failed(detail),
        PrepareFailure::NotOwner { opened_as } => t::not_owner(*opened_as),
        PrepareFailure::Engine(refusal) => t::engine_refusal(refusal),
    }
}

/// The outstanding conditions gating the confirm control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Gates {
    /// The document's current owner password is needed and has not been typed.
    current_owner_missing: bool,
    /// A new owner password is needed and has not been typed.
    owner_missing: bool,
    /// A password and its confirmation differ.
    mismatch: bool,
    /// The new user and owner passwords are the same.
    same: bool,
    /// The operator chose to replace and has not acknowledged it.
    overwrite_unacknowledged: bool,
}

/// The single-token name of a task, for a trace line.
#[must_use]
const fn task_token(task: Task) -> &'static str {
    match task {
        Task::Password => "password", // ui-text-exempt: trace token, never displayed
        Task::Permissions => "permissions", // ui-text-exempt: trace token, never displayed
    }
}

/// Open the dialog for the document in `status`, if there is one.
pub fn open_for(status: &Status, task: Task, pick: PickSave) -> Option<ProtectDialog> {
    let Status::Open(doc) = status else {
        return None;
    };
    Some(ProtectDialog::open(doc, task, pick))
}

#[cfg(test)]
mod tests;
