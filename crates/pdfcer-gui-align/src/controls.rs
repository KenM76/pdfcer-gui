//! Controls shared by the sections, each published to the host and obeying a rule.

use std::ops::RangeInclusive;

use egui::{
    Align, Button, Checkbox, CollapsingHeader, DragValue, Layout, RadioButton, Rect, Response,
    Sense, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
};
use pdfcer_align::Spot;

use crate::host::{Host, ICON_SIDE};
use crate::icons::AlignIcon;
use crate::model::{OrderChoice, PanelAction, PanelView};
use crate::rules::Rule;
use crate::text;

/// Space between icon buttons.
const ICON_GAP: f32 = 3.0;
/// Width of the word leading a row.
const WORD_WIDTH: f32 = 44.0;
/// Side of one dot in the nine-dot picker.
const DOT_SIDE: f32 = 18.0;

/// A number field: its published id, label, unit, points per unit and range in points.
pub(crate) struct Number {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) tip: &'static str,
    pub(crate) unit: &'static str,
    pub(crate) scale: f64,
    pub(crate) range: RangeInclusive<f64>,
}

impl Number {
    /// A length shown in the view's unit.
    pub(crate) fn length(
        view: &PanelView,
        id: &'static str,
        label: &'static str,
        range: RangeInclusive<f64>,
    ) -> Self {
        let ppu = view.points_per_unit;
        Self {
            id,
            label,
            tip: "",
            unit: view.unit_label,
            scale: if ppu.is_finite() && ppu > 0.0 {
                ppu
            } else {
                1.0
            },
            range,
        }
    }

    /// An angle in degrees.
    pub(crate) fn angle(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            tip: text::ANGLE_TIP,
            unit: text::DEGREES,
            scale: 1.0,
            range: -360.0..=360.0,
        }
    }
}

/// Everything a section needs while drawing, and the action collected so far.
pub(crate) struct Deck<'a> {
    host: &'a mut dyn Host,
    pub(crate) view: &'a PanelView,
    action: Option<PanelAction>,
}

impl<'a> Deck<'a> {
    pub(crate) fn new(host: &'a mut dyn Host, view: &'a PanelView) -> Self {
        Self {
            host,
            view,
            action: None,
        }
    }

    pub(crate) fn into_action(self) -> Option<PanelAction> {
        self.action
    }

    pub(crate) fn publish(&mut self, id: &'static str, rect: Rect) {
        self.host.published(id, rect);
    }

    /// Keeps the first action of the frame.
    fn fire(&mut self, response: &Response, rule: Rule, action: impl FnOnce() -> PanelAction) {
        if response.clicked() && rule.is_ok() && self.action.is_none() {
            self.action = Some(action());
        }
    }

    pub(crate) fn section(
        &mut self,
        ui: &mut Ui,
        id: &'static str,
        title: &'static str,
        open: bool,
        add: impl FnOnce(&mut Ui, &mut Self),
    ) {
        let shown = CollapsingHeader::new(title)
            .id_salt(id)
            .default_open(open)
            .show_unindented(ui, |ui| add(ui, self));
        self.publish(id, shown.header_response.rect);
    }

    /// A wrapping row of icon buttons after a leading word.
    pub(crate) fn icon_row(
        &mut self,
        ui: &mut Ui,
        word: &'static str,
        add: impl FnOnce(&mut Ui, &mut Self),
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(ICON_GAP);
            let layout = Layout::left_to_right(Align::Center);
            ui.allocate_ui_with_layout(Vec2::new(WORD_WIDTH, ICON_SIDE), layout, |ui| {
                ui.set_min_size(Vec2::new(WORD_WIDTH, ICON_SIDE));
                ui.label(word);
            });
            add(ui, self);
        });
    }

    pub(crate) fn icon(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        rule: Rule,
        action: impl FnOnce() -> PanelAction,
    ) {
        let tip = tooltip(icon, rule);
        let response = self.host.icon_button(ui, icon, &tip, rule.is_ok(), false);
        self.publish(icon.id(), response.rect);
        self.fire(&response, rule, action);
    }

    pub(crate) fn command(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        label: &str,
        rule: Rule,
        action: impl FnOnce() -> PanelAction,
    ) {
        self.switch(ui, icon, (label, false), rule, action);
    }

    /// A command whose label comes with whether it is already on.
    pub(crate) fn switch(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        (label, on): (&str, bool),
        rule: Rule,
        action: impl FnOnce() -> PanelAction,
    ) {
        let tip = tooltip(icon, rule);
        let response = self
            .host
            .command_button(ui, icon, label, &tip, rule.is_ok(), on);
        self.publish(icon.id(), response.rect);
        self.fire(&response, rule, action);
    }

    /// A small text button; true when clicked.
    pub(crate) fn plain_button(
        &mut self,
        ui: &mut Ui,
        id: &'static str,
        (label, tip): (&str, &str),
        rule: Rule,
    ) -> bool {
        let button = ui.add_enabled(rule.is_ok(), Button::new(label));
        let response = explain(button, tip, rule);
        self.publish(id, response.rect);
        response.clicked()
    }

    pub(crate) fn check(
        &mut self,
        ui: &mut Ui,
        id: &'static str,
        value: &mut bool,
        (label, tip): (&str, &str),
        rule: Rule,
    ) {
        let check = ui.add_enabled(rule.is_ok(), Checkbox::new(value, label));
        let response = explain(check, tip, rule);
        self.publish(id, response.rect);
    }

    /// One radio button of a choice.
    pub(crate) fn choice<T: PartialEq>(
        &mut self,
        ui: &mut Ui,
        id: &'static str,
        value: &mut T,
        option: T,
        (label, tip): (&str, &str),
    ) {
        let radio = ui.add(RadioButton::new(*value == option, label));
        let response = explain(radio, tip, Ok(()));
        self.publish(id, response.rect);
        if response.clicked() {
            *value = option;
        }
    }

    /// Edits `value` (points) in display units; true when it changed.
    pub(crate) fn number(&mut self, ui: &mut Ui, spec: &Number, value: &mut f64) -> bool {
        let (low, high) = (*spec.range.start(), *spec.range.end());
        let mut shown = *value / spec.scale;
        let response = ui
            .horizontal(|ui| {
                let label = ui.label(spec.label);
                let field = DragValue::new(&mut shown)
                    .range(low / spec.scale..=high / spec.scale)
                    .speed(1.0 / spec.scale)
                    .max_decimals(3)
                    .suffix(spec.unit);
                ui.add(field).labelled_by(label.id)
            })
            .inner;
        let response = explain(response, spec.tip, Ok(()));
        self.publish(spec.id, response.rect);
        if response.changed() {
            *value = (shown * spec.scale).clamp(low, high);
        }
        response.changed()
    }

    /// A stepper for a whole number in `1..=max`. `value` keeps a larger number
    /// until edited, so a brief small selection does not lose it.
    pub(crate) fn stepper(&mut self, ui: &mut Ui, id: &'static str, value: &mut usize, max: usize) {
        let mut shown = (*value).clamp(1, max);
        let response = ui
            .horizontal(|ui| {
                let label = ui.label(text::COUNT);
                let field = DragValue::new(&mut shown).range(1..=max).speed(0.1);
                ui.add(field).labelled_by(label.id)
            })
            .inner;
        self.publish(id, response.rect);
        if response.changed() {
            *value = shown;
        }
    }

    pub(crate) fn order(&mut self, ui: &mut Ui, ids: [&'static str; 3], value: &mut OrderChoice) {
        ui.label(text::ORDER);
        ui.horizontal_wrapped(|ui| {
            let options = [
                (OrderChoice::Spatial, text::ORDER_SPATIAL),
                (OrderChoice::Selection, text::ORDER_SELECTION),
                (OrderChoice::Stacking, text::ORDER_STACKING),
            ];
            for (id, (option, label)) in ids.into_iter().zip(options) {
                self.choice(ui, id, value, option, (label, ""));
            }
        });
    }

    /// Nine dots for picking a place in a box; returns the one clicked.
    pub(crate) fn nine_dots(
        &mut self,
        ui: &mut Ui,
        ids: [&'static str; 9],
        current: Option<(Spot, Spot)>,
    ) -> Option<(Spot, Spot)> {
        const SPOTS: [Spot; 3] = [Spot::Start, Spot::Mid, Spot::End];
        let (area, _) = ui.allocate_exact_size(Vec2::splat(DOT_SIDE * 3.0), Sense::hover());
        let frame = ui.visuals().widgets.noninteractive;
        ui.painter().rect_stroke(
            area,
            frame.corner_radius,
            frame.bg_stroke,
            StrokeKind::Inside,
        );
        let mut picked = None;
        for (k, id) in ids.into_iter().enumerate() {
            let spot = (SPOTS[k % 3], SPOTS[k / 3]);
            let at = Vec2::new((k % 3) as f32, (k / 3) as f32) * DOT_SIDE;
            let rect = Rect::from_min_size(area.min + at, Vec2::splat(DOT_SIDE));
            let response = dot(ui, id, rect, text::NINE_SPOTS[k], current == Some(spot));
            if response.clicked() {
                picked = Some(spot);
            }
            self.publish(id, rect);
        }
        picked
    }
}

fn dot(ui: &Ui, id: &'static str, rect: Rect, name: &'static str, on: bool) -> Response {
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, name));
    let visuals = ui.style().interact_selectable(&response, on);
    let side = if on || response.hovered() { 10.0 } else { 5.0 };
    let mark = Rect::from_center_size(rect.center(), Vec2::splat(side));
    let fill = if on {
        visuals.bg_fill
    } else {
        visuals.fg_stroke.color
    };
    ui.painter().rect_filled(mark, 2.0, fill);
    if response.has_focus() {
        let stroke = ui.visuals().widgets.hovered.fg_stroke;
        ui.painter()
            .rect_stroke(rect, 2.0, stroke, StrokeKind::Inside);
    }
    response.on_hover_text(name)
}

fn tooltip(icon: AlignIcon, rule: Rule) -> String {
    match rule {
        Ok(()) => icon.tooltip().to_owned(),
        Err(reason) => text::with_reason(icon.tooltip(), reason),
    }
}

/// Adds the tooltip, or the reason when disabled.
pub(crate) fn explain(response: Response, tip: &str, rule: Rule) -> Response {
    match rule {
        Err(reason) if tip.is_empty() => response.on_disabled_hover_text(reason),
        Err(reason) => response.on_disabled_hover_text(text::with_reason(tip, reason)),
        Ok(()) if tip.is_empty() => response,
        Ok(()) => response.on_hover_text(tip),
    }
}
