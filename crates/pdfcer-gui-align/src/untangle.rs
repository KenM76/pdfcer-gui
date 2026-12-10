//! The "Untangle" section.

use egui::Ui;

use crate::controls::{Deck, Number};
use crate::icons::AlignIcon;
use crate::model::{MAX_LENGTH, PanelAction, PanelForm};
use crate::{rules, text};

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    let range = 0.0..=MAX_LENGTH;
    let across = Number::length(deck.view, "untangle.gap-x", text::GAP_ACROSS, range.clone());
    let down = Number::length(deck.view, "untangle.gap-y", text::GAP_DOWN, range);
    deck.number(ui, &across, &mut form.overlap_x);
    deck.number(ui, &down, &mut form.overlap_y);
    let rule = rules::two(deck.view, form);
    let (gap_x, gap_y) = (form.overlap_x, form.overlap_y);
    deck.command(ui, AlignIcon::Separate, text::SEPARATE, rule, || {
        PanelAction::Separate { gap_x, gap_y }
    });
    deck.command(ui, AlignIcon::EvenOut, text::EVEN_OUT, rule, || {
        PanelAction::EvenOut
    });
}
