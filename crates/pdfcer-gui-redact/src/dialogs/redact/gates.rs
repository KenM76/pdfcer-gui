//! # `dialogs::redact::gates` — the destination, the acknowledgements, Confirm
//!
//! Everything between the report and the irreversible click. The destination
//! is drawn ABOVE the acknowledgements because it changes what two of them
//! say: a tick given to "this is permanent" before choosing to replace the
//! original would be consent to a sentence not yet about that act.

use egui_shell::theme::Theme;
use pdfcer_gui_foundation::filename::file_name_of;

use super::destination::Destination;
use super::*;
use crate::text::redact as t;

impl RedactDialog {
    /// The destination radios, the staging note, the checkboxes, Confirm and
    /// the no-shortcut note.
    pub(super) fn gates(&mut self, ui: &mut egui::Ui, residuals: &[String], ready: bool) {
        self.destination_radios(ui);
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        self.acknowledgements(ui, residuals);
        self.confirm_control(ui, residuals, ready);
        ui.add_space(6.0);
        ui.label(egui::RichText::new(t::no_shortcut_note()).small().weak());
    }

    /// One radio per destination: the choice is one state read back at the
    /// write, and two confirm buttons would put two irreversible verbs side by
    /// side. Replace is drawn only when there is an original to replace.
    fn destination_radios(&mut self, ui: &mut egui::Ui) {
        ui.label(t::destination_heading());
        ui.add_space(2.0);
        let mut choice = self.destination;
        let into = ui.radio_value(
            &mut choice,
            Destination::OpenDocument,
            t::destination_open_document(),
        );
        crate::diag::ui_rect(REGION_DESTINATION_INTO_DOCUMENT, into.rect);
        into.on_hover_text(t::destination_open_document_tooltip());
        let now = ui.radio_value(
            &mut choice,
            Destination::OpenDocumentNow,
            t::destination_open_document_now(),
        );
        crate::diag::ui_rect(REGION_DESTINATION_INTO_DOCUMENT_NOW, now.rect);
        now.on_hover_text(t::destination_open_document_now_tooltip());
        let new_file = ui.radio_value(&mut choice, Destination::NewFile, t::destination_new_file());
        crate::diag::ui_rect(REGION_DESTINATION_NEW_FILE, new_file.rect);
        new_file.on_hover_text(t::destination_new_file_tooltip());
        if self.can_replace_original() {
            let name = file_name_of(&self.source);
            let replace = ui.radio_value(
                &mut choice,
                Destination::ReplaceOriginal,
                t::destination_replace(&name),
            );
            crate::diag::ui_rect(REGION_DESTINATION_REPLACE, replace.rect);
            replace.on_hover_text(t::destination_replace_tooltip());
        }
        self.choose_destination(choice);
    }

    /// The staging note and the checkboxes, each drawn only when owed.
    fn acknowledgements(&mut self, ui: &mut egui::Ui, residuals: &[String]) {
        // The staging note, ABOVE Confirm: on the deferring destination the
        // page does not change at the click, and without the sentence the two
        // readings left are "it did not work" and "it worked and the marks are
        // just still drawn" — the second ships a marked file. A sentence, not a
        // fourth checkbox: four acknowledgements is a form, and a form is
        // filled in rather than read. `danger`, because a permanent removal
        // armed with nothing visible happening is this dialog's sharpest end.
        if let Some(sentence) = self.staging_disclosure() {
            let danger = Theme::of(ui.ctx()).palette.danger;
            let note = ui.label(egui::RichText::new(sentence).color(danger));
            crate::diag::ui_rect(REGION_STAGING_NOTE, note.rect);
            ui.add_space(6.0);
        }
        // Conditional, like the residual box: a permanent checkbox is a
        // permanent reflex.
        if self.destination == Destination::ReplaceOriginal {
            let name = file_name_of(&self.source);
            let box_ = ui.checkbox(
                &mut self.overwrite_acknowledged,
                t::overwrite_acknowledgement_checkbox(&name),
            );
            crate::diag::ui_rect(REGION_OVERWRITE_ACK, box_.rect);
            ui.add_space(4.0);
        }
        if !residuals.is_empty() {
            let box_ = ui.checkbox(
                &mut self.residuals_acknowledged,
                t::residual_acknowledgement_checkbox(),
            );
            crate::diag::ui_rect(REGION_RESIDUAL_ACK, box_.rect);
            ui.add_space(4.0);
        }
        let ack = ui.checkbox(&mut self.acknowledged, t::confirm_checkbox());
        // `ui_rect_visible` for a control a check will CLICK, `ui_rect` for a
        // section it scrolls TO: published while scrolled out of view, the
        // region sent a driven check to click a phantom, so its absence now
        // means "not reachable".
        crate::diag::ui_rect_visible(REGION_ACK, ack.rect, ui.clip_rect());
        ui.add_space(8.0);
    }

    /// Confirm, labelled with its consequence, and the reason it is grey.
    fn confirm_control(&mut self, ui: &mut egui::Ui, residuals: &[String], ready: bool) {
        // An ellipsis promises the picker; naming the file promises no further
        // question before it is replaced; neither when nothing is written.
        let label = match self.destination {
            Destination::OpenDocument => t::confirm_button_into_document().to_owned(),
            Destination::OpenDocumentNow => t::confirm_button_into_document_now().to_owned(),
            Destination::NewFile => t::confirm_button().to_owned(),
            Destination::ReplaceOriginal => t::confirm_button_replace(&file_name_of(&self.source)),
        };
        let confirm = ui.add_enabled(ready, egui::Button::new(label));
        // Declared only while live, so its absence from a trace is evidence the
        // gates are closed rather than that a click missed.
        if ready {
            crate::diag::ui_rect(REGION_CONFIRM, confirm.rect);
        }
        let clicked = confirm.clicked();
        // Name WHICH box is unticked: the boxes appear at different times, so
        // "tick the box" would be ambiguous exactly when it matters. The flags
        // are OUTSTANDING ones, from the same expressions that decide whether
        // each box is drawn. `on_disabled_hover_text` consumes the response,
        // so `.rect` and `.clicked()` are read first.
        if !ready {
            confirm.on_disabled_hover_text(t::confirm_disabled(
                !self.acknowledged,
                !residuals.is_empty() && !self.residuals_acknowledged,
                self.destination == Destination::ReplaceOriginal && !self.overwrite_acknowledged,
            ));
        }
        if clicked {
            self.confirm_requested = true;
        }
    }
}
