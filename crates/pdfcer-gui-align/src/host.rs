//! The app's side of drawing buttons.

use egui::{Button, Rect, Response, Ui, Vec2, WidgetInfo, WidgetType};

use crate::icons::AlignIcon;

/// Side of an icon button, in egui points.
pub(crate) const ICON_SIDE: f32 = 32.0;

/// Draws the panel's buttons with the app's own icon renderer and theme.
pub trait Host {
    /// Draws one 32×32 icon button and returns its response.
    ///
    /// `tooltip` must show on hover whether or not the button is `enabled`
    /// (disabled, it says why) and be the accessible name. `selected` draws it
    /// as switched on.
    fn icon_button(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        tooltip: &str,
        enabled: bool,
        selected: bool,
    ) -> Response;

    /// Draws a full-width button with an icon and a label, and returns its
    /// response. The default puts [`Host::icon_button`] beside a labelled
    /// button; a click on either counts.
    fn command_button(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        label: &str,
        tooltip: &str,
        enabled: bool,
        selected: bool,
    ) -> Response {
        ui.horizontal(|ui| {
            let left = self.icon_button(ui, icon, tooltip, enabled, selected);
            let size = Vec2::new(ui.available_width(), ICON_SIDE);
            let button = Button::new(label)
                .selected(selected)
                .min_size(size)
                .truncate();
            let right = ui
                .add_enabled(enabled, button)
                .on_hover_text(tooltip)
                .on_disabled_hover_text(tooltip);
            left.union(right)
        })
        .inner
    }

    /// Called with a stable id and screen rectangle for every control drawn.
    /// For UI test harnesses; does nothing by default.
    fn published(&mut self, id: &'static str, rect: Rect) {
        let _ = (id, rect);
    }
}

/// A [`Host`] that labels icon buttons with the icon's id instead of drawing it.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextHost;

impl Host for TextHost {
    fn icon_button(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        tooltip: &str,
        enabled: bool,
        selected: bool,
    ) -> Response {
        let button = Button::new(icon.id())
            .selected(selected)
            .min_size(Vec2::splat(ICON_SIDE));
        let response = ui
            .add_enabled(enabled, button)
            .on_hover_text(tooltip)
            .on_disabled_hover_text(tooltip);
        response
            .widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, tooltip));
        response
    }
}
