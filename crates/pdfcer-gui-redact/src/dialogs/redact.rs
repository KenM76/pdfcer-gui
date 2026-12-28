//! # `dialogs::redact` — the Apply-redactions transaction
//!
//! The body of `edit.redact_apply`, and the **irreversible** half of the
//! redaction feature. Its reversible twin is `pdfcer-gui`'s `panels::redact`,
//! and the split between them is the distinction
//! `pdfcer_gui_textedit::text::commands::edit_redact`'s shipped tooltip already draws:
//! *"Marking is reversible; applying is not."*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-redact/dialogs/redact.md`.

mod commit;
mod gates;
mod report;
mod staged;

use std::path::{Path, PathBuf};

use pdfcer_gui_foundation::filename::file_name_of;

use egui_shell::theme::Theme;

use crate::host::Host;
use crate::redact::{PreparedRedaction, RedactApplyRefusal, WriteRefusal, prepare_redaction_apply};
use crate::text::redact as t;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_prefs::prefs::RedactionReach;

use crate::redactdestination as destination;
use destination::{DEFAULT_DESTINATION, Destination};

// ---------------------------------------------------------------------------
// Named regions
//
// Matched LITERALLY by `tools/ui-verify-security/src/checks/redaction.rs`, so renaming
// one silently un-aims the check that measures it. See `dialogs::ocr`'s
// equivalent block for why a dialog needs these when a ribbon control gets its
// rect for free.
// ---------------------------------------------------------------------------

/// The whole window.
const REGION_DIALOG: &str = "redact-apply-dialog"; // ui-text-exempt: trace region name, never displayed

/// The mandatory confirmation checkbox.
const REGION_ACK: &str = "redact-apply-ack"; // ui-text-exempt: trace region name, never displayed

/// The extra acknowledgement, declared **only while it exists** — which is
/// itself the assertion a harness wants, since its presence is evidence that
/// the report disclosed a residual.
const REGION_RESIDUAL_ACK: &str = "redact-apply-residual-ack"; // ui-text-exempt: trace region name, never displayed

/// The control that commits.
const REGION_CONFIRM: &str = "redact-apply-confirm"; // ui-text-exempt: trace region name, never displayed

/// The *replace the original* destination choice, declared **only while the
/// document has an original to replace** — so its absence from a trace is
/// evidence about the document rather than about the build.
const REGION_DESTINATION_REPLACE: &str = "redact-apply-destination-replace"; // ui-text-exempt: trace region name, never displayed

/// The third acknowledgement, declared **only while it is being asked for** —
/// i.e. only while the operator has chosen to replace the original.
const REGION_OVERWRITE_ACK: &str = "redact-apply-overwrite-ack"; // ui-text-exempt: trace region name, never displayed

/// The *this document* destination choice — the default since 2026-09-04.
const REGION_DESTINATION_INTO_DOCUMENT: &str = "redact-apply-destination-into-document"; // ui-text-exempt: trace region name, never displayed
/// The *this document, now* radio, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
const REGION_DESTINATION_INTO_DOCUMENT_NOW: &str = "redact-apply-destination-into-document-now";

/// The *a new file* destination choice, also declared unconditionally.
const REGION_DESTINATION_NEW_FILE: &str = "redact-apply-destination-new-file"; // ui-text-exempt: trace region name, never displayed

/// The staging disclosure, declared **only while it is on screen** — i.e. only
/// while the deferred destination is selected.
const REGION_STAGING_NOTE: &str = "redact-apply-staging-note"; // ui-text-exempt: trace region name, never displayed

/// Height kept clear below the report for the checkbox and button rows.
const FOOTER_RESERVE: f32 = 150.0;

/// The least height the report may be given.
const REPORT_FLOOR: f32 = 120.0;

/// Where one apply transaction has got to.
#[derive(Debug)]
enum Phase {
    /// The removal ran, the proof passed, and the bytes are waiting for a
    /// confirmation. `Box`ed because this variant is far larger than its
    /// siblings and a `match` on the enum would otherwise move the whole
    /// document around.
    Prepared(Box<PreparedRedaction>),
    /// The apply was refused before anything was written.
    Refused(RedactApplyRefusal),
    /// **A removal is already armed on this document** (`Pass 250.2`, new
    /// 2026-09-05).
    ///
    /// A phase of its own rather than a [`Self::Refused`] carrying
    /// [`RedactApplyRefusal::AlreadyStaged`], and the two questions are why: an
    /// un-staged document asks *"shall I?"* and a staged one asks *"what did I
    /// already decide, and can I change my mind?"*. A refusal answers the first
    /// question badly instead of the second one well, and — critically — a
    /// refusal has no control on it, which would leave the operator staring at
    /// the reason he cannot save with nothing to press.
    ///
    /// It carries no data. Everything the phase says is true of any staged
    /// document, and the one thing it might have carried — the preview report —
    /// is a **stale measurement** by the time this phase is drawn: the removal
    /// re-runs at the save over whatever the document says then. Quoting it
    /// here would present yesterday's numbers as today's, which is precisely
    /// what `crate::redact::StagedRedaction`'s own doc comment warns about.
    Staged,
    /// The bytes reached this path.
    ///
    /// It carries the three numbers the outcome sentence needs rather than
    /// the [`PreparedRedaction`] they came from. Keeping the prepared value
    /// alive after the write would mean holding a second copy of a redacted
    /// document in memory for as long as the operator leaves the window open,
    /// for no purpose — the bytes are on disk and cannot be written twice from
    /// here. The counts are what the sentence is about.
    ///
    /// `residuals` is the field that decides **which** sentence: the catalog's
    /// rule 1 is that a leftover is named in the same sentence as the success,
    /// so a zero and a non-zero here are two different pieces of copy rather
    /// than one with a number in it.
    Written {
        /// Where the operator put it.
        path: PathBuf,
        /// Whether that path was the document that is open — i.e. whether the
        /// source file was replaced rather than a copy written beside it.
        ///
        /// Carried rather than re-derived by comparing `path` to `source`,
        /// because the outcome sentence must describe **what happened**, and a
        /// comparison performed later answers a question about the paths as
        /// they are now. It is also the difference between two sentences that
        /// say opposite things about the window the operator is looking at.
        replaced: bool,
        /// `RedactionReport::marks_applied`.
        regions: u64,
        /// `RedactionReport::pages_redacted`.
        pages: usize,
        /// How many items the report disclosed as NOT removed.
        residuals: usize,
    },
    /// A destination was named and no file appeared.
    WriteFailed(WriteRefusal),
}

/// The Apply-redactions dialog.
#[derive(Debug)]
pub struct RedactDialog {
    /// The document's own path, for suggesting a name to save under.
    ///
    /// Captured on construction rather than read per frame, for
    /// `crate::dialogs::ocr`'s reason applied to the file rather than to the
    /// page: nothing can change it while the dialog is open, and reading it
    /// from a `&OpenDoc` at save time would make the suggestion depend on a
    /// borrow the write path does not otherwise need.
    source: PathBuf,
    /// The transaction's state.
    phase: Phase,
    /// The mandatory acknowledgement.
    acknowledged: bool,
    /// The extra acknowledgement, meaningful only when the report has
    /// residuals.
    ///
    /// Two flags rather than one, deliberately: they answer different
    /// questions, and a single flag would let an operator who understood the
    /// permanence be treated as having read a residual list they were never
    /// shown.
    residuals_acknowledged: bool,
    /// Where the redacted document goes. [`Destination::OpenDocument`] until
    /// the operator says otherwise — see that type for the whole argument, and
    /// for why the default moved on 2026-09-04.
    destination: Destination,
    /// The **third** acknowledgement: that replacing the original destroys the
    /// last copy of the content being removed.
    ///
    /// A third flag rather than folding it into
    /// [`Self::acknowledged`], on this dialog's own standing reason for keeping
    /// the first two apart: they answer different questions, and a shared flag
    /// would let an operator who ticked one be treated as having read the
    /// other. Here the asymmetry is sharper still — the permanence box is about
    /// the *content*, and this one is about the *file*. A person can perfectly
    /// well understand that the text is going for good and not have noticed
    /// that the document they opened is going with it.
    ///
    /// It is only *asked for* while [`Destination::ReplaceOriginal`] is
    /// selected, and only *required* then. Left ticked from an earlier
    /// selection it is harmless, because the destination it applies to is read
    /// at the same instant.
    overwrite_acknowledged: bool,
    /// Set by the confirm control, consumed by [`Self::show`] after the
    /// window's closure returns.
    ///
    /// The two-step every dialog here uses, for a stronger reason than most:
    /// this is the irreversible half, and an `rfd` modal opened from inside an
    /// `egui::Window` closure blocks the frame it is being drawn in.
    confirm_requested: bool,
    /// Set by the *Call the removal off* control in [`Phase::Staged`], consumed
    /// by [`Self::show`] after the window's closure returns.
    ///
    /// A second flag rather than a reuse of [`Self::confirm_requested`], for
    /// the reason this file keeps its acknowledgement flags apart: the two
    /// presses are opposite acts on the one operation that cannot be undone
    /// once it reaches a file, and a shared flag with a phase test would make
    /// *arm* and *disarm* one code path distinguished by state.
    cancel_requested: bool,
    /// Set by the Close control; same two-step, because a widget drawn from the
    /// state cannot drop the state it is being drawn from.
    close_requested: bool,
}

impl RedactDialog {
    /// **Prepare the redaction and build the dialog around the answer.**
    fn open(doc: &OpenDoc, reach: RedactionReach) -> Self {
        let phase = match prepare_redaction_apply(&doc.session, reach) {
            Ok(prepared) => {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed.
                        //
                        // Emitted at PREPARE rather than only at write, so a
                        // harness can tell "the removal ran and the operator
                        // did not confirm" from "the removal never ran". The
                        // two look identical from the file system.
                        "redact-prepared marks={} pages={} glyphs={} streams={} checked={} \
                         short={} residuals={} verified={} bytes={} unplaced={} \
                         unmeasured_text={} masks_cut={} masks_left={}",
                        prepared.report.marks_applied,
                        prepared.report.pages_redacted,
                        prepared.report.glyphs_removed,
                        prepared.report.content_streams_rewritten,
                        prepared.verification.strings_checked,
                        prepared.verification.strings_too_short,
                        prepared.verification.residuals.len(),
                        prepared.verification.is_clean(),
                        prepared.byte_len(),
                        prepared.report.unplaced_removed,
                        prepared.report.unmeasured_text_removed,
                        prepared.report.soft_masks_redacted,
                        prepared.report.soft_masks_unredacted,
                    )
                });
                Phase::Prepared(Box::new(prepared))
            }
            // The staged state arrives as a REFUSAL from the pipeline and
            // is turned into a phase here, rather than being detected by asking
            // `doc.session.has_pending_redaction()` before the call.
            //
            // That is deliberate and it is this project's standing preference
            // for a mechanism over a condition. `prepare_redaction_apply`
            // refuses `AlreadyStaged` by name because it must — while a removal
            // is armed the engine declines `to_full_bytes`, and without the
            // named refusal the operator would read *"this document cannot be
            // rewritten in full"* — so the fact is established in the pipeline
            // whatever this dialog does. Asking the session again here would be
            // a second, independent test of the same condition, and the day the
            // two disagreed the dialog would be the one that was wrong.
            Err(RedactApplyRefusal::AlreadyStaged) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    "redact-already-staged".to_owned()
                });
                Phase::Staged
            }
            Err(refusal) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!("redact-refused reason={refusal:?}")
                });
                Phase::Refused(refusal)
            }
        };
        Self {
            source: doc.path.clone(),
            phase,
            acknowledged: false,
            residuals_acknowledged: false,
            destination: DEFAULT_DESTINATION,
            overwrite_acknowledged: false,
            confirm_requested: false,
            cancel_requested: false,
            close_requested: false,
        }
    }

    /// Draw one frame. Returns `false` when the dialog should close.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        _doc: &OpenDoc,
        actions: &mut Vec<pdfcer_gui_base::appaction::Action>,
        host: Host,
    ) -> bool {
        // §4 — read BEFORE the body draws its checkboxes, so a box ticked on
        // this frame does not enable the confirm control until the next one.
        let ready = self.ready_to_confirm();

        //
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "redact-apply", // ui-text-exempt: a viewport key, never displayed.
            t::apply_title(),
            egui::vec2(760.0, 560.0),
            egui::vec2(480.0, 320.0),
        )
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_DIALOG, ui.max_rect());
            self.body(ui, ready);
        });
        let open = !frame.closed;

        // The irreversible half, after the closure. See `confirm_requested`.
        if std::mem::take(&mut self.confirm_requested) {
            self.commit(actions, host);
        }
        // …and the reversible one, which still waits for the closure to
        // return. See [`Self::take_cancel`].
        self.take_cancel(actions);
        open && !std::mem::take(&mut self.close_requested)
    }

    /// **Consume the *call the removal off* press, if there was one.**
    fn take_cancel(&mut self, actions: &mut Vec<pdfcer_gui_base::appaction::Action>) {
        if !std::mem::take(&mut self.cancel_requested) {
            return;
        }
        actions.push(pdfcer_gui_base::appaction::Action::Redact(
            pdfcer_gui_base::editactions::RedactAction::Pending(crate::redact::Staging::Cancel),
        ));
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "redact-cancel-requested".to_owned()
        });
        self.close_requested = true;
    }

    /// Whether the confirm control may be enabled.
    fn ready_to_confirm(&self) -> bool {
        let Phase::Prepared(prepared) = &self.phase else {
            return false;
        };
        self.acknowledged
            && (residual_lines(prepared).is_empty() || self.residuals_acknowledged)
            // The overwrite acknowledgement is owed by ONE destination, and
            // it is spelled as that destination rather than as "not NewFile".
            // The negative form was correct while there were two choices and
            // became wrong the moment there were three — it would have demanded
            // an overwrite acknowledgement from the destination that overwrites
            // nothing, which is a control the operator cannot satisfy because it
            // is not on screen.
            && (self.destination != Destination::ReplaceOriginal || self.overwrite_acknowledged)
    }

    /// **The staging disclosure, or nothing** — the sentence drawn between
    /// the destination choice and the confirm control.
    fn staging_disclosure(&self) -> Option<&'static str> {
        // Asked as *"does this write a file?"* rather than by naming the
        // variant: the disclosure belongs to the destination that defers, which
        // is precisely the one that does not write, and a fourth deferred
        // destination would inherit it rather than have to be remembered here.
        (!self.destination.writes_now()).then(t::removal_happens_at_save)
    }

    /// Whether replacing the open document is an option at all.
    fn can_replace_original(&self) -> bool {
        self.source.is_file()
    }

    /// **Take the destination choice, and retire the acknowledgement that was
    /// given about the previous one.**
    fn choose_destination(&mut self, choice: Destination) {
        if choice != self.destination {
            self.overwrite_acknowledged = false;
            self.destination = choice;
        }
    }

    /// Everything inside the window.
    fn body(&mut self, ui: &mut egui::Ui, ready: bool) {
        let theme = Theme::of(ui.ctx());
        match &self.phase {
            Phase::Prepared(prepared) => {
                let residuals = residual_lines(prepared);
                report::report(ui, &theme, prepared, &residuals, self.destination);
                ui.add_space(8.0);
                ui.separator();
                self.gates(ui, &residuals, ready);
            }
            Phase::Refused(refusal) => {
                ui.label(t::report_heading());
                ui.add_space(6.0);
                ui.label(t::refusal_message(refusal));
            }
            // The armed-removal phase. Its whole body is in `staged`, which
            // owns the sentences and the one control, so that this `match`
            // stays a list of states rather than becoming a place where one of
            // them is drawn and the others are dispatched.
            Phase::Staged => {
                self.cancel_requested |= staged::body(ui, &theme);
            }
            Phase::Written {
                path,
                replaced,
                regions,
                pages,
                residuals,
            } => {
                ui.label(outcome_line(path, *regions, *pages, *residuals, *replaced));
            }
            Phase::WriteFailed(reason) => {
                ui.label(t::write_failed(reason));
            }
        }

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(t::cancel_button()).clicked() {
                self.close_requested = true;
            }
        });
    }
}

/// **The sentence shown once bytes are on disk.**
#[must_use]
fn outcome_line(
    path: &Path,
    regions: u64,
    pages: usize,
    residuals: usize,
    replaced: bool,
) -> String {
    let name = file_name_of(path);
    if residuals == 0 {
        t::applied_clean(&name, regions, pages, replaced)
    } else {
        t::applied_with_residuals(&name, regions, residuals, replaced)
    }
}

/// **Every item the report discloses as NOT removed.**
#[must_use]
fn residual_lines(prepared: &PreparedRedaction) -> Vec<String> {
    use pdfcer_redact::CarrierAction;
    let mut out: Vec<String> = prepared
        .report
        .carriers
        .iter()
        .filter(|c| c.action == CarrierAction::DisclosedNotScrubbed)
        .map(|c| t::residual_carrier_line(c.carrier))
        .collect();
    // RETAINED MARKS, and the engine names this as the one number to read
    // before the word "redacted" is used. A retained mark is a region where
    // NOTHING was removed — the image under it could not be decoded, so the
    // engine applied every other mark and left that one standing rather than
    // refusing the document. The result is a half-redacted file that looks
    // finished, which is precisely what this list exists to prevent.
    if prepared.report.marks_retained > 0 {
        out.push(t::marks_retained_line(prepared.report.marks_retained));
    }
    // Vector geometry crossing a region that could NOT be cut — a malformed
    // path object the engine cannot rewrite as a unit. Zero on every
    // well-formed page since `pdfcer-core` v0.27.0, which cuts paths at the
    // region boundary; a non-zero value here is therefore rare and is a real
    // residual, not the ordinary case.
    //
    // On a drawing this is the residual that matters most and the one nobody
    // asks about: a title-block border or a view's geometry running through a
    // redacted rectangle is a shape, and a shape can be as identifying as the
    // text it surrounded.
    if prepared.report.vector_paths_intersecting > 0 {
        out.push(t::vector_paths_residual_line(
            prepared.report.vector_paths_intersecting,
        ));
    }
    // A clip whose ink was cut and whose ORIGINAL outline had to stay: ISO
    // 32000-1 §8.5.4 applies a clip after painting, so shrinking it would hide
    // later, unmarked content. Nothing of it is visible and it is still a shape
    // in the file — exactly the finding rule 1 forbids judging harmless on the
    // operator's behalf.
    if prepared.report.vector_clips_kept > 0 {
        out.push(t::vector_clips_kept_line(prepared.report.vector_clips_kept));
    }
    out.extend(
        prepared
            .verification
            .residuals
            .iter()
            .map(|r| t::raw_residual_line(&r.text, r.site)),
    );
    if !prepared.promoted_by_materialisation.is_empty() {
        out.push(t::promotion_line(
            prepared.promoted_by_materialisation.len(),
        ));
    }
    out
}

/// **The name to suggest for the redacted copy.**
#[must_use]
pub fn suggested_path(source: &Path) -> PathBuf {
    let stem = source.file_stem().map_or_else(
        // ui-text-exempt: a filename fallback for a path with no stem, not
        // operator copy. Both sibling suggestion functions make the same one.
        || String::from("document"),
        |s| s.to_string_lossy().into_owned(),
    );
    let name = format!("{stem}{}.pdf", t::suggested_suffix());
    source
        .parent()
        .map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name))
}

/// Open the dialog for the document in `status`, if there is one.
pub fn open_for(status: &Status, reach: RedactionReach) -> Option<RedactDialog> {
    let Status::Open(doc) = status else {
        return None;
    };
    Some(RedactDialog::open(doc, reach))
}

/// The headless assertions for this dialog's state machine; see [`tests`]'s
/// header for the seam.
#[cfg(test)]
mod tests;
