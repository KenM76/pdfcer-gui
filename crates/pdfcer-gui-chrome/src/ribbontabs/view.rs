//! The **View** tab — what is on my screen, and how is the page laid out?
//!
//! Design and rationale: `docs/modules/pdfcer-gui-chrome/ribbontabs/view.md`.

use egui_shell::manifest::{Group, Item, Tab};
use egui_shell::ribbon::selected_condition;
use pdfcer_gui_base::text::ribbon;

use super::{OCR_BLEND, command, group, group_two_rows, icon_only};

/// The View tab. `ocr_layer_command` is the toggle whose selected state shows
/// the blend slider beside it.
pub fn tab(ocr_layer_command: &str) -> Tab {
    Tab::new("view", ribbon::tab_view())
        .with_icon("screen")
        .with_question(ribbon::question_view())
        .with_groups([
            page_display_group(),
            navigate_group(),
            zoom_group(),
            display_group(ocr_layer_command),
            panels_group(),
            window_group(),
        ])
}

/// How many pages are on screen: a radio set, fewest pages first.
fn page_display_group() -> Group {
    group_two_rows(
        "page_display",
        ribbon::group_view_page_display(),
        [
            command("view.page_single"),
            command("view.page_continuous"),
            command("view.page_facing"),
            command("view.page_facing_continuous"),
        ],
    )
}

/// What a click or a drag on the page does.
///
/// The three items that need an editable page are hidden rather than greyed
/// outside Edit, because this tab is shown in every mode and the reason never
/// changes within one. Each command refuses its chord there too.
fn navigate_group() -> Group {
    group(
        "navigate",
        ribbon::group_view_navigate(),
        [
            icon_only("view.tool_select"),
            icon_only("view.tool_node").shown_when("mode.edit_content"),
            icon_only("view.tool_text"),
            icon_only("view.tool_hand"),
            icon_only("view.tool_snapshot"),
            icon_only("view.smart_select").shown_when("mode.edit_content"),
            icon_only("view.text_chunks").shown_when("mode.edit_content"),
        ],
    )
}

/// The fixed levels first, then the two that frame something already chosen.
fn zoom_group() -> Group {
    group(
        "zoom",
        ribbon::group_view_zoom(),
        [
            command("view.zoom_actual"),
            command("view.zoom_fit_page"),
            command("view.zoom_fit_width"),
            command("view.zoom_fit_height"),
            command("view.zoom_selection"),
            command("view.zoom_region"),
        ],
    )
}

/// What is drawn: overlays first, then what changes the picture, then what
/// changes the layout, then the hidden text layer.
fn display_group(ocr_layer_command: &str) -> Group {
    group(
        "display",
        ribbon::group_view_display(),
        [
            icon_only("view.show_annotations"),
            icon_only("view.show_points"),
            icon_only("view.rulers"),
            icon_only("view.grid"),
            icon_only("view.guides"),
            icon_only("view.line_weights"),
            icon_only("view.skip_tiny_details"),
            icon_only("view.highlight_fields"),
            icon_only("view.overprint_preview"),
            icon_only("view.page_boxes"),
            icon_only("view.off_page"),
            icon_only("view.ocr_layer"),
            // The toggle's own selected condition, so a build without the
            // toggle cannot show the slider.
            Item::custom(OCR_BLEND).shown_when(selected_condition(ocr_layer_command)),
        ],
    )
}

/// The dock panels. Forms is last: it is the one that writes to the document.
fn panels_group() -> Group {
    group(
        "panels",
        ribbon::group_view_panels(),
        [
            command("view.panel_pages"),
            command("view.panel_bookmarks"),
            command("view.panel_layers"),
            command("view.panel_objects"),
            command("view.panel_signatures"),
            command("view.panel_tags"),
            command("view.output_preview"),
            command("view.preflight"),
            command("view.form_preview").shown_when("doc.xfa_dynamic"),
            command("view.panel_forms"),
        ],
    )
}

/// Which document is in front, then the shape of the window. Docking every
/// panel comes before resetting the layout: the gentler remedy first.
fn window_group() -> Group {
    group(
        "window",
        ribbon::group_view_window(),
        [
            command("view.previous_document"),
            command("view.next_document"),
            command("view.close_other_documents"),
            command("view.move_to_new_window"),
            command("view.move_to_window"),
            command("view.read_mode"),
            command("view.fullscreen"),
            command("view.dock_all_panels"),
            command("view.ribbon_auto_hide"),
            command("view.rail_auto_hide"),
            command("view.reset_layout"),
        ],
    )
    .with_summary(ribbon::group_view_window_summary())
}
