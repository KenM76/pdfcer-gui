//! The row at the foot of the window while a pick is outstanding, with its
//! Cancel. Nothing draws when no pick waits, so the desktop never shows it.

/// Draws the row when a pick waits; Cancel abandons it.
pub fn show(ctx: &egui::Context) {
    if !crate::keyed::waiting() {
        return;
    }
    egui::Area::new(egui::Id::new("pdfcer-filedialog-waiting"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -48.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(crate::text::waiting());
                    let cancel = ui
                        .button(crate::text::cancel())
                        .on_hover_text(crate::text::cancel_hover());
                    if cancel.clicked() {
                        crate::cancel();
                    }
                });
            });
        });
}
