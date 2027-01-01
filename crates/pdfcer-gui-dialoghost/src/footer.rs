//! **The routes out of a dialog**: Enter, Escape and the footer's buttons.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-dialoghost/footer.md`.

use pdfcer_gui_foundation::diag;

use crate::Host;

// ---------------------------------------------------------------------------
// The footer's region names
// ---------------------------------------------------------------------------
//
// Consumed by `tools/ui-verify`, which presses controls by name. They are
// declared here, beside their only publisher, and they are GENERIC rather than
// per-dialog on purpose -- see [`Host::footer`], which argues both that choice
// and the one case it gives up.

/// The region the affirmative footer button publishes -- Print, OK, Save.
pub const REGION_ACCEPT: &str = "dialog.buttons.accept";

/// The region the cancelling footer button publishes.
pub const REGION_CANCEL: &str = "dialog.buttons.cancel";

/// The region the optional third footer button publishes, when there is one.
pub const REGION_KEEP: &str = "dialog.buttons.keep";

/// `response`, with `hover` attached to it when there is a sentence to attach.
fn explained(response: egui::Response, hover: &str) -> egui::Response {
    if hover.is_empty() {
        response
    } else {
        response.on_hover_text(hover)
    }
}

/// Where [`Host::read_keys`] tells [`Host::footer`] that a field held the keyboard
/// when the last pass ended. Keyed on the viewport, because `footer` is handed
/// a `Ui` and not the `Host`. Call it OUTSIDE `data`/`data_mut`:
/// `viewport_id` takes the context lock those hold, and nesting deadlocks.
fn enter_grace_key(ctx: &egui::Context) -> egui::Id {
    egui::Id::new("dialog-enter-grace").with(ctx.viewport_id())
}

/// What Enter and Escape did on this pass, read in the dialog's own window.
#[derive(Clone, Copy)]
pub(crate) struct Keys {
    /// Escape was pressed and no field held the keyboard: the dialog closes.
    pub(crate) cancels: bool,
    /// Enter or Escape was pressed at all.
    pressed: bool,
}

impl Host {
    /// Where *a field held the keyboard when the last pass ended* is kept — in
    /// the **child** window's memory, not the parent's.
    fn field_focus_key(&self) -> egui::Id {
        self.key.with("field-focus")
    }

    /// Read Escape and Enter for this pass, and hand [`Self::footer`] whether
    /// a field held the keyboard when the last one ended.
    ///
    /// The first press leaves the field; the second acts on the dialog. The
    /// question is asked of the PREVIOUS pass because egui clears a field's
    /// focus on these keys before any widget code runs, so asking now always
    /// answers no.
    //
    // typing-guard-exempt: this asks whether a WIDGET held the keyboard, not
    // whether anybody is composing. A canvas draft is not reachable from
    // inside a dialog.
    pub(crate) fn read_keys(&self, child: &egui::Context) -> Keys {
        let field_was_focused = child
            .data(|d| d.get_temp::<bool>(self.field_focus_key()))
            .unwrap_or(false);
        let escape = child.input(|i| i.key_pressed(egui::Key::Escape));
        let enter = child.input(|i| i.key_pressed(egui::Key::Enter));
        let grace = enter_grace_key(child);
        child.data_mut(|d| d.insert_temp(grace, field_was_focused));
        Keys {
            cancels: escape && !field_was_focused,
            pressed: escape || enter,
        }
    }

    /// Record, after the body has drawn, whether a field holds the keyboard.
    ///
    /// Not on a pass where Enter or Escape was pressed: egui may run that pass
    /// twice, and the second run of one press would find the flag cleared by
    /// the first and close the window.
    pub(crate) fn remember_field_focus(&self, child: &egui::Context, keys: Keys) {
        if !keys.pressed {
            // typing-guard-exempt: whether an egui WIDGET holds the keyboard,
            // which the next pass's Escape needs. Read before `data_mut`, which
            // holds the memory it reads.
            let field_focused = child.text_edit_focused();
            child.data_mut(|d| d.insert_temp(self.field_focus_key(), field_focused));
        }
    }

    /// **Put the body in its own scrolling space and pin the footer to the
    /// bottom of the window**, so the buttons are reachable at any size.
    pub fn scrolled<S, R>(
        ui: &mut egui::Ui,
        state: &mut S,
        body: impl FnOnce(&mut egui::Ui, &mut S),
        footer: impl FnOnce(&mut egui::Ui, &mut S) -> R,
    ) -> R {
        // The footer first: a panel takes its height out of the ui before
        // anything else is laid out, so the body only ever has what is left.
        // Salted from the ui, because two dialogs may be open at once.
        let out = egui::Panel::bottom(ui.id().with("dialog-footer"))
            .resizable(false)
            // The `ui.separator()` below is the rule the eye reads; a panel
            // separator as well would draw two.
            .show_separator_line(false)
            // No fill and no stroke. The window's background is already painted
            // by `show`, and a panel frame here would draw a second surface
            // inside the OS window's own border.
            .frame(egui::Frame::NONE.outer_margin(egui::Margin {
                top: 8,
                ..egui::Margin::ZERO
            }))
            .show(ui, |ui| {
                ui.separator();
                footer(ui, state)
            })
            .inner;
        egui::ScrollArea::vertical()
            // `auto_shrink` on the Y axis so a short body does not leave the
            // footer floating halfway down an over-tall window; off on X so the
            // body still gets the full width to wrap into.
            .auto_shrink([false, true])
            .show(ui, |ui| body(ui, state));
        out
    }

    /// **Draw a dialog's affirmative and cancelling buttons**, with Enter and
    /// Escape wired and the default drawn as the default.
    pub fn buttons(ui: &mut egui::Ui, accept: &str, cancel: &str) -> (bool, bool) {
        let (accepted, cancelled, _) = Self::footer(ui, (accept, ""), (cancel, ""), None);
        (accepted, cancelled)
    }

    /// **Every route out of a dialog**, laid out right-to-left, with Enter
    /// wired to the affirmative button and every button's rectangle published
    /// for the driven harness.
    pub fn footer(
        ui: &mut egui::Ui,
        accept: (&str, &str),
        cancel: (&str, &str),
        keep: Option<(&str, &str)>,
    ) -> (bool, bool, bool) {
        let enter = enter_accepts(ui.ctx());
        let mut accepted = false;
        let mut cancelled = false;
        let mut kept = false;
        // Laid right to left, so the first button drawn is the rightmost.
        // Windows puts the affirmative first: [Accept] [Keep] [Cancel].
        // macOS and the Linux desktops put it last: [Keep] [Cancel] [Accept].
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // The default action is a solid accent plate, never the 27 % canvas
            // selection wash, which made it look disabled.
            let mut draw_accept = |ui: &mut egui::Ui| {
                let (fill, text) = egui_shell::Theme::accent_pair(ui.ctx());
                let default =
                    egui::Button::new(egui::RichText::new(accept.0).color(text)).fill(fill);
                let response = explained(ui.add(default), accept.1);
                diag::ui_rect(REGION_ACCEPT, response.rect);
                if response.clicked() || enter {
                    accepted = true;
                }
            };
            let mut draw_cancel = |ui: &mut egui::Ui| {
                let response = explained(ui.button(cancel.0), cancel.1);
                diag::ui_rect(REGION_CANCEL, response.rect);
                if response.clicked() {
                    cancelled = true;
                }
            };
            let mut draw_keep = |ui: &mut egui::Ui| {
                if let Some((label, hover)) = keep {
                    let response = explained(ui.button(label), hover);
                    diag::ui_rect(REGION_KEEP, response.rect);
                    if response.clicked() {
                        kept = true;
                    }
                }
            };
            if cfg!(target_os = "windows") {
                draw_cancel(ui);
                draw_keep(ui);
                draw_accept(ui);
            } else {
                draw_accept(ui);
                draw_cancel(ui);
                draw_keep(ui);
            }
        });
        (accepted, cancelled, kept)
    }
}

/// Whether Enter was pressed in this dialog with no field holding the
/// keyboard, now or when the last pass ended.
fn enter_accepts(ctx: &egui::Context) -> bool {
    let grace = enter_grace_key(ctx);
    let field_had_it = ctx.data(|d| d.get_temp::<bool>(grace)).unwrap_or(false);
    // typing-guard-exempt: a dialog is a separate OS window with its own
    // focus, so "somebody is composing on the canvas" is not a fact about this
    // key. `pdfcer_gui_textedit::composing` would refuse Enter in Print while a
    // canvas draft is live. See the page.
    !ctx.text_edit_focused() && !field_had_it && ctx.input(|i| i.key_pressed(egui::Key::Enter))
}

#[cfg(test)]
mod tests {
    /// **The layout half of the print dialog's runaway, measured in a real
    /// laid-out frame — and it fails on the old ordering.**
    #[test]
    fn a_status_label_after_a_right_to_left_block_overflows_the_row() {
        const GIVEN: f32 = 400.0;

        fn row_width(ctx: &egui::Context, status_first: bool) -> f32 {
            let mut measured = 0.0;
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.set_max_width(GIVEN);
                let r = ui.horizontal(|ui| {
                    if status_first {
                        ui.label("Sent 3 pages");
                    }
                    // The shape `Host::buttons` uses. The layout is what
                    // matters here, not which widgets are inside it.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let _ = ui.button("Print");
                        let _ = ui.button("Close");
                    });
                    if !status_first {
                        ui.label("Sent 3 pages");
                    }
                });
                measured = r.response.rect.width();
            });
            measured
        }

        let ctx = egui::Context::default();
        // Warm one frame: egui sizes some widgets from the previous pass.
        let _ = row_width(&ctx, false);

        let buttons_first = row_width(&ctx, false);
        let status_first = row_width(&ctx, true);

        assert!(
            buttons_first > GIVEN,
            "the pre-fix ordering must overflow the row it was given (got {buttons_first} in {GIVEN}) — if this does not overflow, the mechanism behind the operator's runaway has changed and the fix below needs re-deriving, not just keeping"
        );
        assert!(
            status_first <= GIVEN + 0.5,
            "with the status drawn first the row must fit exactly the width it was given (got {status_first} in {GIVEN}); anything wider is an overflow that `Host::fit` will chase"
        );
    }
}
