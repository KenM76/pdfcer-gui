//! # `app::keyclaim` — Tab taken from egui's focus walk before the frame reads it
//!
//! An egui plugin registered after the scripted pointer, so a driven Tab and an
//! OS Tab take the same route. A form-field or object ring takes Tab through
//! [`crate::canvas::tabnav::claim`]; an open text draft takes it through
//! [`crate::canvas::textedit::claim_tab`]. Either way egui never moves keyboard
//! focus on it, so a later Enter cannot press whatever button focus landed on.
//! An open draft also keeps the arrow keys
//! ([`crate::canvas::textedit::hold_arrows`]). Every change of root keyboard
//! focus is traced as `keyboard-focus`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/keyclaim.md`.

/// The plugin; [`super::configure_context`] adds it after the scripted pointer.
#[derive(Default)]
pub struct KeyClaim {
    /// Root keyboard focus at the end of the last pass.
    focus: Option<egui::Id>,
}

impl egui::Plugin for KeyClaim {
    fn debug_name(&self) -> &'static str {
        "pdfcer-key-claim"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        note_escape_from_field(ctx, input);
        // The draft first: the canvas keeps egui focus while a draft is open,
        // so the object ring would otherwise take the Tab the draft types.
        crate::canvas::textedit::claim_tab(ctx, input);
        crate::canvas::tabnav::claim(ctx, input);
        crate::canvas::textedit::hold_arrows(ctx, input);
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        if ctx.viewport_id() != egui::ViewportId::ROOT {
            return;
        }
        let now = ctx.memory(egui::Memory::focused);
        if now == self.focus {
            return;
        }
        self.focus = now;
        let draft = crate::canvas::textedit::read(ctx).is_some();
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "keyboard-focus to={} draft={draft}",
                now.map_or_else(|| "none".to_owned(), |id| format!("{:x}", id.value()))
            )
        });
    }
}

/// Memory key of the text field this pass's Escape took focus from.
fn escaped_key() -> egui::Id {
    egui::Id::new("pdfcer-escape-left-field")
}

/// Record which text field an Escape in `input` leaves. egui drops focus on
/// Escape before any widget runs, so without this the canvas sees no field
/// focused and spends the key on the selection, and the field never learns it
/// was left.
fn note_escape_from_field(ctx: &egui::Context, input: &egui::RawInput) {
    let escape = input.events.iter().any(|e| {
        matches!(
            e,
            egui::Event::Key { key: egui::Key::Escape, pressed: true, modifiers, .. }
                if !modifiers.any()
        )
    });
    let field = ctx
        .memory(egui::Memory::focused)
        .filter(|&id| escape && egui::text_edit::TextEditState::load(ctx, id).is_some());
    ctx.data_mut(|d| match field {
        Some(id) => {
            d.insert_temp(escaped_key(), id);
        }
        None => {
            d.remove::<egui::Id>(escaped_key());
        }
    });
}

/// The text field this pass's Escape left, if one did. The key belongs to
/// that field: the field commits on it and the canvas leaves it alone.
#[must_use]
pub fn escaped_field(ctx: &egui::Context) -> Option<egui::Id> {
    ctx.data(|d| d.get_temp::<egui::Id>(escaped_key()))
}
