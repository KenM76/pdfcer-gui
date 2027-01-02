//! # `rasterchoices` — how picture edges, thin letters and tiny shapes are drawn
//!
//! The *How pages are drawn* page: four questions, each edited in
//! `draft.working.raster_choices`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/rasterchoices.md`.

use egui::Ui;

use super::{Draft, widgets};
use crate::text::settings as t;

/// Every answer's region, `<this>.<store key>.<answer>`.
pub const REGION_PREFIX: &str = "settings.raster"; // ui-text-exempt: trace region name, never displayed

/// The stored word for "no choice made".
const UNSET: &str = "default"; // ui-text-exempt: a settings-file value, never displayed

/// One answer to a question.
struct Answer {
    /// The value the settings file holds for it.
    value: &'static str,
    /// What applies when nothing is stored; picking it stores nothing.
    normal: bool,
    label: &'static str,
    note: &'static str,
}

/// Draw the page.
pub fn group(ui: &mut Ui, draft: &mut Draft) {
    picture_edges(ui, draft);
    ui.add_space(10.0);
    thin_letters(ui, draft);
    ui.add_space(10.0);
    tiny_shapes(ui, draft);
    ui.add_space(10.0);
    letter_shapes(ui, draft);
}

fn picture_edges(ui: &mut Ui, draft: &mut Draft) {
    widgets::header(
        ui,
        t::picture_edges_title(),
        t::picture_edges_silence(),
        t::raster_radius(),
    );
    answers(ui, draft, "image_edges", &t::picture_edges().map(answer)); // ui-text-exempt: a settings-file key
}

fn thin_letters(ui: &mut Ui, draft: &mut Draft) {
    widgets::header(
        ui,
        t::thin_letters_title(),
        t::thin_letters_silence(),
        t::raster_radius(),
    );
    answers(
        ui,
        draft,
        "text_stroke_width",
        &t::thin_letters().map(answer),
    ); // ui-text-exempt: a settings-file key
}

fn tiny_shapes(ui: &mut Ui, draft: &mut Draft) {
    widgets::header(
        ui,
        t::tiny_shapes_title(),
        t::tiny_shapes_silence(),
        t::raster_radius(),
    );
    answers(ui, draft, "sub_pixel_fill", &t::tiny_shapes().map(answer)); // ui-text-exempt: a settings-file key
}

fn letter_shapes(ui: &mut Ui, draft: &mut Draft) {
    widgets::header(
        ui,
        t::letter_shapes_title(),
        t::letter_shapes_silence(),
        t::raster_radius(),
    );
    answers(ui, draft, "glyph_raster", &t::letter_shapes().map(answer)); // ui-text-exempt: a settings-file key
}

/// The catalog's `(value, normal, label, note)` as an [`Answer`].
fn answer((value, normal, label, note): t::RasterAnswer) -> Answer {
    Answer {
        value,
        normal,
        label,
        note,
    }
}

/// One radio per answer; the one in force is selected, whether it was stored
/// or is what applies with nothing stored.
fn answers(ui: &mut Ui, draft: &mut Draft, key: &'static str, answers: &[Answer]) {
    let choices = &mut draft.working.raster_choices;
    let stored = choices.get(key).flatten().unwrap_or(UNSET);
    ui.push_id(key, |ui| {
        for a in answers {
            let in_force = stored == a.value || (a.normal && stored == UNSET);
            let mut picked = in_force;
            let radio = widgets::option(ui, &mut picked, true, a.label, Some(a.note));
            let region = format!("{REGION_PREFIX}.{key}.{}", a.value); // ui-text-exempt: trace region name, never displayed
            pdfcer_gui_base::diag::ui_rect_visible(&region, radio.rect, ui.clip_rect());
            if radio.clicked() && !in_force {
                let value = if a.normal { UNSET } else { a.value };
                // Every key and value offered is one the store accepts; the
                // module's tests click each of them.
                let _ = choices.set(key, value);
            }
        }
    });
}

#[cfg(test)]
mod tests;
