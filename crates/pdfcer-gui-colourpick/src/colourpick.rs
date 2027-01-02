//! # `colourpick` — a document colour in Grey, RGB or CMYK, with its opacity
//!
//! Contract: [`Pick`] is a colour in the device space the document stores it
//! in, plus an opacity where the target can carry one. [`body`] draws the
//! inside of a colour popup: one tab per space the target accepts
//! ([`Spaces`]), a number for every component, and an opacity slider when
//! [`Pick::opacity`] is `Some`. A value is shown in its own space and is never
//! converted unless the operator switches tab. A switch seeds the new space
//! with the colour pdfcer draws the old one as: into CMYK by
//! `pdfcer_color::color::srgb_to_cmyk`, out of it by `cmyk_to_srgb`. A colour
//! CMYK cannot draw is seeded with the nearest it can, and the picker says so
//! beneath the CMYK numbers (`{region}.outside-cmyk`).
//!
//! Design and rationale: `docs/modules/pdfcer-gui-colourpick/colourpick.md`.

use egui::Ui;
use pdfcer_gui_base::ink::{Ink, Space, byte, key};

use crate::text::colourpick as t;

/// The spaces a target accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spaces {
    /// `DeviceGray`.
    pub gray: bool,
    /// `DeviceRGB`.
    pub rgb: bool,
    /// `DeviceCMYK`.
    pub cmyk: bool,
}

impl Spaces {
    /// RGB only, for a verb that takes nothing else.
    pub const RGB: Self = Self {
        gray: false,
        rgb: true,
        cmyk: false,
    };
    /// All three device spaces.
    pub const ALL: Self = Self {
        gray: true,
        rgb: true,
        cmyk: true,
    };

    /// Whether `space` is accepted.
    #[must_use]
    pub const fn accepts(self, space: Space) -> bool {
        match space {
            Space::Gray => self.gray,
            Space::Rgb => self.rgb,
            Space::Cmyk => self.cmyk,
        }
    }
}

/// A colour and, where the target can carry one, its opacity in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pick {
    /// The colour.
    pub ink: Ink,
    /// The opacity; `None` where the target has none, and no slider is drawn.
    pub opacity: Option<f32>,
}

/// The tabs in the order drawn.
const TABS: [Space; 3] = [Space::Rgb, Space::Cmyk, Space::Gray];

/// Draw the picker's inside. `true` when the operator changed `pick`.
/// Publishes `{region}.space.<rgb|cmyk|gray>` per tab and
/// `{region}.opacity` for a driven check.
pub fn body(ui: &mut Ui, pick: &mut Pick, spaces: Spaces, region: &str) -> bool {
    let mut changed = false;
    if !spaces.accepts(pick.ink.space()) {
        // A value in a space the target cannot take is shown in one it can.
        let first = TABS.into_iter().find(|s| spaces.accepts(*s));
        switch(ui, pick, first.unwrap_or(Space::Rgb), region);
    }
    if TABS.iter().filter(|s| spaces.accepts(**s)).count() > 1 {
        ui.horizontal(|ui| {
            for space in TABS.into_iter().filter(|s| spaces.accepts(*s)) {
                let tab = ui
                    .selectable_label(pick.ink.space() == space, t::space(space))
                    .on_hover_text(t::space_tooltip(space));
                pdfcer_gui_foundation::diag::ui_rect(
                    &format!("{region}.space.{}", key(space)),
                    tab.rect,
                );
                if tab.clicked() && pick.ink.space() != space {
                    switch(ui, pick, space, region);
                    changed = true;
                }
            }
        });
    }
    let edited = match &mut pick.ink {
        Ink::Rgb(c) => rgb_rows(ui, c),
        Ink::Cmyk(c) => cmyk_rows(ui, c),
        Ink::Gray(v) => gray_rows(ui, v),
    };
    if edited || pick.ink.space() != Space::Cmyk {
        // Numbers typed are the operator's own; nothing was approximated.
        ui.data_mut(|d| d.insert_temp(outside_id(region), false));
    }
    changed |= edited;
    if ui.data(|d| d.get_temp(outside_id(region))).unwrap_or(false) {
        let line = ui.label(egui::RichText::new(t::outside_cmyk()).small());
        pdfcer_gui_foundation::diag::ui_rect(&format!("{region}.outside-cmyk"), line.rect);
    }
    if let Some(alpha) = &mut pick.opacity {
        let row = ui.horizontal(|ui| {
            ui.label(t::opacity());
            percent_slider(ui, alpha)
        });
        pdfcer_gui_foundation::diag::ui_rect(&format!("{region}.opacity"), row.response.rect);
        changed |= row.inner;
    }
    changed
}

/// The memory slot holding whether the CMYK shown in `region`'s picker was
/// seeded from a colour CMYK cannot draw.
fn outside_id(region: &str) -> egui::Id {
    egui::Id::new(("colourpick-outside-cmyk", region)) // ui-text-exempt: an egui id salt, never displayed
}

/// Convert `pick` to `space`, remembering whether the result is the nearest
/// colour rather than the same one.
fn switch(ui: &Ui, pick: &mut Pick, space: Space, region: &str) {
    let converted = pick.ink.convert(space);
    pick.ink = converted.ink;
    let outside = !converted.in_gamut;
    ui.data_mut(|d| d.insert_temp(outside_id(region), outside));
    pdfcer_gui_foundation::diag::trace(|| {
        format!(
            "colour-switched region={region} to={} in_gamut={}",
            key(space),
            converted.in_gamut
        )
    });
}

/// What a selection says its colour is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shown {
    /// Every member is this colour.
    Agreed(Pick),
    /// The members disagree; the control still applies to all of them.
    Mixed {
        /// Whether the target carries an opacity, so the picker offers one.
        with_opacity: bool,
    },
}

/// The picker's in-progress value across the frames it is open for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Editing {
    working: Pick,
    /// Moved since this open; a look-and-close authors nothing.
    dirty: bool,
    /// Open on the previous frame; the close edge is the commit trigger.
    was_open: bool,
}

/// One frame of the swatch and its popup. `Some(pick)` only on the frame the
/// popup closed after the operator changed it, so a whole gesture is one edit.
/// Publishes `{region}` (the swatch), `{region}.picker` (the popup) and the
/// regions [`body`] names.
pub fn show(
    ui: &mut Ui,
    id_salt: &str,
    shown: Shown,
    spaces: Spaces,
    region: &str,
    mixed_hint: &str,
) -> Option<Pick> {
    let id = ui.make_persistent_id(id_salt);
    let popup_id = id.with("popup"); // ui-text-exempt: an egui id salt, never displayed
    let seed = match shown {
        Shown::Agreed(pick) => pick,
        Shown::Mixed { with_opacity } => Pick {
            ink: Ink::black(
                TABS.into_iter()
                    .find(|s| spaces.accepts(*s))
                    .unwrap_or(Space::Rgb),
            ),
            opacity: with_opacity.then_some(1.0),
        },
    };
    let mut state: Editing = ui.data(|d| d.get_temp(id)).unwrap_or(Editing {
        working: seed,
        dirty: false,
        was_open: false,
    });
    let response = swatch_button(ui, shown);
    pdfcer_gui_foundation::diag::ui_rect_visible(region, response.rect, ui.clip_rect());
    // A fresh open re-seeds, so a picker opened over B never shows A's colour.
    if egui::Popup::is_id_open(ui.ctx(), popup_id) && !state.was_open {
        state.working = seed;
        state.dirty = false;
        ui.data_mut(|d| d.insert_temp(outside_id(region), false));
    }
    egui::Popup::menu(&response)
        .id(popup_id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            if let Shown::Mixed { .. } = shown {
                ui.label(egui::RichText::new(mixed_hint).small().weak());
            }
            state.dirty |= body(ui, &mut state.working, spaces, region);
            // Its own name: the swatch and the popup are two rectangles in one
            // frame. `ui_rect`, because a popup's clip rect is the whole screen.
            pdfcer_gui_foundation::diag::ui_rect(&format!("{region}.picker"), ui.min_rect());
        });
    let open_after = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let committed = (state.was_open && !open_after && state.dirty).then_some(state.working);
    if committed.is_some() {
        state.dirty = false;
    }
    state.was_open = open_after;
    ui.data_mut(|d| d.insert_temp(id, state));
    committed
}

/// A swatch editing one stored colour with no opacity, in place, in any
/// device space. `true` on the frame the edit commits.
pub fn edit_color(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut pdfcer_forms::annot_author::Color,
    region: &str,
) -> bool {
    let shown = Shown::Agreed(Pick {
        ink: Ink::from(*value),
        opacity: None,
    });
    let Some(pick) = show(ui, id_salt, shown, Spaces::ALL, region, "") else {
        return false;
    };
    *value = pick.ink.into();
    true
}

/// A swatch over one text fill with no opacity, in any device space: the
/// fill to write, in the space picked, on the frame the edit commits.
pub fn edit_text_fill(
    ui: &mut Ui,
    id_salt: &str,
    current: Ink,
    region: &str,
) -> Option<pdfcer_core::text_edit::NewFill> {
    let shown = Shown::Agreed(Pick {
        ink: current,
        opacity: None,
    });
    show(ui, id_salt, shown, Spaces::ALL, region, "").and_then(|pick| pick.ink.fill())
}

/// The swatch: the agreed colour, or the indeterminate marker over a mix.
fn swatch_button(ui: &mut Ui, shown: Shown) -> egui::Response {
    let height = ui.spacing().interact_size.y;
    let size = egui::vec2(height * 1.7, height);
    match shown {
        Shown::Agreed(pick) => ui.add(egui::Button::new("").fill(pick.ink.screen()).min_size(size)),
        Shown::Mixed { .. } => {
            let (plate, ink) = egui_shell::Theme::indeterminate_pair(ui.ctx());
            let marker = pdfcer_gui_base::text::panels::properties::text_value_absent();
            ui.add(
                egui::Button::new(egui::RichText::new(marker).color(ink))
                    .fill(plate)
                    .min_size(size),
            )
        }
    }
}

/// The colour square, then red, green and blue as 0–255.
fn rgb_rows(ui: &mut Ui, c: &mut [f32; 3]) -> bool {
    let mut colour = Ink::Rgb(*c).screen();
    let mut changed = false;
    if egui::color_picker::color_picker_color32(ui, &mut colour, egui::color_picker::Alpha::Opaque)
    {
        *c = Ink::from_srgb([colour.r(), colour.g(), colour.b()]).rgb();
        changed = true;
    }
    ui.horizontal(|ui| {
        for (value, label) in c.iter_mut().zip(t::rgb_labels()) {
            let mut b = byte(*value);
            ui.label(label);
            if ui
                .add(egui::DragValue::new(&mut b).range(0..=255))
                .changed()
            {
                *value = f32::from(b) / 255.0;
                changed = true;
            }
        }
    });
    changed
}

/// Cyan, magenta, yellow and black as percentages, above a swatch.
fn cmyk_rows(ui: &mut Ui, c: &mut [f32; 4]) -> bool {
    let mut changed = false;
    egui::Grid::new("ink-cmyk").num_columns(2).show(ui, |ui| {
        for (value, label) in c.iter_mut().zip(t::cmyk_labels()) {
            ui.label(label);
            changed |= percent_slider(ui, value);
            ui.end_row();
        }
    });
    chip(ui, Ink::Cmyk(*c));
    ui.label(egui::RichText::new(t::cmyk_on_screen()).small().weak());
    changed
}

/// Black as a percentage, so 100 % is solid black as in every editor.
fn gray_rows(ui: &mut Ui, v: &mut f32) -> bool {
    let mut black = 1.0 - *v;
    let changed = ui
        .horizontal(|ui| {
            ui.label(t::gray_label());
            percent_slider(ui, &mut black)
        })
        .inner;
    if changed {
        *v = 1.0 - black;
    }
    chip(ui, Ink::Gray(*v));
    changed
}

fn percent_slider(ui: &mut Ui, value: &mut f32) -> bool {
    let mut percent = *value * 100.0;
    let moved = ui
        .add(egui::Slider::new(&mut percent, 0.0..=100.0).suffix(t::percent()))
        .changed();
    if moved {
        *value = (percent / 100.0).clamp(0.0, 1.0);
    }
    moved
}

fn chip(ui: &mut Ui, ink: Ink) {
    let size = egui::vec2(160.0, ui.spacing().interact_size.y);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(rect, 2.0, ink.screen());
}
