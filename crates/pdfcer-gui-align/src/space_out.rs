//! The "Space out" section.

use egui::Ui;
use pdfcer_align::{Axis, Spot, Spread};

use crate::controls::{Deck, Number};
use crate::icons::AlignIcon;
use crate::model::{MAX_LENGTH, PanelAction, PanelForm};
use crate::{rules, text};

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    use AlignIcon as I;
    let across = [
        (I::StepLeft, Spot::Start),
        (I::StepMidX, Spot::Mid),
        (I::StepRight, Spot::End),
    ];
    let down = [
        (I::StepTop, Spot::Start),
        (I::StepMidY, Spot::Mid),
        (I::StepBottom, Spot::End),
    ];
    row(ui, deck, form, (text::ACROSS, Axis::X), across, I::GapX);
    row(ui, deck, form, (text::DOWN, Axis::Y), down, I::GapY);
    ui.horizontal_wrapped(|ui| {
        let words = (text::USE_GAP, text::USE_GAP_TIP);
        deck.check(ui, "space.use-gap", &mut form.use_fixed_gap, words, Ok(()));
        let spec = Number::length(deck.view, "space.gap", "", -MAX_LENGTH..=MAX_LENGTH);
        deck.number(ui, &spec, &mut form.fixed_gap);
    });
    if deck.view.text_selected > 0 {
        let rule = rules::space_text(deck.view, form);
        deck.icon_row(ui, text::TEXT, |ui, d| {
            for (icon, axis) in [(I::StepTextX, Axis::X), (I::StepBaseline, Axis::Y)] {
                d.icon(ui, icon, rule, || PanelAction::DistributeText { axis });
            }
        });
    }
}

fn row(
    ui: &mut Ui,
    deck: &mut Deck<'_>,
    form: &PanelForm,
    (word, axis): (&'static str, Axis),
    spots: [(AlignIcon, Spot); 3],
    gap_icon: AlignIcon,
) {
    let steps = rules::steps(deck.view, form);
    let gaps = rules::gaps(deck.view, form);
    let how = Spread::Gaps(form.use_fixed_gap.then_some(form.fixed_gap));
    deck.icon_row(ui, word, |ui, d| {
        for (icon, spot) in spots {
            let how = Spread::Spots(spot);
            d.icon(ui, icon, steps, || PanelAction::Distribute { axis, how });
        }
        d.icon(ui, gap_icon, gaps, || PanelAction::Distribute { axis, how });
    });
}
