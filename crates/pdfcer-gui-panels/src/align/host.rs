//! # `panels::align::host` — the app's buttons and region trace for the panel

use egui::{Button, Rect, Response, Ui, Vec2, WidgetInfo, WidgetType};
use pdfcer_gui_align::{AlignIcon, Host};

use pdfcer_gui_icons::{Icon, paint_icon_accented};

/// Side of a button, and of the drawing in it, in points.
const BUTTON: f32 = 32.0;
const DRAWING: f32 = 24.0;

/// Draws the panel's buttons with the app's icons, and traces each control's
/// rectangle cut to `clip`.
pub(super) struct AppHost {
    clip: Rect,
}

impl AppHost {
    pub(super) const fn new(clip: Rect) -> Self {
        Self { clip }
    }
}

impl Host for AppHost {
    fn icon_button(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        tooltip: &str,
        enabled: bool,
        selected: bool,
    ) -> Response {
        let button = Button::new("")
            .selected(selected)
            .min_size(Vec2::splat(BUTTON));
        let response = ui
            .add_enabled(enabled, button)
            .on_hover_text(tooltip)
            .on_disabled_hover_text(tooltip);
        let tint = if selected {
            egui_shell::theme::Theme::selected_widget_ink(ui.ctx())
        } else if enabled {
            ui.style().interact(&response).text_color()
        } else {
            ui.visuals().weak_text_color()
        };
        let drawing = Rect::from_center_size(response.rect.center(), Vec2::splat(DRAWING));
        paint_icon_accented(ui.painter(), Icon::Arrange(icon), drawing, tint, enabled);
        response
            .widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, tooltip));
        response
    }

    fn published(&mut self, id: &'static str, rect: Rect) {
        pdfcer_gui_base::diag::ui_rect_visible(id, rect, self.clip);
    }
}
