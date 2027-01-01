//! # `dialog::form` — the Encrypt / Permissions window's controls

use crate::job::{Job, Refusal, always_granted};
use egui_shell::theme::Theme;
use pdfcer_gui_foundation::filename::file_name_of;

use super::{
    BODY_FLOOR, Destination, FOOTER_RESERVE, Phase, ProtectDialog, REGION_ADVISORY, REGION_CONFIRM,
    REGION_DESTINATION_REPLACE, REGION_DIALOG, REGION_OVERWRITE_ACK, REGION_OWNER_NOTE,
    REGION_SIGNED_REFUSAL, REGION_STANDING,
};
use crate::text::protect as t;
use crate::text::protectdestcopy as tp;
use crate::text::security as ts;

impl ProtectDialog {
    /// Everything inside the window.
    pub(super) fn body(&mut self, ui: &mut egui::Ui, ready: bool) {
        let theme = Theme::of(ui.ctx());
        match &self.phase {
            // Disclosure 2, and it replaces the form rather than greying
            // it. R9: the control is absent or explained, never a button that
            // fails on press.
            Phase::Refused(refusal) => {
                let text = match refusal {
                    Refusal::Signed { signatures } => t::signed_refusal(*signatures),
                    Refusal::NotEncrypted => t::not_encrypted_refusal().to_owned(),
                    Refusal::NoFile => t::no_file_refusal().to_owned(),
                };
                let label = ui.label(egui::RichText::new(text).color(theme.palette.danger));
                if matches!(refusal, Refusal::Signed { .. }) {
                    crate::diag::ui_rect(REGION_SIGNED_REFUSAL, label.rect);
                }
            }
            Phase::Written {
                path,
                replaced,
                job,
            } => {
                ui.label(t::written(*job, &file_name_of(path), *replaced));
            }
            Phase::Filling | Phase::Failed(_) => {
                // The failure sentence is drawn ABOVE the form rather than
                // instead of it, and that is the difference between this and
                // the refusal above. A refusal is about the document and
                // nothing the operator types can change it; a failure is about
                // what they typed — a wrong owner password, a file system that
                // said no — and the form they need in order to try again is the
                // one they are looking at.
                if let Phase::Failed(detail) = &self.phase {
                    ui.label(egui::RichText::new(detail.clone()).color(theme.palette.danger));
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);
                }
                egui::ScrollArea::vertical()
                    .id_salt(REGION_DIALOG)
                    .auto_shrink([false, true])
                    .max_height((ui.available_height() - FOOTER_RESERVE).max(BODY_FLOOR))
                    .show(ui, |ui| {
                        self.standing_section(ui, &theme);
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        self.change_section(ui, &theme);
                    });
                ui.add_space(8.0);
                ui.separator();
                self.confirm_row(ui, ready);
            }
        }

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(tp::cancel_button()).clicked() {
                self.close_requested = true;
            }
        });
    }

    /// **§1 — what the document says today.** A read-back, no controls.
    fn standing_section(&self, ui: &mut egui::Ui, theme: &Theme) {
        let heading = ui.label(t::standing_heading());
        crate::diag::ui_rect(REGION_STANDING, heading.rect);
        ui.add_space(6.0);

        // --- the encryption itself ---------------------------------------
        if let Some(cipher) = self.standing.cipher {
            ui.label(ts::cipher_line(cipher));
            if let Some(auth) = self.standing.auth {
                ui.label(t::opened_with(auth));
            }
        } else {
            ui.label(ts::not_encrypted());
        }

        // --- every permission bit, with the document's OWN answer ---------
        //
        // All eight, always, and `Option<bool>` rendered as three states
        // rather than two. `PermissionBit`'s own doc: *"a partial list would be
        // worse than none"*, and `Some(false)` — the author declined this — is
        // a different statement from `None` — this document's encryption has no
        // such concept. Collapsing them would show a restriction nobody wrote.
        ui.add_space(8.0);
        ui.label(t::permissions_now_heading());
        ui.add_space(4.0);
        if !self.standing.encrypted {
            ui.label(
                egui::RichText::new(t::permissions_start_open()).color(theme.palette.text_muted),
            );
            ui.add_space(4.0);
        }
        for (bit, granted) in &self.standing.grants {
            ui.label(t::permission_row(
                ts::permission_name(*bit),
                ts::permission_state(*granted),
            ));
        }
        if self.standing.has_unstated_bits() {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(t::permission_becomes_stated()).color(theme.palette.text_muted),
            );
        }
    }

    /// **§2 — the controls.** The job, the passwords, the permissions, the
    /// destination.
    fn change_section(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.label(t::change_heading());
        ui.add_space(6.0);

        // --- which job ----------------------------------------------------
        //
        // Radio buttons rather than several confirm controls: the choice is one
        // state with several values, it is read back at the write, and a row of
        // buttons would put three irreversible verbs side by side where a
        // mis-aimed click lands on the wrong one. Drawn only when there is more
        // than one — a radio group of one is a label pretending to be a choice.
        let jobs = self.standing.jobs(self.task);
        if jobs.len() > 1 {
            let mut choice = self.job;
            for job in &jobs {
                ui.radio_value(&mut choice, *job, job_label(*job));
            }
            self.choose_job(choice);
            ui.add_space(4.0);
        }
        // Drawn for the removal job whether or not the radio group was, so
        // the consequence is stated even on a document where removal is the
        // only thing offered.
        if self.job == Job::RemovePassword {
            ui.label(egui::RichText::new(t::job_remove_note()).color(theme.palette.danger));
        }
        ui.add_space(8.0);
        ui.label(t::passwords_heading());
        ui.add_space(4.0);
        if self.job.needs_current_owner() {
            self.current_owner_field(ui, theme);
        }
        if self.job.sets_new_passwords() {
            self.new_password_fields(ui, theme);
        }
        if self.job.edits_permissions() {
            self.permission_ticks(ui, theme);
        }
        if self.can_replace_original() {
            self.destination_choice(ui);
        }
    }

    /// The document's current owner password, which authorises the change.
    fn current_owner_field(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        // DISCLOSURE 3 — above the field, not after a refusal. A refusal
        // that arrives on press is a program that knew the answer and waited.
        let note =
            ui.label(egui::RichText::new(t::owner_password_note()).color(theme.palette.danger));
        crate::diag::ui_rect(REGION_OWNER_NOTE, note.rect);
        ui.add_space(4.0);
        ui.label(t::current_owner_password_label());
        password_field(ui, &mut self.current_owner);
        ui.add_space(8.0);
    }

    /// The new user and owner passwords, each typed twice.
    fn new_password_fields(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        // The sentence that stops the two passwords being collapsed
        // into one. The build brief made this explicit, and what it asks
        // for is not two boxes — it is an explanation of why there are two.
        ui.label(t::passwords_explained());
        ui.add_space(4.0);
        ui.label(t::user_password_label());
        password_field(ui, &mut self.user);
        ui.label(t::user_password_again_label());
        password_field(ui, &mut self.user_again);
        ui.add_space(4.0);
        ui.label(t::owner_password_label());
        password_field(ui, &mut self.owner);
        ui.label(t::owner_password_again_label());
        password_field(ui, &mut self.owner_again);
        // Conditional, on the engine's own ask. A warning that is always
        // on screen is a warning nobody reads, and this one is irrelevant
        // to the overwhelming majority of passwords. It is a warning rather
        // than a refusal because the password may well be perfectly
        // interoperable and pdfcer cannot know.
        if self.has_non_ascii_password() {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t::saslprep_gap()).color(theme.palette.danger));
        }
        ui.add_space(8.0);
    }

    /// The permission ticks, under the engine's advisory sentence.
    fn permission_ticks(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.label(t::permissions_heading());
        ui.add_space(4.0);
        // DISCLOSURE 1 — the ENGINE's own sentence, above the
        // tick-boxes, in the danger role, never re-worded. This is the one
        // control in pdfcer whose plain reading is false: a list of boxes
        // labelled Print, Copy and Change looks exactly like a set of
        // locks, and it is not one.
        let advisory = ui
            .label(egui::RichText::new(ts::permissions_are_advisory()).color(theme.palette.danger));
        crate::diag::ui_rect(REGION_ADVISORY, advisory.rect);
        ui.add_space(6.0);
        for (bit, on) in &mut self.ticks {
            // A bit the engine will grant regardless is a STATEMENT,
            // not a control. See `crate::job::always_granted` — a
            // tick-box the operator can clear and which comes back ticked
            // in the written file is the falsehood this surface exists to
            // avoid, arriving after he touched it rather than before.
            if always_granted(*bit) {
                ui.label(t::permission_row(
                    ts::permission_name(*bit),
                    t::accessibility_always_granted(),
                ));
            } else {
                ui.checkbox(on, ts::permission_name(*bit));
            }
        }
        ui.add_space(6.0);
        ui.checkbox(&mut self.encrypt_metadata, t::encrypt_metadata_label());
        ui.label(
            egui::RichText::new(t::encrypt_metadata_note())
                .color(theme.palette.text_muted)
                .small(),
        );
        ui.add_space(8.0);
    }

    /// **§3 — where the bytes go.** `pdfcer_gui_redact`'s mechanism, part for
    /// part. Drawn only when there is an original to replace.
    fn destination_choice(&mut self, ui: &mut egui::Ui) {
        let name = file_name_of(&self.source);
        ui.label(tp::destination_heading());
        ui.add_space(2.0);
        let mut choice = self.destination;
        ui.radio_value(
            &mut choice,
            Destination::NewFile,
            tp::destination_new_file(),
        )
        .on_hover_text(tp::destination_new_file_tooltip());
        let replace = ui.radio_value(
            &mut choice,
            Destination::ReplaceOriginal,
            tp::destination_replace(&name),
        );
        crate::diag::ui_rect(REGION_DESTINATION_REPLACE, replace.rect);
        replace.on_hover_text(tp::destination_replace_tooltip());
        self.choose_destination(choice);
        ui.add_space(6.0);
        // Asked for only while it applies, for the reason above.
        if self.destination == Destination::ReplaceOriginal {
            let box_ = ui.checkbox(
                &mut self.overwrite_acknowledged,
                tp::overwrite_acknowledgement_checkbox(&name),
            );
            crate::diag::ui_rect(REGION_OVERWRITE_ACK, box_.rect);
        }
    }

    /// The confirm control, and the sentence that explains it when it is greyed.
    fn confirm_row(&mut self, ui: &mut egui::Ui, ready: bool) {
        // The label IS the consequence, and the consequence depends on the
        // destination: an ellipsis promises the picker, and naming the file
        // promises there will be no further question before it is replaced.
        // Promising one with a punctuation mark and not asking it would be a
        // lie the operator acts on.
        let verb = t::job_verb(self.job);
        let label = match self.destination {
            Destination::NewFile => t::confirm_button(verb),
            Destination::ReplaceOriginal => {
                t::confirm_button_replace(verb, &file_name_of(&self.source))
            }
        };
        let confirm = ui.add_enabled(ready, egui::Button::new(label));
        // Declared only while it is live, so its absence from a trace is
        // evidence the gates are closed rather than evidence a click missed.
        if ready {
            crate::diag::ui_rect(REGION_CONFIRM, confirm.rect);
        }
        let clicked = confirm.clicked();
        // The `if !ready` shape and the borrow order are copied from
        // `dialogs::redact`: `on_disabled_hover_text` CONSUMES the response, so
        // `.rect` and `.clicked()` are read first.
        if !ready {
            let g = self.gates();
            confirm.on_disabled_hover_text(t::confirm_disabled(
                g.current_owner_missing,
                g.owner_missing,
                g.mismatch,
                g.same,
                g.overwrite_unacknowledged,
            ));
        }
        if clicked {
            self.confirm_requested = true;
        }
    }
}

/// One masked password box.
fn password_field(ui: &mut egui::Ui, value: &mut String) {
    ui.add(
        // escape-disposition: dialog-cancels — `pdfcer_gui_dialoghost` owns the key for
        // every field in this window: the first press leaves the box, the second
        // cancels.
        egui::TextEdit::singleline(value)
            .password(true)
            .desired_width(280.0),
    );
}

/// The radio label for a job.
#[must_use]
fn job_label(job: Job) -> &'static str {
    match job {
        Job::SetPassword => t::job_set(),
        Job::ChangePassword => t::job_change(),
        Job::RemovePassword => t::job_remove(),
        // Never drawn: `Permissions` offers exactly one job, so the radio group
        // is not drawn at all (a group of one is a label pretending to be a
        // choice). It is a real answer rather than an `unreachable!` for the
        // project's standing preference against panicking on an "impossible"
        // branch.
        Job::SetPermissions => t::permissions_heading(),
    }
}
