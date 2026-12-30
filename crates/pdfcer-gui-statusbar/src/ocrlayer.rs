//! # `app::status::ocrlayer` — what the OCR text layer is showing
//!
//! One line, drawn only while `view.ocr_overlay` is on.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/ocrlayer.md`.

use pdfcer_gui_base::opendoc::OpenDoc;

/// Put the line on the bar, if there is one to put.
pub(super) fn show(ui: &mut egui::Ui, doc: &OpenDoc) {
    let Some(raw) = doc.view.ocr_overlay else {
        return;
    };
    let percent = (pdfcer_gui_base::ocrlayerpref::painted_fraction(raw) * 100.0).round() as u32;
    let blocks = doc.page_text().map_or(0, |text| {
        text.runs
            .iter()
            .filter(|run| pdfcer_gui_base::ocrlayerpref::is_ocr_run(run))
            .count()
    });
    ui.label(pdfcer_gui_base::text::status::ocr_layer_line(
        percent, blocks,
    ));
    ui.separator();
}
