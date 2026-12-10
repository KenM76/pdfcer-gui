//! The "Ring" section.

use std::f64::consts::TAU;

use egui::Ui;
use pdfcer_align::{Ellipse, GripPoint, Point};

use crate::controls::{Deck, Number};
use crate::icons::AlignIcon;
use crate::model::{MAX_LENGTH, PanelAction, PanelForm, RingForm, RingShape, RingSource};
use crate::{rules, text};

#[rustfmt::skip]
const GRIP_IDS: [&str; 9] = [
    "ring.grip.0", "ring.grip.1", "ring.grip.2",
    "ring.grip.3", "ring.grip.4", "ring.grip.5",
    "ring.grip.6", "ring.grip.7", "ring.grip.8",
];
const ORDER_IDS: [&str; 3] = ["ring.order.placed", "ring.order.picked", "ring.order.stack"];

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    let follow = rules::follow(deck.view, form);
    let ring = &mut form.ring;
    ui.horizontal_wrapped(|ui| {
        use RingSource::{Numbers, SelectedEllipse};
        let numbers = (text::RING_NUMBERS, "");
        deck.choice(ui, "ring.numbers", &mut ring.source, Numbers, numbers);
        let ellipse = (text::RING_ELLIPSE, "");
        deck.choice(
            ui,
            "ring.ellipse",
            &mut ring.source,
            SelectedEllipse,
            ellipse,
        );
    });
    if ring.source == RingSource::Numbers {
        center(ui, deck, ring);
        size(ui, deck, ring);
    }
    angles(ui, deck, ring);
    grip(ui, deck, ring);
    let words = (text::FOLLOW, text::FOLLOW_TIP);
    deck.check(ui, "ring.follow", &mut ring.follow, words, follow);
    deck.order(ui, ORDER_IDS, &mut ring.order);
    let action = action(ring, deck.view.page_center, follow.is_ok());
    let rule = rules::ring(deck.view, form);
    deck.command(ui, AlignIcon::Ring, text::MAKE_RING, rule, || action);
}

fn center(ui: &mut Ui, deck: &mut Deck<'_>, ring: &mut RingForm) {
    let mut at = ring.center.unwrap_or(deck.view.page_center);
    let range = -MAX_LENGTH..=MAX_LENGTH;
    let across = Number::length(deck.view, "ring.center-x", text::CENTER_X, range.clone());
    let down = Number::length(deck.view, "ring.center-y", text::CENTER_Y, range);
    let x_changed = deck.number(ui, &across, &mut at.x);
    let y_changed = deck.number(ui, &down, &mut at.y);
    if x_changed || y_changed {
        ring.center = Some(at);
    }
    let rule = ring.center.map(|_| ()).ok_or(text::AT_PAGE_CENTER);
    let words = (text::PAGE_CENTER, text::PAGE_CENTER_TIP);
    if deck.plain_button(ui, "ring.page-center", words, rule) {
        ring.center = None;
    }
}

fn size(ui: &mut Ui, deck: &mut Deck<'_>, ring: &mut RingForm) {
    let range = 0.0..=2.0 * MAX_LENGTH;
    let wide = Number::length(deck.view, "ring.width", text::WIDTH, range.clone());
    let tall = Number::length(deck.view, "ring.height", text::HEIGHT, range);
    let (mut width, mut height) = (ring.rx * 2.0, ring.ry * 2.0);
    if deck.number(ui, &wide, &mut width) {
        ring.rx = width / 2.0;
    }
    if deck.number(ui, &tall, &mut height) {
        ring.ry = height / 2.0;
        if ring.keep_round {
            ring.rx = ring.ry;
        }
    }
    let words = (text::KEEP_ROUND, text::KEEP_ROUND_TIP);
    deck.check(ui, "ring.keep-round", &mut ring.keep_round, words, Ok(()));
    if ring.keep_round {
        ring.ry = ring.rx;
    }
}

fn angles(ui: &mut Ui, deck: &mut Deck<'_>, ring: &mut RingForm) {
    let words = (text::FULL_TURN, text::FULL_TURN_TIP);
    deck.check(ui, "ring.full-turn", &mut ring.full_turn, words, Ok(()));
    let label = if ring.full_turn {
        text::START
    } else {
        text::FROM
    };
    let start = Number::angle("ring.start", label);
    deck.number(ui, &start, &mut ring.start_deg);
    if !ring.full_turn {
        let end = Number::angle("ring.end", text::TO);
        deck.number(ui, &end, &mut ring.end_deg);
    }
}

fn grip(ui: &mut Ui, deck: &mut Deck<'_>, ring: &mut RingForm) {
    ui.horizontal_wrapped(|ui| {
        ui.label(text::POINT_ON_RING);
        let current = match ring.grip {
            GripPoint::Box { x, y } => Some((x, y)),
            GripPoint::TextAnchor => None,
        };
        if let Some((x, y)) = deck.nine_dots(ui, GRIP_IDS, current) {
            ring.grip = GripPoint::Box { x, y };
        }
        let words = (text::TEXT_START, "");
        let anchor = GripPoint::TextAnchor;
        deck.choice(ui, "ring.grip.text", &mut ring.grip, anchor, words);
    });
}

fn action(ring: &RingForm, page_center: Point, can_follow: bool) -> PanelAction {
    let shape = match ring.source {
        RingSource::SelectedEllipse => RingShape::SelectedEllipse,
        RingSource::Numbers => RingShape::Numbers(Ellipse {
            center: ring.center.unwrap_or(page_center),
            rx: ring.rx,
            ry: ring.ry,
            rotation: 0.0,
        }),
    };
    PanelAction::Ring {
        order: ring.order,
        shape,
        start: ring.start_deg.to_radians(),
        sweep: if ring.full_turn {
            TAU
        } else {
            (ring.end_deg - ring.start_deg).to_radians()
        },
        grip: ring.grip,
        follow: ring.follow && can_follow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_ring_sweeps_from_start_to_end() {
        let ring = RingForm {
            full_turn: false,
            follow: true,
            ..RingForm::default()
        };
        let made = action(&ring, Point::new(7.0, 8.0), false);
        let PanelAction::Ring {
            shape: RingShape::Numbers(ellipse),
            start,
            sweep,
            follow,
            ..
        } = made
        else {
            panic!("{made:?}")
        };
        assert!((start + TAU / 4.0).abs() < 1e-12);
        assert!((sweep - TAU / 2.0).abs() < 1e-12);
        assert!(!follow);
        assert_eq!(ellipse.center, Point::new(7.0, 8.0));
    }
}
