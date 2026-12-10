//! The "Line up" section.

use egui::{Button, ComboBox, Ui};
use pdfcer_align::{AlignOptions, Axis, Place, Reference};

use crate::controls::{Deck, explain};
use crate::icons::AlignIcon;
use crate::model::{PanelAction, PanelForm};
use crate::{rules, text};

const MATCHES: [(&str, Reference); 7] = [
    ("match.selection", Reference::Selection),
    ("match.first", Reference::First),
    ("match.last", Reference::Last),
    ("match.biggest", Reference::Biggest),
    ("match.smallest", Reference::Smallest),
    ("match.page", Reference::Page),
    ("match.drawing", Reference::Drawing),
];

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    match_to(ui, deck, form);
    let view = deck.view;
    let group = rules::as_group(view, form);
    let words = (text::AS_GROUP, text::AS_GROUP_TIP);
    deck.check(ui, "align.as-group", &mut form.as_group, words, group);
    rows(ui, deck, form, form.as_group && group.is_ok());
    if view.text_selected > 0 {
        let rule = rules::align_text(view, form);
        let reference = form.reference;
        deck.icon_row(ui, text::TEXT, |ui, d| {
            for (icon, axis) in [(AlignIcon::Baseline, Axis::Y), (AlignIcon::TextX, Axis::X)] {
                d.icon(ui, icon, rule, || PanelAction::AlignText {
                    axis,
                    reference,
                });
            }
        });
    }
    let on = view.handles_on;
    let rule = rules::two(view, form);
    deck.switch(ui, AlignIcon::Handles, (text::HANDLES, on), rule, || {
        PanelAction::SetHandles(!on)
    });
}

fn match_to(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    let label = ui.label(text::MATCH_TO);
    let shown = ComboBox::from_id_salt("align.match-to")
        .width(ui.available_width())
        .truncate()
        .selected_text(text::reference(form.reference))
        .show_ui(ui, |ui| {
            for (id, option) in MATCHES {
                let rule = rules::reference(deck.view, option);
                let button = Button::selectable(form.reference == option, text::reference(option));
                let response = explain(ui.add_enabled(rule.is_ok(), button), "", rule);
                deck.publish(id, response.rect);
                if response.clicked() {
                    form.reference = option;
                }
            }
        });
    let response = shown
        .response
        .labelled_by(label.id)
        .on_hover_text(text::MATCH_TO_TIP);
    deck.publish("align.match-to", response.rect);
}

fn rows(ui: &mut Ui, deck: &mut Deck<'_>, form: &PanelForm, as_group: bool) {
    let edge = rules::align(deck.view, form);
    let beside = rules::beside(deck.view, form);
    let reference = form.reference;
    let act = |x: Option<Place>, y: Option<Place>| {
        PanelAction::Align(AlignOptions {
            x,
            y,
            reference,
            as_group,
        })
    };
    deck.icon_row(ui, text::ACROSS, |ui, d| {
        d.icon(ui, AlignIcon::Left, edge, || act(Some(Place::Start), None));
        d.icon(ui, AlignIcon::CenterX, edge, || act(Some(Place::Mid), None));
        d.icon(ui, AlignIcon::Right, edge, || act(Some(Place::End), None));
        ui.separator();
        d.icon(ui, AlignIcon::Before, beside, || {
            act(Some(Place::Before), None)
        });
        d.icon(ui, AlignIcon::After, beside, || {
            act(Some(Place::After), None)
        });
    });
    deck.icon_row(ui, text::DOWN, |ui, d| {
        d.icon(ui, AlignIcon::Top, edge, || act(None, Some(Place::Start)));
        d.icon(ui, AlignIcon::CenterY, edge, || act(None, Some(Place::Mid)));
        d.icon(ui, AlignIcon::Bottom, edge, || act(None, Some(Place::End)));
        ui.separator();
        d.icon(ui, AlignIcon::Above, beside, || {
            act(None, Some(Place::Before))
        });
        d.icon(ui, AlignIcon::Below, beside, || {
            act(None, Some(Place::After))
        });
    });
    deck.icon_row(ui, text::BOTH, |ui, d| {
        d.icon(ui, AlignIcon::Center, edge, || {
            act(Some(Place::Mid), Some(Place::Mid))
        });
    });
}
