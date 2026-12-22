//! The override box for a ce dimension's caption, and its symbol palette.
//!
//! The box shows the override when one is set and `<DIM>` when none is: the
//! engine expands `<DIM>` into the measured caption, so the box always shows
//! what the caption is made of. Enter starts a new line; the text is sent when
//! the box loses focus (Tab, Escape, a click elsewhere). A box
//! holding only `<DIM>`, or nothing, restores the measurement (`None`).
//!
//! The palette lists the WinAnsi drafting characters and every drawn symbol
//! the engine offers (`caption_symbols::symbols`). A press inserts at the
//! caret and sends at once, so a symbol is applied even if the panel closes
//! before the box loses focus; the box keeps focus with the caret after it.

use egui::text::{CCursor, CCursorRange};
use egui::{Id, Ui};
use pdfcer_core::dimension::DIM_PLACEHOLDER;
use pdfcer_core::dimension::caption_symbols::{can_draw, symbols};

use super::LABEL_REGION;
use crate::text::panels::dimension as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::editactions::DimensionAction;

/// Prefix of each palette button's trace region; the suffix is the character's
/// code point in hex.
pub const SYMBOL_REGION: &str = "properties.dimension.symbol."; // ui-text-exempt: trace region name

/// WinAnsi characters a drawing commonly needs, offered before the engine's
/// drawn symbols. Filtered through `can_draw`, so the palette never offers a
/// character the caption would refuse.
const WINANSI: [char; 7] = ['°', '±', '×', '²', '³', 'µ', '½'];

/// The box, its palette and its notes.
pub(super) fn label_row(
    ui: &mut Ui,
    record: &pdfcer_core::dimension::DimensionRecord,
    actions: &mut Vec<Action>,
) {
    ui.separator();
    ui.label(t::label_heading());
    let ids = Ids::new(ui, record.id.0);
    let stored = record
        .label_override
        .clone()
        .unwrap_or_else(|| DIM_PLACEHOLDER.to_owned());
    // egui drops focus on Escape before the panel runs; the box was left this
    // pass, so its draft is still the one to send.
    let escaped = egui_shell::escape::escaped_field(ui.ctx()) == Some(ids.edit);
    let focused = escaped || ui.memory(|m| m.has_focus(ids.edit));
    let mut draft = if focused {
        ui.data(|d| d.get_temp::<String>(ids.draft))
            .unwrap_or_else(|| stored.clone())
    } else {
        stored
    };
    let on_palette = pressed_on(ui, ids.palette);
    // escape-disposition: commits — sent on the pass Escape leaves the box.
    let output = egui::TextEdit::multiline(&mut draft)
        .id(ids.edit)
        .desired_rows(2)
        .desired_width(f32::INFINITY)
        .show(ui);
    let response = output.response.response;
    crate::diag::ui_rect(LABEL_REGION, response.rect);
    if let Some(range) = output.cursor_range {
        ui.data_mut(|d| d.insert_temp(ids.caret, range.primary.index.0));
    }
    if escaped || (response.lost_focus() && !on_palette) {
        commit(record, &draft, "box", actions);
    }
    if let Some(ch) = palette(ui, ids.palette) {
        insert(ui, &ids, &mut draft, ch);
        commit(record, &draft, "palette", actions);
    }
    ui.data_mut(|d| d.insert_temp(ids.draft, draft.clone()));
    notes(ui, record, &draft);
}

/// The memory keys one dimension's box uses.
struct Ids {
    edit: Id,
    draft: Id,
    caret: Id,
    palette: Id,
}

impl Ids {
    fn new(ui: &Ui, dimension: u32) -> Self {
        let edit = ui.make_persistent_id(("dimension-label", dimension));
        Self {
            edit,
            draft: edit.with("draft"),
            caret: edit.with("caret"),
            palette: edit.with("palette"),
        }
    }
}

/// What the box asks for: `None` (the measurement) for an empty box or one
/// holding only `<DIM>`, otherwise the trimmed text with Windows line breaks
/// folded to `\n`.
fn requested(draft: &str) -> Option<String> {
    let text = draft.replace("\r\n", "\n");
    let text = text.trim();
    (!text.is_empty() && text != DIM_PLACEHOLDER).then(|| text.to_owned())
}

/// Characters in `draft` the caption cannot print, line breaks aside.
fn unprintable(draft: &str) -> String {
    draft
        .chars()
        .filter(|&c| c != '\n' && c != '\r' && !can_draw(c))
        .collect()
}

/// Send the draft when it differs from what is stored and every character in
/// it prints; the engine would refuse an unprintable one, and the note under
/// the box already names it.
fn commit(
    record: &pdfcer_core::dimension::DimensionRecord,
    draft: &str,
    source: &str,
    actions: &mut Vec<Action>,
) {
    let next = requested(draft);
    if next == record.label_override || !unprintable(draft).is_empty() {
        return;
    }
    crate::diag::trace(|| {
        let text = next.as_deref().unwrap_or("").replace('\n', "\\n");
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "dimension-label-requested id={} source={source} lines={} text={text}",
            record.id.0,
            next.as_deref().map_or(0, |s| s.lines().count()),
        )
    });
    actions.push(Action::Dimension(DimensionAction::SetLabel {
        dimension: record.id,
        label: next,
    }));
}

/// Whether this frame's click landed on the palette, as drawn last frame. The
/// box loses focus on that same frame (egui surrenders focus on a click, not a
/// press, and has cleared the press origin by then); that loss is not the
/// operator finishing, and the palette commits on its own.
fn pressed_on(ui: &Ui, palette: Id) -> bool {
    let Some(rect) = ui.data(|d| d.get_temp::<egui::Rect>(palette)) else {
        return false;
    };
    ui.input(|i| {
        i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))
    })
}

/// The palette; the character pressed this frame, if any.
fn palette(ui: &mut Ui, id: Id) -> Option<char> {
    let offered = WINANSI
        .iter()
        .copied()
        .filter(|&c| can_draw(c))
        .map(|c| (c, t::symbol_winansi_name(c)))
        .chain(symbols().iter().map(|s| (s.ch, s.name)));
    let mut pressed = None;
    let inner = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (ch, name) in offered {
            let button = ui.button(ch.to_string()).on_hover_text(name);
            crate::diag::ui_rect(
                &format!("{SYMBOL_REGION}{:04X}", u32::from(ch)),
                button.rect,
            );
            if button.clicked() {
                pressed = Some(ch);
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, inner.response.rect));
    pressed
}

/// Put `ch` at the remembered caret (the end when there is none), then give
/// the box focus with the caret just after it.
fn insert(ui: &Ui, ids: &Ids, draft: &mut String, ch: char) {
    let count = draft.chars().count();
    let at = ui
        .data(|d| d.get_temp::<usize>(ids.caret))
        .map_or(count, |c| c.min(count));
    let byte = draft.char_indices().nth(at).map_or(draft.len(), |(b, _)| b);
    draft.insert(byte, ch);
    let caret = CCursorRange::one(CCursor::new(at + 1));
    let mut state = egui::TextEdit::load_state(ui.ctx(), ids.edit).unwrap_or_default();
    state.cursor.set_char_range(Some(caret));
    egui::TextEdit::store_state(ui.ctx(), ids.edit, state);
    ui.data_mut(|d| d.insert_temp(ids.caret, at + 1));
    ui.memory_mut(|m| m.request_focus(ids.edit));
}

/// The notes under the box: unprintable characters first, because they block
/// the commit, then whether an override is in force, then the hint.
fn notes(ui: &mut Ui, record: &pdfcer_core::dimension::DimensionRecord, draft: &str) {
    let bad = unprintable(draft);
    if !bad.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, t::label_unprintable(&bad));
    }
    // The measured value is not shown here: `DimensionRecord` does not carry it,
    // only `DimensionLabelChange` returns it, at the moment of a change.
    if record.label_override.is_some() {
        ui.small(t::label_overridden());
    }
    ui.small(t::label_hint());
}

#[cfg(test)]
mod tests {
    use super::{requested, unprintable};

    #[test]
    fn the_placeholder_alone_or_nothing_restores_the_measurement() {
        assert_eq!(requested("<DIM>"), None);
        assert_eq!(requested("  <DIM>\n"), None);
        assert_eq!(requested(" \n "), None);
    }

    #[test]
    fn text_around_the_placeholder_and_line_breaks_are_kept() {
        assert_eq!(
            requested("2X <DIM>\r\nTHRU"),
            Some("2X <DIM>\nTHRU".to_owned())
        );
    }

    #[test]
    fn line_breaks_print_and_a_star_does_not() {
        assert_eq!(unprintable("⌀<DIM>\n±0.1"), "");
        assert_eq!(unprintable("A✓B"), "✓");
    }
}
