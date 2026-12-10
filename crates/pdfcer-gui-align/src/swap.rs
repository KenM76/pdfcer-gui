//! The "Swap & shuffle" section.

use egui::Ui;

use crate::controls::Deck;
use crate::icons::AlignIcon;
use crate::model::{CycleChoice, PanelAction, PanelForm};
use crate::{rules, text};

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    let rule = rules::two(deck.view, form);
    for (icon, label, cycle) in [
        (
            AlignIcon::SwapPicked,
            text::SWAP_PICKED,
            CycleChoice::Selection,
        ),
        (
            AlignIcon::SwapStack,
            text::SWAP_STACK,
            CycleChoice::Stacking,
        ),
        (
            AlignIcon::SwapClock,
            text::SWAP_CLOCK,
            CycleChoice::Clockwise,
        ),
    ] {
        deck.command(ui, icon, label, rule, || PanelAction::Exchange(cycle));
    }
    ui.horizontal_wrapped(|ui| {
        let across = (text::ACROSS, text::SHUFFLE_ACROSS_TIP);
        deck.check(ui, "shuffle.across", &mut form.scatter_x, across, Ok(()));
        let down = (text::DOWN, text::SHUFFLE_DOWN_TIP);
        deck.check(ui, "shuffle.down", &mut form.scatter_y, down, Ok(()));
    });
    let rule = rules::shuffle(deck.view, form);
    let (along_x, along_y) = (form.scatter_x, form.scatter_y);
    deck.command(ui, AlignIcon::Shuffle, text::SHUFFLE, rule, || {
        PanelAction::Randomize { along_x, along_y }
    });
}
