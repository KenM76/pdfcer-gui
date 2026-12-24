//! The filter strip: author and type choosers, the note switch, the sort and *Show all*.

use super::model::CommentRow;
use super::{REGION_FILTER_CLEAR, filter};
use crate::text::panels::comments as t;

/// **The filter strip** — two choosers, a switch, an ordering and a way back.
pub(crate) fn filter_strip(ui: &mut egui::Ui, all: &[CommentRow], state: &mut filter::Filter) {
    let authors = filter::authors(all);
    let subtypes = filter::subtypes(all);
    ui.horizontal_wrapped(|ui| {
        chooser(
            ui,
            "comments-filter-author", // ui-text-exempt: internal widget id, never displayed
            t::comment_filter_author(),
            &authors,
            &mut state.author,
        );
        chooser(
            ui,
            "comments-filter-type", // ui-text-exempt: internal widget id, never displayed
            t::comment_filter_type(),
            &subtypes,
            &mut state.subtype,
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut state.with_note_only, t::comment_filter_with_note());
        egui::ComboBox::from_id_salt("comments-sort") // ui-text-exempt: internal widget id, never displayed
            .selected_text(sort_label(state.sort))
            .show_ui(ui, |ui| {
                for sort in filter::Sort::ALL {
                    ui.selectable_value(&mut state.sort, *sort, sort_label(*sort));
                }
            })
            .response
            .on_hover_text(t::comment_sort_label());
        if state.is_narrowing() {
            let clear = ui.button(t::comment_filter_clear());
            crate::diag::ui_rect_visible(REGION_FILTER_CLEAR, clear.rect, ui.clip_rect());
            if clear.clicked() {
                // The ORDERING survives, and the narrowing does not. They
                // are different acts: *Show all* is the answer to "what am I
                // missing", and an operator who asked for the list by author
                // did not ask for that to be undone as well.
                state.author = None;
                state.subtype = None;
                state.with_note_only = false;
                // …and the status, which is why `Filter` holds it. A
                // narrowing the operator can set and cannot lift from the one
                // control labelled *Show all* is the trap version of a filter.
                state.status = None;
            }
        }
    });
}

/// One "All, or exactly this one" chooser over a list of document values.
fn chooser(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    values: &[String],
    chosen: &mut Option<String>,
) {
    // The chooser's resting text is the LABEL, not "All": a strip reading
    // `All  All  [ ] With text only` names nothing, and the operator has to
    // open a menu to find out what the first one was about.
    let selected = chosen.clone().unwrap_or_else(|| label.to_owned());
    egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            ui.selectable_value(chosen, None, t::comment_filter_all());
            for value in values {
                ui.selectable_value(chosen, Some(value.clone()), value);
            }
        })
        .response
        .on_hover_text(label);
}

/// The label for one ordering.
fn sort_label(sort: filter::Sort) -> &'static str {
    match sort {
        filter::Sort::Document => t::comment_sort_document(),
        filter::Sort::Author => t::comment_sort_author(),
        filter::Sort::Subtype => t::comment_sort_subtype(),
    }
}
