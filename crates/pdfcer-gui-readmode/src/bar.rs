//! The status bar's read-mode row: the way out, on screen.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/status/readmode.md`.

use egui::{Align, Layout, Vec2};

use crate::{shape, text as t};

/// The share of the bar this line may occupy before eliding.
const EXIT_WIDTH_FRACTION: f32 = 0.60;

/// The region the line publishes for `ui-verify`.
///
/// A published region name is a cross-repo stability contract with the
/// harness: renaming it turns a check into a skip rather than a failure.
pub const REGION_READ_MODE_EXIT: &str = "status-group:read-mode-exit"; // ui-text-exempt: trace region name, never displayed

/// The region of the button that leaves read mode.
const REGION_LEAVE: &str = "status-group:read-mode-leave"; // ui-text-exempt: trace region name, never displayed

/// The trace slot the line publishes, de-duplicated on the rendered sentence.
const EXIT_SLOT: &str = "read-mode-exit"; // ui-text-exempt: trace slot name, never displayed

/// Draw the exit button and statement in a row `height` points tall, if read
/// mode is on.
pub fn show(ui: &mut egui::Ui, height: f32) {
    let ctx = ui.ctx().clone();
    if !shape::read_mode(&ctx) {
        return;
    }

    // The chord comes from `shape`'s published value, resolved once
    // per frame from the keymap that dispatches. Nothing in this file spells a
    // key, and `crate::text`'s own test forbids the catalog spelling one
    // either — so there is no place left for the sentence and the binding to
    // disagree.
    let exit = shape::exit_chord(&ctx);

    let width = (ui.available_width() * EXIT_WIDTH_FRACTION).max(0.0);
    let mut line = String::new();
    let rect = ui
        .allocate_ui_with_layout(
            Vec2::new(width, height),
            Layout::left_to_right(Align::Center),
            |ui| {
                // First, so a narrow window elides the sentence and never the
                // way out: a phone has no keyboard for the chord.
                let leave = ui.button(t::leave_read_mode_button());
                pdfcer_gui_foundation::diag::ui_rect(REGION_LEAVE, leave.rect);
                if leave.clicked() {
                    shape::leave_read_mode(ui.ctx());
                }
                line = exit.as_deref().map_or_else(
                    || t::status_read_mode_unbound().to_owned(),
                    t::status_read_mode,
                );
                statement(ui, &line);
            },
        )
        .response
        .rect;

    pdfcer_gui_foundation::diag::ui_rect(REGION_READ_MODE_EXIT, rect);
    // Plain quoted strings rather than `Option`'s `Some("…")` debug form: the
    // harness's field parser gives `(` structural meaning, and an unbound chord
    // is expressed as the empty string. A trace shape a check has to
    // special-case is a trace shape a check gets wrong.
    let chord_field = exit.clone().unwrap_or_default();
    pdfcer_gui_foundation::diag::trace_changed(EXIT_SLOT, || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        //
        // `chord=` beside `line=` so a failing check can tell "the keymap
        // resolved nothing" from "the sentence dropped the chord it was
        // handed" — two different defects that produce the same missing text.
        // It is also the tie a check needs: `chord=` is what the KEYMAP
        // answered, `line=` is what the OPERATOR is shown, and asserting the
        // second quotes the first is the only external statement that a
        // re-introduced hard-coded chord would fail.
        format!("{EXIT_SLOT} chord={chord_field:?} line={line:?}")
    });
}

/// One elided label with the whole sentence on hover.
fn statement(ui: &mut egui::Ui, line: &str) {
    ui.add(egui::Label::new(line).truncate())
        .on_hover_text(line.to_owned());
    ui.separator();
}
