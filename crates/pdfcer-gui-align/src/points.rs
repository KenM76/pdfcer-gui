//! The "Points" section, shown while editing path points.

use egui::Ui;
use pdfcer_align::{Axis, PointTarget};

use crate::controls::Deck;
use crate::icons::AlignIcon;
use crate::model::{PanelAction, PanelForm};
use crate::{rules, text};

const TARGETS: [(&str, PointTarget, &str); 5] = [
    ("points.middle", PointTarget::Middle, text::POINTS_MIDDLE),
    ("points.first", PointTarget::First, text::MATCH_FIRST),
    ("points.last", PointTarget::Last, text::MATCH_LAST),
    ("points.min", PointTarget::Min, text::POINTS_MIN),
    ("points.max", PointTarget::Max, text::POINTS_MAX),
];

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    ui.label(text::POINTS_WITH);
    for (id, target, label) in TARGETS {
        deck.choice(ui, id, &mut form.point_target, target, (label, ""));
    }
    let to = form.point_target;
    let line = rules::line_up_points(deck.view, form);
    for (icon, label, axis) in [
        (AlignIcon::PointsLevel, text::POINTS_LEVEL, Axis::Y),
        (AlignIcon::PointsPlumb, text::POINTS_PLUMB, Axis::X),
    ] {
        deck.command(ui, icon, label, line, || PanelAction::LineUpPoints {
            axis,
            to,
        });
    }
    let space = rules::space_points(deck.view, form);
    for (icon, label, axis) in [
        (AlignIcon::PointsSpaceX, text::POINTS_SPACE_X, Axis::X),
        (AlignIcon::PointsSpaceY, text::POINTS_SPACE_Y, Axis::Y),
    ] {
        deck.command(ui, icon, label, space, || PanelAction::SpacePoints { axis });
    }
}
