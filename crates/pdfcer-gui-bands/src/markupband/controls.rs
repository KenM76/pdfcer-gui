//! # `markupband::controls` — the band's six controls
//!
//! Each parks one [`MarkupEdit`] and answers whether it did. A control whose
//! property the mark cannot take draws nothing.

use egui::Ui;
use pdfcer_forms::annot_author::Color;
use pdfcer_forms::annot_author::restyle::StyleEdit;
use pdfcer_gui_base::annotselection::AnnotTarget;
use pdfcer_gui_base::entry;
use pdfcer_gui_base::linestyle;
use pdfcer_gui_base::text::panels::properties as t;
use pdfcer_gui_base::text::ribbon as r;
use pdfcer_gui_chrome::ribbontabs;
use pdfcer_gui_pages::spinnerdraft::{drafted, keep_draft};

use super::current::{Current, Ends, arrow_shape};
use super::{MarkupEdit, Parked};

/// The narrowest border this band offers, in points.
pub(super) const MIN_WIDTH_PT: f64 = 0.25;

/// The widest, in points.
pub(super) const MAX_WIDTH_PT: f64 = 12.0;

/// The outline swatch; its picker adds `.picker` and its tabs.
// ui-text-exempt: trace region names, never displayed
const REGION_STROKE: &str = "markup_band.stroke";
/// The fill swatch, likewise.
// ui-text-exempt: trace region names, never displayed
const REGION_FILL: &str = "markup_band.fill";

/// The width of the two numeric fields, in points.
const FIELD_WIDTH: f32 = 46.0;

/// The width of the arrowhead chooser, in points.
const ENDINGS_WIDTH: f32 = 84.0;

/// The width of the line-style chooser, in points.
const DASH_WIDTH: f32 = 88.0;

/// The outline colour, `/C`.
pub(super) fn stroke(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    // Black when absent, the same default `panels::properties::markup` shows.
    let existing = current.stroke;
    let shown = existing.unwrap_or(Color::Gray(0.0));
    match swatch(ui, "markup-band-stroke", shown, REGION_STROKE) {
        // ui-text-exempt: an id salt
        Some(picked) if Some(picked) != existing => {
            *parked = Some((target.clone(), MarkupEdit::Stroke(StyleEdit::Set(picked))));
            true
        }
        _ => false,
    }
}

/// The interior colour, `/IC`, and its removal.
pub(super) fn fill(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    if !current.offers_fill() {
        return false;
    }
    let existing = current.interior;
    // White, where the outline starts from black: a black first guess is the
    // fill that hides most of the drawing underneath.
    let shown = existing.unwrap_or(Color::Rgb(1.0, 1.0, 1.0));
    let mut invoked = false;
    ui.horizontal(|ui| {
        if let Some(picked) = swatch(ui, "markup-band-fill", shown, REGION_FILL) // ui-text-exempt: an id salt
            && Some(picked) != existing
        {
            *parked = Some((target.clone(), MarkupEdit::Interior(StyleEdit::Set(picked))));
            invoked = true;
        }
        if existing.is_some() && ui.button(r::markup_no_fill()).clicked() {
            *parked = Some((target.clone(), MarkupEdit::Interior(StyleEdit::Clear)));
            invoked = true;
        }
    });
    invoked
}

/// The border width, `/BS` `/W`.
pub(super) fn width(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    if !current.offers_width() {
        return false;
    }
    let Some(was) = current.width else {
        return false;
    };
    // Seeded from the draft: re-seeding from `was` every frame would undo a
    // drag as it happens.
    let draft_id = ui.id().with("markup.width.draft");
    let mut value = drafted::<f64>(ui, draft_id, was);
    let (widget, refusal) = entry::drag_value(
        ui,
        &mut value,
        entry::Kind::Length(entry::LengthUnit::Point),
    );
    let response = refusal.show(
        ui.add(
            widget
                .range(MIN_WIDTH_PT..=MAX_WIDTH_PT)
                .speed(0.1)
                .max_decimals(2),
        ),
    );
    let _ = ui.allocate_space(egui::Vec2::new(
        (FIELD_WIDTH - response.rect.width()).max(0.0),
        0.0,
    ));
    let ended = keep_draft(ui, draft_id, &response, value);
    if ended && (value - was).abs() > f64::EPSILON {
        *parked = Some((target.clone(), MarkupEdit::Width(value)));
        return true;
    }
    false
}

/// The constant opacity, `/CA`.
pub(super) fn opacity(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let was = (current.alpha.unwrap_or(1.0) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8;
    let draft_id = ui.id().with("markup.opacity.draft");
    let mut percent = drafted::<u8>(ui, draft_id, was);
    let (widget, refusal) = entry::drag_value(ui, &mut percent, entry::Kind::Number(&["%"]));
    let response = refusal.show(
        ui.add(
            widget
                .range(0..=100)
                .speed(1.0)
                .suffix(t::markup_opacity_suffix()),
        ),
    );
    let _ = ui.allocate_space(egui::Vec2::new(
        (FIELD_WIDTH - response.rect.width()).max(0.0),
        0.0,
    ));
    let ended = keep_draft(ui, draft_id, &response, percent);
    if ended && percent != was {
        *parked = Some((
            target.clone(),
            MarkupEdit::Opacity(StyleEdit::Set(f64::from(percent) / 100.0)),
        ));
        return true;
    }
    false
}

/// The border line style, `/BS` `/S` and `/D`.
pub(super) fn dash(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    if !current.offers_dash() {
        return false;
    }
    let Some(picked) = linestyle::chooser(
        ui,
        // ui-text-exempt: internal widget id, never displayed
        "ribbon-format-markup-dash",
        current.dash,
        DASH_WIDTH,
    ) else {
        return false;
    };
    // A pattern the engine will not build parks nothing: substituting another
    // would write a dash the operator did not choose.
    let Some(edit) = picked.style_edit() else {
        return false;
    };
    *parked = Some((target.clone(), MarkupEdit::Dash(edit)));
    true
}

/// Which ends of a `/Line` or `/PolyLine` carry an arrowhead.
pub(super) fn endings(
    ui: &mut Ui,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    if !current.offers_endings() {
        return false;
    }
    let Some(pair) = current.endings else {
        return false;
    };
    let was = Ends::of(pair);
    let shape = arrow_shape(pair);
    let mut invoked = false;
    egui::ComboBox::from_id_salt("ribbon-format-markup-endings")
        .width(ENDINGS_WIDTH)
        .selected_text(was.label())
        .show_ui(ui, |ui| {
            for &option in Ends::ALL {
                if ui.selectable_label(option == was, option.label()).clicked() && option != was {
                    *parked = Some((
                        target.clone(),
                        MarkupEdit::Endings(StyleEdit::Set(option.applied(shape))),
                    ));
                    invoked = true;
                }
            }
            // Above the separator, which ends; below it, an act on the file. A
            // button, so it can never look like the selected position.
            if current.offers_endings_clear() {
                ui.separator();
                if ui
                    .button(t::markup_endings_clear())
                    .on_hover_text(t::markup_endings_clear_hint())
                    .clicked()
                {
                    *parked = Some((target.clone(), MarkupEdit::Endings(StyleEdit::Clear)));
                    invoked = true;
                }
            }
        });
    invoked
}

/// The placeholder a greyed control shows in place of a value it does not have.
pub(super) fn placeholder(ui: &mut Ui, kind: &str) {
    let wide = kind == ribbontabs::MARKUP_ENDINGS;
    let want = if wide { ENDINGS_WIDTH } else { FIELD_WIDTH };
    let response = ui.add_enabled(false, egui::Button::new(t::text_value_absent()));
    let _ = ui.allocate_space(egui::Vec2::new(
        (want - response.rect.width()).max(0.0),
        0.0,
    ));
}

/// The band's swatch over one annotation colour, in its own device space:
/// the colour picked, on the frame the picker closes changed, so a drag
/// across it is one edit.
fn swatch(ui: &mut Ui, salt: &str, shown: Color, region: &str) -> Option<Color> {
    use pdfcer_gui_base::ink::Ink;
    use pdfcer_gui_colourpick::colourpick::{Pick, Shown, Spaces, show};
    let pick = Pick {
        ink: Ink::from(shown),
        opacity: None,
    };
    show(ui, salt, Shown::Agreed(pick), Spaces::ALL, region, "").map(|p| p.ink.into())
}
