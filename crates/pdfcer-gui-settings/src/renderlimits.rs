//! # `renderlimits` — how much work one page may take before pdfcer stops drawing it
//!
//! The *Slow or incomplete pages* page: the master choice, then one row per
//! render limit with pdfcer's own value, the operator's, or none. Every edit
//! goes to `draft.working.render_limits`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/renderlimits.md`.

use egui::{RichText, Ui};
use pdfcer_gui_foundation::renderlimits::built_in;
use pdfcer_settings::{LimitSetting, RenderLimitSettings, parse_limit_setting};

use super::{Draft, widgets};
use crate::text::settings as t;

/// Every control's region, `<this>.<store key>.<default|own|field|none>`,
/// plus `<this>.reset` and the master choice's `<this>.keep` and `<this>.lift`.
pub const REGION_PREFIX: &str = "settings.limits"; // ui-text-exempt: trace region name, never displayed

/// The rows, by store key, in the order the page shows them: what an ordinary
/// document can reach first, then the ones only a shading or mesh reaches.
const ROWS: [&str; 9] = [
    "max_page_content",
    "max_nested_paints",
    "max_coverage",
    "max_tile_copies",
    "max_tile_cell_bytes",
    "max_mesh_records",
    "max_mesh_triangles",
    "max_function_work",
    "max_ps_steps",
];

/// Draw the page.
pub fn group(ui: &mut Ui, draft: &mut Draft) {
    let limits = &mut draft.working.render_limits;
    widgets::header(
        ui,
        t::render_limits_title(),
        t::render_limits_silence(),
        t::render_limits_radius(),
    );
    master(ui, &mut limits.off);
    ui.add_space(6.0);
    reset(ui, limits);
    for key in ROWS {
        ui.add_space(10.0);
        ui.push_id(key, |ui| row(ui, key, limits));
    }
}

/// Keep the limits, or lift them all.
fn master(ui: &mut Ui, off: &mut bool) {
    let keep = widgets::option(
        ui,
        off,
        false,
        t::render_limits_keep_label(),
        Some(t::render_limits_keep_note()),
    );
    publish(ui, "keep", keep.rect); // ui-text-exempt: trace region name, never displayed
    let lift = widgets::option(
        ui,
        off,
        true,
        t::render_limits_lift_label(),
        Some(t::render_limits_lift_note()),
    );
    publish(ui, "lift", lift.rect); // ui-text-exempt: trace region name, never displayed
}

/// Every limit back to pdfcer's own, as an edit Save still has to confirm.
fn reset(ui: &mut Ui, limits: &mut RenderLimitSettings) {
    let changed = *limits != RenderLimitSettings::default();
    let button = ui.add_enabled(changed, egui::Button::new(t::render_limits_reset()));
    publish(ui, "reset", button.rect); // ui-text-exempt: trace region name, never displayed
    if button.clicked() {
        *limits = RenderLimitSettings::default();
    }
    button
        .on_hover_text(t::render_limits_reset_hover())
        .on_disabled_hover_text(t::render_limits_reset_disabled());
}

/// One limit: its name, what happens at it, and the three answers.
fn row(ui: &mut Ui, key: &str, limits: &mut RenderLimitSettings) {
    let Some(stored) = limits.get(key) else {
        return;
    };
    widgets::label(ui, t::render_limit_name(key));
    ui.label(RichText::new(t::render_limit_note(key)).small().weak());
    let lifted = limits.off;
    let normal = built_in(key).unwrap_or_default();
    let own = matches!(stored, LimitSetting::At(_));
    let mut next = stored;
    ui.horizontal_wrapped(|ui| {
        let label = if lifted {
            t::render_limit_lifted().to_owned()
        } else {
            t::render_limit_default(&t::render_limit_amount(key, normal))
        };
        let radio = ui.radio(stored == LimitSetting::Default, label);
        publish(ui, &format!("{key}.default"), radio.rect);
        if radio.clicked() {
            next = LimitSetting::Default;
        }

        let radio = ui.radio(own, t::render_limit_own());
        publish(ui, &format!("{key}.own"), radio.rect);
        if radio.clicked() && !own {
            next = LimitSetting::At(normal);
        }
        let shown = if let LimitSetting::At(n) = stored {
            n
        } else {
            normal
        };
        if let Some(typed) = field(ui, key, own, shown) {
            next = LimitSetting::At(typed);
        }

        let radio = ui
            .add_enabled(
                !lifted,
                egui::RadioButton::new(stored == LimitSetting::Unlimited, t::render_limit_none()),
            )
            .on_disabled_hover_text(t::render_limit_none_disabled());
        publish(ui, &format!("{key}.none"), radio.rect);
        if radio.clicked() {
            next = LimitSetting::Unlimited;
        }
    });
    if next != stored {
        limits.set(key, next);
    }
}

/// The box for the operator's own value; what was typed, when it is a value.
///
/// The keystrokes are kept only while the box has focus, so a Cancel, a reset
/// or a reopened window always shows the stored value.
fn field(ui: &mut Ui, key: &str, own: bool, shown: u64) -> Option<u64> {
    let id = ui.id().with("own-value"); // ui-text-exempt: a widget id, never displayed
    let mut buffer = ui
        .data(|d| d.get_temp::<String>(id))
        .unwrap_or_else(|| t::render_limit_amount(key, shown));
    // escape-disposition: dialog-cancels — `pdfcer_gui_dialoghost` owns the key for
    // every field in this window.
    let edit = egui::TextEdit::singleline(&mut buffer).desired_width(110.0);
    let response = ui
        .add_enabled(own, edit)
        .on_disabled_hover_text(t::render_limit_field_disabled());
    publish(ui, &format!("{key}.field"), response.rect);
    let typed = match parse_limit_setting(key, &buffer) {
        Ok(LimitSetting::At(n)) => Some(n),
        _ => None,
    };
    if response.has_focus() {
        if typed.is_none() {
            ui.label(RichText::new(t::render_limit_unparsed()).small());
        }
        ui.data_mut(|d| d.insert_temp(id, buffer));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    typed.filter(|_| response.changed())
}

/// Publish one control's rectangle for a driven check.
fn publish(ui: &Ui, name: &str, rect: egui::Rect) {
    let region = format!("{REGION_PREFIX}.{name}"); // ui-text-exempt: trace region name, never displayed
    pdfcer_gui_base::diag::ui_rect_visible(&region, rect, ui.clip_rect());
}

#[cfg(test)]
mod tests;
