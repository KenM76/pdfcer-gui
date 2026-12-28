//! # `dialogs::settings::moving` — how zooming and flicking the pages feels

use egui::Ui;
use pdfcer_gui_touch::text as touch;

use super::widgets;
use crate::text::settings as t;
use pdfcer_gui_prefs::prefs::{MAX_SETTLE_MS, MIN_SETTLE_MS, Prefs};

/// The glide slider, published so a driven check can find it.
pub const GLIDE_REGION: &str = "settings.display.flick_glide"; // ui-text-exempt: trace region name, never displayed

/// How long a zoom must stop changing before the page is redrawn sharply.
pub fn zoom_settle(ui: &mut Ui, prefs: &mut Prefs) {
    widgets::header(
        ui,
        t::settle_title(),
        t::settle_silence(),
        t::settle_radius(),
    );
    ui.add(
        egui::Slider::new(&mut prefs.zoom_settle_ms, MIN_SETTLE_MS..=MAX_SETTLE_MS)
            .suffix(t::settle_suffix())
            .text(t::settle_slider_label()),
    );
    ui.label(egui::RichText::new(t::settle_note()).small().weak());
}

/// How far a finger flick carries the pages before they stop.
pub fn flick_glide(ui: &mut Ui, prefs: &mut Prefs) {
    widgets::header(ui, touch::TITLE, touch::SILENCE, touch::RADIUS);
    let slider = prefs.flick_glide.slider(ui);
    pdfcer_gui_base::diag::ui_rect_visible(GLIDE_REGION, slider.rect, ui.clip_rect());
}
