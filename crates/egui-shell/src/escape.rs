//! Which text field an Escape left. egui drops focus on Escape before any
//! widget runs; the host records the field in its input hook so the field
//! can commit on the key and the canvas can leave the key alone.

/// Memory key of the text field this pass's Escape took focus from.
fn escaped_key() -> egui::Id {
    egui::Id::new("egui-shell-escape-left-field")
}

/// Record which text field an Escape in `input` leaves. egui drops focus on
/// Escape before any widget runs, so without this the canvas sees no field
/// focused and spends the key on the selection, and the field never learns it
/// was left.
pub fn note_escape_from_field(ctx: &egui::Context, input: &egui::RawInput) {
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
