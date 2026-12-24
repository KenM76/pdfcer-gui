//! # `pdfcer_gui_settings::fonts` — the Settings window's Fonts group
//!
//! One control: the list of folders pdfcer searches when it has to embed a font
//! a document names but does not carry.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/fonts.md`.

use egui::Ui;
use pdfcer_core::settings::StylePolicy;

use pdfcer_gui_base::prefs::{Prefs, fonts};
use pdfcer_gui_base::text::settings as t;

use super::{Draft, widgets};

/// The Fonts group's rect, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const REGION: &str = "settings.fonts";
/// The Add button.
// ui-text-exempt: trace region name, never displayed
pub const ADD_REGION: &str = "settings.fonts.add";
/// The "use this computer's fonts" checkbox.
// ui-text-exempt: trace region name, never displayed
pub const OS_REGION: &str = "settings.fonts.use_os";
/// The faking-bold-and-italic radio group.
// ui-text-exempt: trace region name, never displayed
pub const STYLE_POLICY_REGION: &str = "settings.fonts.style_policy";

/// Draw the folder list and its two controls.
pub fn folders(ui: &mut Ui, prefs: &mut Prefs) {
    ui.label(t::font_folders_label());
    ui.small(t::font_folders_hint());
    ui.add_space(4.0);
    folder_list(ui, prefs);
    ui.add_space(4.0);
    add_button(ui, prefs);
    ui.add_space(8.0);
    ui.separator();
    os_fonts(ui, prefs);
    pdfcer_gui_base::diag::ui_rect(REGION, ui.min_rect());
}

/// The curated folders, each row with its own Remove, then the empty state.
fn folder_list(ui: &mut Ui, prefs: &mut Prefs) {
    let mut remove: Option<usize> = None;
    for (index, folder) in prefs.font_folders.iter().enumerate() {
        ui.horizontal(|ui| {
            if ui
                .small_button(t::font_folder_remove())
                .on_hover_text(t::font_folder_remove_hover())
                .clicked()
            {
                remove = Some(index);
            }
            // Truncated with the full path on hover: a row that grew to three
            // lines would push the buttons under it around.
            let text = folder.display().to_string();
            ui.add(egui::Label::new(&text).truncate())
                .on_hover_text(&text);
        });
    }
    if let Some(index) = remove {
        prefs.font_folders.remove(index);
    }
    if prefs.font_folders.is_empty() {
        // Two sentences, because "no folders" is only a problem when the
        // OS-fonts box below is unticked too.
        ui.small(if prefs.use_os_fonts {
            t::font_folders_none()
        } else {
            t::font_folders_none_at_all()
        });
    }
}

/// Add, greyed with the reason once the list is full (R9).
fn add_button(ui: &mut Ui, prefs: &mut Prefs) {
    let full = prefs.font_folders.len() >= fonts::MAX_FOLDERS;
    let add = ui.add_enabled(!full, egui::Button::new(t::font_folder_add()));
    pdfcer_gui_base::diag::ui_rect_visible(ADD_REGION, add.rect, ui.clip_rect());
    let add = if full {
        add.on_disabled_hover_text(t::font_folders_full(fonts::MAX_FOLDERS))
    } else {
        add.on_hover_text(t::font_folder_add_hover())
    };
    if (add.clicked() || pdfcer_gui_files::answered(pdfcer_gui_files::DIAG_FONT_FOLDER_PATH))
        && let pdfcer_gui_files::Picked::Path(path) = pdfcer_gui_files::pick_font_folder()
    {
        fonts::add(&mut prefs.font_folders, &path);
    }
}

/// The use-this-computer's-fonts tick (`OPERATOR_REQUESTS.md` O50), its
/// licensing hint, and the folders it resolves to.
fn os_fonts(ui: &mut Ui, prefs: &mut Prefs) {
    // Below the list: the curated folders come first in `fonts::search_path`
    // too, and this is the fallback.
    let os = ui.checkbox(&mut prefs.use_os_fonts, t::use_os_fonts_label());
    pdfcer_gui_base::diag::ui_rect_visible(OS_REGION, os.rect, ui.clip_rect());
    // Drawn, not on hover: it hands the operator a licensing decision.
    ui.small(t::use_os_fonts_hint());
    // Listed only when ticked, so the per-user font folder most operators do
    // not know exists is visible as what the tick reaches.
    if !prefs.use_os_fonts {
        return;
    }
    let found = fonts::os_font_dirs();
    if found.is_empty() {
        ui.small(t::use_os_fonts_none_found());
        return;
    }
    ui.small(t::use_os_fonts_folders());
    for dir in &found {
        // Weak: a consequence of the tick, not entries the operator manages.
        let text = dir.display().to_string();
        ui.add(egui::Label::new(egui::RichText::new(&text).weak().small()).truncate())
            .on_hover_text(&text);
    }
}

/// **May pdfcer fake a bold or an italic that the page has no real face for?**
pub fn style_policy(ui: &mut Ui, draft: &mut Draft) {
    widgets::header(
        ui,
        t::style_policy_title(),
        t::style_policy_silence(),
        t::style_policy_radius(),
    );
    widgets::option(
        ui,
        &mut draft.working.style_policy,
        StylePolicy::Auto,
        t::style_policy_auto_label(),
        Some(t::style_policy_auto_note()),
    );
    widgets::option(
        ui,
        &mut draft.working.style_policy,
        StylePolicy::Warn,
        t::style_policy_warn_label(),
        Some(t::style_policy_warn_note()),
    );
    widgets::option(
        ui,
        &mut draft.working.style_policy,
        StylePolicy::Refuse,
        t::style_policy_refuse_label(),
        Some(t::style_policy_refuse_note()),
    );
    widgets::disclosure(ui, t::style_policy_bound());
    pdfcer_gui_base::diag::ui_rect(STYLE_POLICY_REGION, ui.min_rect());
}
