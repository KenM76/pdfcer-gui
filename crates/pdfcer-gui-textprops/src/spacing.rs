//! # `pdfcer_gui_textprops::spacing` — the line-spacing chooser and the paragraph's width
//!
//! [`chooser`] is the one line-spacing control: the Format tab, the text
//! Properties and the text pen all draw it. [`rows`] are the two Properties
//! rows over the paragraphs a press acts on. A choice is parked and run as the
//! `format.line_spacing` command, so every place changes the same paragraphs
//! the same way; a width goes the way the width grip on the page sends it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textprops/spacing.md`.

use egui::Ui;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::entry;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::textverbs::TextAction;
use pdfcer_gui_foundation::diag;
use pdfcer_gui_foundation::linespacing::{LineSpacing, MAX_EXACT_PT, MIN_EXACT_PT, PRESETS};
use pdfcer_gui_textedit::fontlook::Shown;
use pdfcer_gui_textedit::paragraph::{self, Look, MIN_WIDTH_PT};

use crate::text::spacing as t;

/// The command both the ribbon and the panel run.
// ui-text-exempt: a registered command id, never displayed
pub const COMMAND: &str = "format.line_spacing";
/// The Properties chooser's region; its popup adds `.popup`, `.preset.<n>`
/// and `.exact`.
// ui-text-exempt: trace region name, never displayed
pub const REGION: &str = "properties.text.linespacing";
/// The paragraph-width field's region.
// ui-text-exempt: trace region name, never displayed
pub const WIDTH_REGION: &str = "properties.text.parawidth";

/// The widest paragraph that can be typed, in points: the largest page a PDF
/// viewer is required to accept.
const MAX_WIDTH_PT: f64 = 14_400.0;

/// What a chooser shows before it is opened.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Showing {
    /// This distance between baselines, in text of this size, both in points.
    Measured {
        /// The distance.
        leading: f64,
        /// The size a multiple is taken of.
        size: f64,
    },
    /// The paragraphs differ.
    Mixed,
    /// A choice for text not placed yet, at this size.
    Chosen(LineSpacing, f64),
}

impl Showing {
    /// What `look` shows, or the reason there is nothing to choose for.
    pub fn of(look: &Look) -> Result<Self, &'static str> {
        match look.spacing {
            Some(Shown::One((leading, size))) => Ok(Self::Measured { leading, size }),
            Some(Shown::Mixed) => Ok(Self::Mixed),
            None => Err(t::one_line_only()),
        }
    }

    /// The choice in force, with the size it is measured at; `None` when the
    /// paragraphs differ.
    fn choice(self) -> Option<(LineSpacing, f64)> {
        match self {
            Self::Measured { leading, size } => {
                Some((LineSpacing::describing(leading, size), size))
            }
            Self::Chosen(choice, size) => Some((choice, size)),
            Self::Mixed => None,
        }
    }

    /// The closed control's words: the preset and its distance, or the
    /// distance alone.
    fn words(self) -> String {
        match self.choice() {
            None => t::mixed().to_owned(),
            Some((LineSpacing::Exact(points), _)) => t::points(points),
            Some((choice @ LineSpacing::Multiple(times), size)) => {
                t::preset_at(times, choice.points(size))
            }
        }
    }
}

/// The exact-distance field while the popup is open.
#[derive(Clone, Copy)]
struct Typing {
    value: f64,
    /// The pass it was last drawn in; a gap means the popup was closed.
    pass: u64,
}

/// Draw the line-spacing chooser, `width` points wide, and return a choice on
/// the frame it is made.
pub fn chooser(
    ui: &mut Ui,
    salt: &str,
    showing: Showing,
    width: f32,
    region: &str,
) -> Option<LineSpacing> {
    let mut chosen = None;
    let current = showing.choice();
    let response = egui::ComboBox::from_id_salt(salt)
        .width(width)
        .selected_text(showing.words())
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            for times in PRESETS {
                let preset = LineSpacing::Multiple(times);
                let words = match current {
                    Some((_, size)) => t::preset_at(times, preset.points(size)),
                    None => t::preset(times),
                };
                let row = ui.selectable_label(current.is_some_and(|(c, _)| c == preset), words);
                diag::ui_rect(&format!("{region}.preset.{times}"), row.rect); // ui-text-exempt: trace region name, never displayed
                if row.clicked() {
                    chosen = Some(preset);
                }
            }
            ui.separator();
            if let Some(points) = exact_row(ui, salt, current, region) {
                chosen = Some(LineSpacing::Exact(points));
            }
            if chosen.is_some() {
                ui.close();
            }
            diag::ui_rect(&format!("{region}.popup"), ui.min_rect()); // ui-text-exempt: trace region name, never displayed
        })
        .response;
    diag::ui_rect_visible(region, response.rect, ui.clip_rect());
    chosen
}

/// The popup's exact distance in points, starting from the one in force.
fn exact_row(
    ui: &mut Ui,
    salt: &str,
    current: Option<(LineSpacing, f64)>,
    region: &str,
) -> Option<f64> {
    let id = egui::Id::new(salt).with("exact"); // ui-text-exempt: internal memory id, never displayed
    let pass = ui.ctx().cumulative_pass_nr();
    let was = current.map_or(MIN_EXACT_PT, |(choice, size)| choice.points(size));
    let mut typing = ui
        .data(|d| d.get_temp::<Typing>(id))
        .filter(|typing| pass <= typing.pass + 1)
        .unwrap_or(Typing { value: was, pass });
    typing.pass = pass;
    let committed = ui
        .horizontal(|ui| {
            ui.label(t::exact_label()).on_hover_text(t::exact_hint());
            let (widget, refusal) = entry::drag_value(
                ui,
                &mut typing.value,
                entry::Kind::Length(entry::LengthUnit::Point),
            );
            let field = widget
                .speed(0.1)
                .range(MIN_EXACT_PT..=MAX_EXACT_PT)
                .max_decimals(2);
            let response = refusal.show(ui.add(field));
            diag::ui_rect(&format!("{region}.exact"), response.rect); // ui-text-exempt: trace region name, never displayed
            (response.drag_stopped() || response.lost_focus())
                && (typing.value - was).abs() > f64::EPSILON
        })
        .inner;
    ui.data_mut(|d| d.insert_temp(id, typing));
    committed.then_some(typing.value)
}

/// The Properties rows: the spacing between the lines of the paragraphs
/// `runs` of `page` touch, and the width of the one there is.
pub fn rows(ui: &mut Ui, doc: &OpenDoc, page: usize, runs: &[usize], actions: &mut Vec<Action>) {
    let look = paragraph::current(ui.ctx(), doc, page, runs);
    spacing_row(ui, look.as_ref(), actions);
    width_row(ui, doc.edit_epoch, look.as_ref(), actions);
}

/// The line-spacing row.
fn spacing_row(ui: &mut Ui, look: Option<&Look>, actions: &mut Vec<Action>) {
    let showing = look.map_or(Err(t::no_paragraph()), Showing::of);
    ui.horizontal(|ui| {
        ui.label(t::label());
        match showing {
            Ok(showing) => {
                let chosen = chooser(ui, "properties-line-spacing", showing, 110.0, REGION); // ui-text-exempt: an egui id salt, never displayed
                if let Some(spacing) = chosen {
                    paragraph::park(ui.ctx(), spacing);
                    actions.push(Action::Command(COMMAND.to_owned()));
                }
            }
            Err(why) => greyed(ui, REGION, why),
        }
    });
}

/// The paragraph-width row, in points.
fn width_row(ui: &mut Ui, epoch: u64, look: Option<&Look>, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(t::width_label()).on_hover_text(t::width_hint());
        let one = look.and_then(|look| match look.blocks.as_slice() {
            &[block] => Some((look.page, block, look.width?)),
            _ => None,
        });
        let Some((page, block, width)) = one else {
            let why = if look.is_some() {
                t::width_one_at_a_time()
            } else {
                t::no_paragraph()
            };
            return greyed(ui, WIDTH_REGION, why);
        };
        // Keyed by the edit, so the field re-reads the page once a width has
        // been applied, and by the paragraph, so a half-typed number never
        // follows the selection to another one.
        let id = egui::Id::new((WIDTH_REGION, page, block, epoch));
        let mut typed = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or(width);
        let (widget, refusal) = entry::drag_value(
            ui,
            &mut typed,
            entry::Kind::Length(entry::LengthUnit::Point),
        );
        let field = widget
            .speed(1.0)
            .range(MIN_WIDTH_PT..=MAX_WIDTH_PT)
            .max_decimals(2);
        let response = refusal.show(ui.add(field)).on_hover_text(t::width_hint());
        diag::ui_rect_visible(WIDTH_REGION, response.rect, ui.clip_rect());
        if response.drag_stopped() || response.lost_focus() {
            ui.data_mut(|d| d.remove::<f64>(id));
            if (typed - width).abs() > f64::EPSILON {
                send_width(ui.ctx(), page, block, typed, actions);
            }
        } else {
            ui.data_mut(|d| d.insert_temp(id, typed));
        }
    });
}

/// Re-wrap `block` to `width`, closing an open draft first.
fn send_width(
    ctx: &egui::Context,
    page: usize,
    block: usize,
    width: f64,
    actions: &mut Vec<Action>,
) {
    diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!("text-width-typed page={page} block={block} width={width:.3}")
    });
    pdfcer_gui_textedit::settle(ctx, actions);
    actions.push(Action::Text(TextAction::Reflow {
        page,
        block,
        width: Some(width),
    }));
}

/// A control with nothing to act on, and why.
fn greyed(ui: &mut Ui, region: &str, why: &str) {
    let response = ui
        .add_enabled(false, egui::Button::new(t::absent()))
        .on_disabled_hover_text(why);
    diag::ui_rect_visible(region, response.rect, ui.clip_rect());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The closed control names a preset with its distance, a distance that is
    /// none of them on its own, and neither over paragraphs that differ.
    #[test]
    fn the_closed_control_says_what_was_measured() {
        let measured = |leading| Showing::Measured {
            leading,
            size: 12.0,
        };
        assert_eq!(measured(14.4).words(), "Single (14.4 pt)");
        assert_eq!(measured(21.6).words(), "1.5 (21.6 pt)");
        assert_eq!(measured(16.0).words(), "16 pt");
        assert_eq!(Showing::Mixed.words(), "Mixed");
        assert_eq!(
            Showing::Chosen(LineSpacing::Multiple(2.0), 10.0).words(),
            "Double (24 pt)"
        );
    }

    /// Paragraphs of one line each have no spacing, and the control says so.
    #[test]
    fn one_line_is_a_reason_not_a_number() {
        let look = Look {
            page: 0,
            blocks: vec![2],
            spacing: None,
            width: Some(80.0),
        };
        assert_eq!(Showing::of(&look), Err(t::one_line_only()));
    }
}
