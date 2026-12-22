//! The engine's drawing choices beyond the lighting scheme and the shadow
//! switch: the render mode (the view's own, or one picked), which lights
//! cast, how see-through parts cast, whether the model's lamps cast and how
//! far they reach, whether the graphics card skips lighting hidden
//! surfaces, a camera light beside the model's own lights, and how stored shininess is
//! read. Each sits in the options menu; the model's own lights, the lights
//! and casters past the engine's limits, and why the picture is drawn
//! without the graphics card are said under the picture.

use egui::Ui;
use pdfcer_3d::RenderOptions as ModelRenderOptions;
use pdfcer_3d::{
    AssembledModel, DEFAULT_SHADOW_CUTOFF, FrameExtraShadows, FrameLights, LampCost, LampCut,
    LampStats, LightingScheme, MAX_LAMP_SHADOWS, MAX_LIGHTS, MAX_SHADOW_CASTERS, ModelLightKind,
    RenderMode, RenderModeKind, ShadowAlpha, ShadowCasters, ShininessScale,
};

use super::ModelView;
use crate::text::model3dlight as k_light;
use crate::text::model3dlook as k;
use k::{Highlights, SeeThrough};

/// The render mode drop-down; each item adds `.<subtype>`, or `.view`.
pub const REGION_MODE: &str = "model3d.render_mode"; // ui-text-exempt: trace region name, never displayed
/// The drop-down for which lights cast; items add `.every` or `.key`.
pub const REGION_CASTERS: &str = "model3d.casters"; // ui-text-exempt: trace region name, never displayed
/// The drop-down for how see-through parts cast; items add `.tinted`,
/// `.cutout` or `.none`.
pub const REGION_SEE_THROUGH: &str = "model3d.see_through"; // ui-text-exempt: trace region name, never displayed
/// The lamp shadow switch.
pub const REGION_LAMP_SHADOWS: &str = "model3d.lamp_shadows"; // ui-text-exempt: trace region name, never displayed
/// The lamp reach drop-down; items add `.auto`, `.off` or `.<hundredths>`.
pub const REGION_LAMP_CUT: &str = "model3d.lamp_cut"; // ui-text-exempt: trace region name, never displayed
/// The lamp reach drop-down's shorter choices, in hundredths of an 8-bit level.
pub(super) const LAMP_CUT_STEPS: [u16; 3] = [100, 400, 1600];
/// The lamps drawn drop-down; items add `.all` or `.<count>`.
pub const REGION_LAMPS_DRAWN: &str = "model3d.lamps_drawn"; // ui-text-exempt: trace region name, never displayed
/// The lamps drawn choices: all in view, else the brightest so many. The
/// preferences file keeps an index into this list.
pub(super) const LAMP_NEAREST: [Option<u16>; 4] = [None, Some(4), Some(8), Some(16)];
/// The depth prepass switch.
pub const REGION_SKIP_HIDDEN: &str = "model3d.skip_hidden"; // ui-text-exempt: trace region name, never displayed
/// The camera light switch.
pub const REGION_HEADLIGHT: &str = "model3d.headlight"; // ui-text-exempt: trace region name, never displayed
/// The highlight reading drop-down.
pub const REGION_SHININESS: &str = "model3d.shininess"; // ui-text-exempt: trace region name, never displayed

/// The choices, each defaulting to the engine's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Extras {
    /// The mode picked; `None` draws the view's.
    pub(super) mode: Option<RenderModeKind>,
    pub(super) every_light: bool,
    pub(super) see_through: SeeThrough,
    pub(super) lamp_shadows: bool,
    pub(super) lamp_cut: LampCut,
    /// Only this many lamps are drawn, the brightest at the view's centre;
    /// `None` draws every lamp in view.
    pub(super) nearest: Option<u16>,
    /// The graphics card draws a depth prepass; the processor ignores it.
    pub(super) skip_hidden: bool,
    pub(super) headlight: bool,
    pub(super) highlights: Highlights,
}

impl Default for Extras {
    fn default() -> Self {
        let d = ModelRenderOptions::default();
        Self {
            mode: None,
            every_light: d.shadow_casters == ShadowCasters::EveryLight,
            see_through: SeeThrough::Tinted,
            lamp_shadows: d.lamp_shadows,
            lamp_cut: d.lamp_cut,
            nearest: None,
            skip_hidden: true,
            headlight: d.artwork_headlight,
            highlights: Highlights::Auto,
        }
    }
}

impl Extras {
    /// Write these choices into `options`, drawing `view_mode` unless a
    /// mode is picked.
    pub(super) fn apply(self, view_mode: Option<RenderMode>, options: &mut ModelRenderOptions) {
        options.render_mode = self
            .mode
            .map(RenderMode::new)
            .or(view_mode)
            .unwrap_or_default();
        options.shadow_casters = if self.every_light {
            ShadowCasters::EveryLight
        } else {
            ShadowCasters::KeyLight
        };
        options.shadow_alpha = match self.see_through {
            SeeThrough::Tinted => ShadowAlpha::Transmit,
            SeeThrough::Cutout => ShadowAlpha::Cutout {
                cutoff: DEFAULT_SHADOW_CUTOFF,
            },
            SeeThrough::None => ShadowAlpha::OpaqueOnly,
        };
        options.lamp_shadows = self.lamp_shadows;
        options.lamp_cut = self.lamp_cut;
        options.lamp_cost = self
            .nearest
            .map_or(LampCost::Full, LampCost::NearestPerFrame);
        options.artwork_headlight = self.headlight;
        options.shininess = match self.highlights {
            Highlights::Auto => ShininessScale::Auto,
            Highlights::Exponent => ShininessScale::Exponent,
            Highlights::Fraction => ShininessScale::Fraction,
        };
    }
}

/// The render trace's fields for these options.
pub(super) fn trace(options: &ModelRenderOptions) -> String {
    let casters = match options.shadow_casters {
        ShadowCasters::KeyLight => "key", // ui-text-exempt: trace value, never displayed
        _ => "every",                     // ui-text-exempt: trace value, never displayed
    };
    let see_through = match options.shadow_alpha {
        ShadowAlpha::OpaqueOnly => "none", // ui-text-exempt: trace value, never displayed
        ShadowAlpha::Cutout { .. } => "cutout", // ui-text-exempt: trace value, never displayed
        _ => "tinted",                     // ui-text-exempt: trace value, never displayed
    };
    format!(
        // ui-text-exempt: diagnostic trace, never displayed
        " render-mode={} casters={casters} see-through={see_through} lamp-shadows={} lamp-cut={} lamp-cost={} headlight={}",
        options.render_mode.kind.as_name(),
        u8::from(options.lamp_shadows),
        lamp_cut_word(options.lamp_cut),
        lamp_cost_word(options.lamp_cost),
        u8::from(options.artwork_headlight)
    )
}

/// A lamp cost's trace and region word: `all` or the count drawn.
fn lamp_cost_word(cost: LampCost) -> String {
    match cost {
        LampCost::NearestPerFrame(n) => n.to_string(),
        _ => "all".to_owned(), // ui-text-exempt: trace value, never displayed
    }
}

/// A lamps drawn choice's drop-down wording.
pub(super) fn nearest_text(nearest: Option<u16>) -> String {
    nearest.map_or_else(
        || k_light::lamps_drawn_all().to_owned(),
        k_light::lamps_drawn_nearest,
    )
}

/// A lamp cut's trace and region word: `auto`, `off` or the hundredths.
fn lamp_cut_word(cut: LampCut) -> String {
    match cut {
        LampCut::Auto => "auto".to_owned(), // ui-text-exempt: trace value, never displayed
        LampCut::Off => "off".to_owned(),   // ui-text-exempt: trace value, never displayed
        LampCut::Threshold(h) => h.to_string(),
    }
}

/// A lamp cut's drop-down wording.
pub(super) fn lamp_cut_text(cut: LampCut) -> String {
    match cut {
        LampCut::Auto => k::lamp_cut_auto().to_owned(),
        LampCut::Off => k::lamp_cut_off().to_owned(),
        LampCut::Threshold(h) => k::lamp_cut_steps(steps(h)),
    }
}

/// Hundredths of an 8-bit level as whole steps, rounded up so a nonzero cut
/// never reads as none.
fn steps(hundredths: u16) -> u16 {
    hundredths.div_ceil(100)
}

/// How many of `model`'s lights are lamps (point or spot), directional and
/// ambient.
pub(super) fn light_kinds(model: &AssembledModel) -> [usize; 3] {
    let mut n = [0; 3];
    for light in &model.lights {
        let slot = match light.kind {
            ModelLightKind::Point { .. } | ModelLightKind::Spot { .. } => 0,
            ModelLightKind::Directional { .. } => 1,
            _ => 2,
        };
        if let Some(c) = n.get_mut(slot) {
            *c += 1;
        }
    }
    n
}

impl ModelView {
    /// The render mode the view on screen asks for.
    pub(super) fn view_mode(&self) -> Option<RenderMode> {
        self.aimed
            .as_ref()
            .and_then(|v| v.render_mode)
            .map(Into::into)
    }

    /// *Draw as*: the render mode drop-down.
    pub(super) fn draw_as_control(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| self.mode_combo(ui));
    }

    /// The shadow, lamp, camera light and highlight choices that apply to
    /// this model.
    pub(super) fn looks_control(&mut self, ui: &mut Ui) {
        let [lamps, _, _] = light_kinds(&self.model.drawn);
        if self.shadows {
            if !self.sun {
                ui.horizontal_wrapped(|ui| self.casters_combo(ui));
            }
            ui.horizontal_wrapped(|ui| self.see_through_combo(ui));
            if lamps > 0 {
                let r = ui
                    .checkbox(&mut self.extras.lamp_shadows, k::lamp_shadows())
                    .on_hover_text(k::lamp_shadows_tooltip());
                pdfcer_gui_base::diag::ui_rect_visible(REGION_LAMP_SHADOWS, r.rect, ui.clip_rect());
            }
        }
        if lamps > 0 {
            ui.horizontal_wrapped(|ui| self.lamp_cut_combo(ui));
            ui.horizontal_wrapped(|ui| self.lamps_drawn_combo(ui));
        }
        if self.gpu.drawing() {
            let r = ui
                .checkbox(&mut self.extras.skip_hidden, k::skip_hidden())
                .on_hover_text(k::skip_hidden_tooltip());
            pdfcer_gui_base::diag::ui_rect_visible(REGION_SKIP_HIDDEN, r.rect, ui.clip_rect());
        }
        if self.lights.has_lamps() {
            let r = ui
                .checkbox(&mut self.extras.headlight, k::headlight())
                .on_hover_text(k::headlight_tooltip());
            pdfcer_gui_base::diag::ui_rect_visible(REGION_HEADLIGHT, r.rect, ui.clip_rect());
        }
        if self.model.drawn.finishes.iter().any(Option::is_some) {
            ui.horizontal_wrapped(|ui| self.highlights_combo(ui));
        }
    }

    fn mode_combo(&mut self, ui: &mut Ui) {
        ui.label(k::mode_label());
        let from_view = k::mode_from_view(self.view_mode().unwrap_or_default().kind.as_name());
        let shown = self
            .extras
            .mode
            .map_or_else(|| from_view.clone(), |m| k::mode(m.as_name()).to_owned());
        let combo = egui::ComboBox::from_id_salt(REGION_MODE)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                let item = ui.selectable_value(&mut self.extras.mode, None, from_view);
                // ui-text-exempt: trace region name, never displayed
                let region = format!("{REGION_MODE}.view");
                pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                for kind in RenderModeKind::ALL {
                    let word = k::mode(kind.as_name());
                    let item = ui.selectable_value(&mut self.extras.mode, Some(kind), word);
                    // ui-text-exempt: trace region name, never displayed
                    let region = format!("{REGION_MODE}.{}", kind.as_name());
                    pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(REGION_MODE, combo.response.rect, ui.clip_rect());
        combo.response.on_hover_text(k::mode_tooltip());
    }

    fn casters_combo(&mut self, ui: &mut Ui) {
        ui.label(k::casters_label());
        let combo = egui::ComboBox::from_id_salt(REGION_CASTERS)
            .selected_text(k::casters(self.extras.every_light))
            .show_ui(ui, |ui| {
                for (every, word) in [(true, "every"), (false, "key")] {
                    let item =
                        ui.selectable_value(&mut self.extras.every_light, every, k::casters(every));
                    // ui-text-exempt: trace region name, never displayed
                    let region = format!("{REGION_CASTERS}.{word}");
                    pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(REGION_CASTERS, combo.response.rect, ui.clip_rect());
        combo.response.on_hover_text(k::casters_tooltip());
    }

    fn see_through_combo(&mut self, ui: &mut Ui) {
        ui.label(k::alpha_label());
        let combo = egui::ComboBox::from_id_salt(REGION_SEE_THROUGH)
            .selected_text(k::alpha(self.extras.see_through))
            .show_ui(ui, |ui| {
                for (way, word) in [
                    (SeeThrough::Tinted, "tinted"),
                    (SeeThrough::Cutout, "cutout"),
                    (SeeThrough::None, "none"),
                ] {
                    let item =
                        ui.selectable_value(&mut self.extras.see_through, way, k::alpha(way));
                    // ui-text-exempt: trace region name, never displayed
                    let region = format!("{REGION_SEE_THROUGH}.{word}");
                    pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(
            REGION_SEE_THROUGH,
            combo.response.rect,
            ui.clip_rect(),
        );
        combo.response.on_hover_text(k::alpha_tooltip());
    }

    fn lamp_cut_combo(&mut self, ui: &mut Ui) {
        ui.label(k::lamp_cut_label());
        let choices = std::iter::once(LampCut::Auto)
            .chain(LAMP_CUT_STEPS.map(LampCut::Threshold))
            .chain(std::iter::once(LampCut::Off));
        let combo = egui::ComboBox::from_id_salt(REGION_LAMP_CUT)
            .selected_text(lamp_cut_text(self.extras.lamp_cut))
            .show_ui(ui, |ui| {
                for cut in choices {
                    let item =
                        ui.selectable_value(&mut self.extras.lamp_cut, cut, lamp_cut_text(cut));
                    // ui-text-exempt: trace region name, never displayed
                    let region = format!("{REGION_LAMP_CUT}.{}", lamp_cut_word(cut));
                    pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(
            REGION_LAMP_CUT,
            combo.response.rect,
            ui.clip_rect(),
        );
        combo.response.on_hover_text(k::lamp_cut_tooltip());
    }

    fn lamps_drawn_combo(&mut self, ui: &mut Ui) {
        ui.label(k_light::lamps_drawn_label())
            .on_hover_text(k_light::lamps_drawn_tooltip());
        let combo = egui::ComboBox::from_id_salt(REGION_LAMPS_DRAWN)
            .selected_text(nearest_text(self.extras.nearest))
            .show_ui(ui, |ui| {
                for nearest in LAMP_NEAREST {
                    let text = nearest_text(nearest);
                    let item = ui.selectable_value(&mut self.extras.nearest, nearest, text);
                    let cost = nearest.map_or(LampCost::Full, LampCost::NearestPerFrame);
                    // ui-text-exempt: trace region name, never displayed
                    let region = format!("{REGION_LAMPS_DRAWN}.{}", lamp_cost_word(cost));
                    pdfcer_gui_base::diag::ui_rect_visible(&region, item.rect, ui.clip_rect());
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(
            REGION_LAMPS_DRAWN,
            combo.response.rect,
            ui.clip_rect(),
        );
        combo.response.on_hover_text(k_light::lamps_drawn_tooltip());
    }

    fn highlights_combo(&mut self, ui: &mut Ui) {
        ui.label(k::shininess_label());
        let combo = egui::ComboBox::from_id_salt(REGION_SHININESS)
            .selected_text(k::shininess(self.extras.highlights))
            .show_ui(ui, |ui| {
                for way in [Highlights::Auto, Highlights::Exponent, Highlights::Fraction] {
                    ui.selectable_value(&mut self.extras.highlights, way, k::shininess(way));
                }
            });
        pdfcer_gui_base::diag::ui_rect_visible(
            REGION_SHININESS,
            combo.response.rect,
            ui.clip_rect(),
        );
        combo.response.on_hover_text(k::shininess_tooltip());
    }

    /// Under the picture: the model's own lights, the lights and casters
    /// past the engine's limits, the lens, and why the graphics card is not
    /// drawing.
    pub(super) fn looks_notes(&self, ui: &mut Ui) {
        let d = &self.model.drawn;
        let mut options = self.look().options();
        // The engine culls lamps out of view at the picture's own size.
        if let Some(r) = self.rendered {
            [options.width, options.height] = r.size.map(|n| n.max(1));
        }
        if !d.lights.is_empty() {
            let [lamps, directional, ambient] = light_kinds(d);
            let drawn = options.lighting == LightingScheme::Artwork;
            ui.small(k::model_lights(lamps, directional, ambient, drawn));
            if let (true, LampCut::Threshold(h @ 1..)) = (drawn && lamps > 0, options.lamp_cut) {
                ui.small(k::lamp_cut_note(steps(h)));
            }
        }
        self.true_light_notes(ui, &options);
        if let Some(camera) = self.notes_camera() {
            let lights = FrameLights::for_model(&camera, &options, &d.lights);
            if let Some(n) = lights.ok().map(|l| l.dropped).filter(|&n| n > 0) {
                ui.small(k::lights_dropped(n, MAX_LIGHTS));
            }
            let extras = FrameExtraShadows::for_model(&camera, &options, &self.bounds, &d.lights);
            if let Some(n) = extras.ok().flatten().map(|e| e.dropped).filter(|&n| n > 0) {
                ui.small(k::casters_dropped(n, MAX_SHADOW_CASTERS));
            }
            if let Ok(s) = LampStats::for_model(&camera, &options, &d.lights) {
                lamp_notes(ui, s);
            }
        }
        if let Some(line) = self.lens_said() {
            ui.small(line);
        }
        let mut said = false;
        if self.gpu.failed() {
            ui.small(k::CARD_FAILED);
        } else if self.gpu.turned_off() {
            ui.small(k::CARD_TURNED_OFF);
        } else if let Some(reason) = self.gpu.declined() {
            ui.small(match reason {
                k::ProcessorReason::TurnedOff(part) => k::drawn_on_processor_by_choice(part),
                k::ProcessorReason::WidePoints => {
                    k::drawn_on_processor(k::processor_reason(reason))
                }
            });
        } else if self.gpu.bounce_waiting() {
            ui.small(k::BOUNCE_WAITING);
            said = true;
        } else if self.gpu.bounce_failed() {
            ui.small(k::BOUNCE_FAILED);
        }
        pdfcer_gui_base::diag::trace_changed("model-view-bounce-note", || {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("model-view-bounce-note waiting={}", u8::from(said))
        });
    }

    /// The camera of the picture last drawn.
    fn notes_camera(&self) -> Option<pdfcer_3d::Camera> {
        let [w, h] = self.rendered.map_or([4, 3], |r| r.size);
        self.view_camera(f64::from(w.max(1)) / f64::from(h.max(1)))
            .ok()
    }
}

/// The model's lamps: how many reach the view and are lit, those the lamps
/// drawn choice leaves out, and those lit without a shadow.
fn lamp_notes(ui: &mut Ui, s: LampStats) {
    if s.in_model == 0 {
        return;
    }
    ui.small(k_light::lamp_counts(
        s.in_model,
        s.in_view,
        s.lit_this_frame,
    ));
    if s.lit_this_frame < s.in_view {
        ui.small(k_light::lamps_left_out(s.in_view - s.lit_this_frame));
    }
    if s.would_cast > s.casting {
        let dropped = s.would_cast - s.casting;
        ui.small(k_light::lamp_shadows_capped(
            s.casting,
            dropped,
            MAX_LAMP_SHADOWS,
        ));
    }
}

/// The render trace's field for a frame the card declined.
pub(super) fn declined_word(reason: k::ProcessorReason) -> &'static str {
    match reason {
        k::ProcessorReason::WidePoints => " gpu-declined=wide-points", // ui-text-exempt: trace value, never displayed
        k::ProcessorReason::TurnedOff(_) => " gpu-declined=turned-off", // ui-text-exempt: trace value, never displayed
    }
}
