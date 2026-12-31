//! The status bar's one-line painter: a bounded, truncated sentence in the
//! bar's fixed row, whole on hover, with its rect published as a named region.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-decline/line.md`.

use egui::{Align, Layout, Vec2};

/// The height of the single row every control is laid out inside.
pub const ROW_HEIGHT_PTS: f32 = 24.0;

/// The share of the bar the render-notes line may occupy before eliding.
pub const NOTES_WIDTH_FRACTION: f32 = 0.45;

/// Draw one disclosure sentence into the bar's single row, and publish its
/// rect.
pub fn disclosure_line(ui: &mut egui::Ui, region: &str, line: &str) {
    let width = (ui.available_width() * NOTES_WIDTH_FRACTION).max(0.0);
    let rect = ui
        .allocate_ui_with_layout(
            Vec2::new(width, ROW_HEIGHT_PTS),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(egui::Label::new(egui::RichText::new(line).small()).truncate())
                    .on_hover_text(line.to_owned());
            },
        )
        .response
        .rect;
    pdfcer_gui_base::diag::ui_rect(region, rect);
}
