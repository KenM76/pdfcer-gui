//! # `panels::properties::penlines` — how the next new text's lines are set
//!
//! The text pen's alignment and line spacing, beside its font, size and colour.
//! They reach text with more than one line: a dragged box, or a click typed
//! into on several lines.

use egui::Ui;
use pdfcer_core::text_edit::BlockAlignment;
use pdfcer_gui_base::diag;
use pdfcer_gui_base::text::panels::properties as rt;
use pdfcer_gui_textedit::pen::TextPen;
use pdfcer_gui_textprops::spacing::{self, Showing};
use pdfcer_gui_textprops::text::spacing as t;

/// The pen's alignment picker; its rows add `.<alignment token>`.
pub const REGION_TEXT_PEN_ALIGN: &str = "properties.tool.text_pen_align"; // ui-text-exempt: trace region name, never displayed
/// The pen's line-spacing chooser; its popup adds `.popup`, `.preset.<n>` and `.exact`.
pub const REGION_TEXT_PEN_SPACING: &str = "properties.tool.text_pen_spacing"; // ui-text-exempt: trace region name, never displayed

/// The alignments in the order of the names the Align row shows.
const ALIGNMENTS: [BlockAlignment; 4] = [
    BlockAlignment::Left,
    BlockAlignment::Center,
    BlockAlignment::Right,
    BlockAlignment::Justified,
];

/// The two rows.
pub(super) fn rows(ui: &mut Ui, pen: &mut TextPen) {
    ui.horizontal_wrapped(|ui| {
        ui.label(t::pen_alignment_label())
            .on_hover_text(t::pen_lines_hint());
        let names = rt::text_align_names();
        let shown = ALIGNMENTS
            .iter()
            .position(|a| *a == pen.alignment)
            .map_or(names[0], |at| names[at]);
        let combo = egui::ComboBox::from_id_salt("properties-text-pen-align") // ui-text-exempt: an egui id salt, never displayed
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (alignment, name) in ALIGNMENTS.into_iter().zip(names) {
                    let row = ui.selectable_value(&mut pen.alignment, alignment, name);
                    let token = pdfcer_gui_foundation::linespacing::alignment_token(alignment);
                    diag::ui_rect(&format!("{REGION_TEXT_PEN_ALIGN}.{token}"), row.rect); // ui-text-exempt: trace region name, never displayed
                }
            });
        diag::ui_rect_visible(REGION_TEXT_PEN_ALIGN, combo.response.rect, ui.clip_rect());
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(t::label()).on_hover_text(t::pen_lines_hint());
        let showing = Showing::Chosen(pen.spacing, pen.size());
        let salt = "properties-text-pen-spacing"; // ui-text-exempt: an egui id salt, never displayed
        if let Some(choice) = spacing::chooser(ui, salt, showing, 110.0, REGION_TEXT_PEN_SPACING) {
            pen.spacing = choice;
        }
    });
}
