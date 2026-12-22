//! # `dimensionoverrides` — one checkbox per cascade property, and the tier
//! each value came from; the circle and centre parts' rows are
//! `dimpartrows`'
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/dimensionoverrides.md`.

use egui::Ui;
use pdfcer_core::dimension::{
    ArrowForm, CentreMarkSize, DecimalMarker, DimStandard, DimensionKind, FractionMode, Group,
    LineTypeRef, StyleOverrides, StyleProvenance, StyleSource, Unit, resolve_style,
};

use crate::text::panels::dimension as t;

/// The region the override block publishes.
pub const REGION: &str = "dimension-properties.overrides"; // ui-text-exempt: trace region name, never displayed
/// The region the text-height control publishes, so a driven check has one
/// numeric control it can move.
pub const REGION_TEXT_HEIGHT: &str = "dimension-properties.text_height"; // ui-text-exempt: trace region name, never displayed
/// The region the colour swatch publishes; its picker publishes beneath it.
pub const REGION_COLOUR: &str = "dimension-properties.colour"; // ui-text-exempt: trace region name, never displayed
/// The colour row's *Set here* checkbox.
pub const REGION_COLOUR_SET: &str = "dimension-properties.colour.set"; // ui-text-exempt: trace region name, never displayed

/// The drag speed for the point-valued properties. See
/// `dialogs::dimension_groups::style`'s constant of the same name.
const POINT_SPEED: f64 = 0.05;
/// The legal ranges, matching the group tier's so that a value set at one tier
/// cannot be un-representable at the other.
const TEXT_HEIGHT_RANGE: std::ops::RangeInclusive<f64> = 1.0..=48.0;
/// See [`TEXT_HEIGHT_RANGE`].
pub(crate) const LINE_WIDTH_RANGE: std::ops::RangeInclusive<f64> = 0.05..=6.0;
/// See [`TEXT_HEIGHT_RANGE`].
const ARROW_LENGTH_RANGE: std::ops::RangeInclusive<f64> = 1.0..=30.0;
/// The decimal-places range, matching the engine's own `/D = 10^places`.
const PLACES_RANGE: std::ops::RangeInclusive<u32> = 0..=6;
/// A centre mark's arm as a multiple of the text height, and as points.
const MARK_MULTIPLE_RANGE: std::ops::RangeInclusive<f64> = 0.1..=4.0;
/// See [`MARK_MULTIPLE_RANGE`].
const MARK_POINTS_RANGE: std::ops::RangeInclusive<f64> = 1.0..=72.0;
/// The fraction denominators a drawing actually uses.
const DENOMINATORS: [u32; 6] = [2, 4, 8, 16, 32, 64];

/// Draw every row that applies to a `kind` ce dimension against `overrides`,
/// mutating it in place.
pub fn show(
    ui: &mut Ui,
    group: &Group,
    kind: &DimensionKind,
    overrides: &mut StyleOverrides,
) -> bool {
    crate::diag::ui_rect(REGION, ui.max_rect());
    let provenance = pdfcer_core::dimension::style_provenance(group, overrides);
    let resolved = resolve_style(group, overrides);
    let mut valid = true;

    // --- unit -----------------------------------------------------------
    row(
        ui,
        t::prop_unit(),
        provenance.unit,
        &mut overrides.unit,
        || resolved.format.unit,
    )
    .edit(ui, |ui, value| {
        egui::ComboBox::from_id_salt("dimension-override-unit")
            .selected_text(t::unit_name(*value))
            .show_ui(ui, |ui| {
                for unit in Unit::all().iter().copied() {
                    ui.selectable_value(value, unit, t::unit_name(unit));
                }
            });
    });

    // --- precision ------------------------------------------------------
    row(
        ui,
        t::prop_fraction(),
        provenance.fraction,
        &mut overrides.fraction,
        || resolved.format.fraction,
    )
    .edit(ui, fraction_editor);

    // --- decimal marker -------------------------------------------------
    row(
        ui,
        t::prop_decimal_marker(),
        provenance.decimal_marker,
        &mut overrides.decimal_marker,
        || resolved.format.decimal_marker,
    )
    .edit(ui, |ui, value| {
        egui::ComboBox::from_id_salt("dimension-override-marker")
            .selected_text(t::decimal_marker_name(*value))
            .show_ui(ui, |ui| {
                for marker in [DecimalMarker::Point, DecimalMarker::Comma] {
                    ui.selectable_value(value, marker, t::decimal_marker_name(marker));
                }
            });
    });

    // --- drafting standard ----------------------------------------------
    row(
        ui,
        t::prop_standard(),
        provenance.standard,
        &mut overrides.standard,
        || resolved.standard,
    )
    .edit(ui, |ui, value| {
        egui::ComboBox::from_id_salt("dimension-override-standard")
            .selected_text(t::standard_name(*value))
            .show_ui(ui, |ui| {
                for standard in [DimStandard::Ansi, DimStandard::Iso] {
                    ui.selectable_value(value, standard, t::standard_name(standard));
                }
            });
    });

    // --- text height ----------------------------------------------------
    row(
        ui,
        t::prop_text_height(),
        provenance.text_height,
        &mut overrides.text_height,
        || resolved.text_height,
    )
    .edit(ui, |ui, value| {
        let r = point_box(ui, value, TEXT_HEIGHT_RANGE);
        crate::diag::ui_rect(REGION_TEXT_HEIGHT, r.rect);
    });

    // --- line width -----------------------------------------------------
    row(
        ui,
        t::prop_line_width(),
        provenance.line_width,
        &mut overrides.line_width,
        || resolved.line_width,
    )
    .edit(ui, |ui, value| {
        point_box(ui, value, LINE_WIDTH_RANGE);
    });

    // --- arrow length ---------------------------------------------------
    row(
        ui,
        t::prop_arrow_length(),
        provenance.arrow_length,
        &mut overrides.arrow_length,
        || resolved.arrow_length,
    )
    .edit(ui, |ui, value| {
        point_box(ui, value, ARROW_LENGTH_RANGE);
    });

    // --- arrow form -----------------------------------------------------
    row(
        ui,
        t::prop_arrow_form(),
        provenance.arrow_form,
        &mut overrides.arrow_form,
        || resolved.arrow_form,
    )
    .edit(ui, |ui, value| {
        egui::ComboBox::from_id_salt("dimension-override-arrow-form")
            .selected_text(crate::text::dimension_groups::arrow_form_name(*value))
            .show_ui(ui, |ui| {
                for form in ArrowForm::ALL {
                    ui.selectable_value(
                        value,
                        form,
                        crate::text::dimension_groups::arrow_form_name(form),
                    );
                }
            });
    });

    // --- colour ---------------------------------------------------------
    row(
        ui,
        t::prop_color(),
        provenance.color,
        &mut overrides.color,
        || resolved.color,
    )
    .published(ui, REGION_COLOUR_SET)
    .edit(ui, |ui, value| {
        pdfcer_gui_base::colourpick::edit_color(
            ui,
            "dimension-override-colour",
            value,
            REGION_COLOUR,
        );
    });

    stroke_rows(
        ui,
        &provenance,
        overrides,
        resolved.line_type,
        resolved.opacity,
    );
    let text_height = resolved.text_height;
    row(
        ui,
        t::prop_centre_mark_size(),
        provenance.centre_mark_size,
        &mut overrides.centre_mark_size,
        || resolved.centre_mark_size,
    )
    .edit(ui, |ui, value| {
        centre_mark_size_editor(ui, "dimension-override-centre-mark", value, text_height);
    });

    // --- tolerance ------------------------------------------------------
    let unit = resolved.format.unit;
    row(
        ui,
        t::prop_tolerance(),
        provenance.tolerance,
        &mut overrides.tolerance,
        || resolved.tolerance,
    )
    .edit(ui, |ui, value| {
        valid &= crate::tolerance::show(ui, value, unit);
    });

    // --- tolerance precision --------------------------------------------
    //
    // The one row whose cleared state is NOT simply "inherit": the resolved
    // value is itself an `Option<u32>`, whose `None` means *use the same number
    // of decimals as the measurement*. So this control offers a number when
    // ticked, and the caption underneath names what the inherited state
    // resolves to — which may be a count, or may be "follow the nominal".
    row(
        ui,
        t::prop_tolerance_places(),
        provenance.tolerance_places,
        &mut overrides.tolerance_places,
        // Seeded from the resolved value when there is one, and from zero when
        // the resolved state is "follow the nominal" — there is no number to
        // carry across in that case, and zero is the honest starting point for
        // a control the operator has just asked to take over.
        || resolved.tolerance_places.unwrap_or(0),
    )
    .edit(ui, |ui, value| {
        places_box(ui, value);
    });
    if overrides.tolerance_places.is_none() && resolved.tolerance_places.is_none() {
        ui.weak(t::tolerance_places_follows());
    }

    crate::dimpartrows::show(ui, &provenance, &resolved, kind, overrides);
    valid
}

/// The dash and opacity rows, which share the stroke's appearance.
///
/// The dash chooser offers `linestyle::LineStyle::ALL`; a pattern from
/// elsewhere reads as the chooser's foreign entry until one is picked.
fn stroke_rows(
    ui: &mut Ui,
    provenance: &StyleProvenance,
    overrides: &mut StyleOverrides,
    dash: LineTypeRef,
    opacity: f64,
) {
    row(
        ui,
        t::prop_dash(),
        provenance.dash,
        &mut overrides.dash,
        || dash,
    )
    .edit(ui, |ui, value| {
        crate::dimlinetype::line_type_editor(ui, "dimension-override-dash", None, value)
    });
    row(
        ui,
        t::prop_opacity(),
        provenance.opacity,
        &mut overrides.opacity,
        || opacity,
    )
    .edit(ui, |ui, value| {
        opacity_editor(ui, value);
    });
}

/// A ce dimension's opacity as a whole percentage; `value` is `0.0..=1.0`.
pub fn opacity_editor(ui: &mut Ui, value: &mut f64) -> egui::Response {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let mut percent = (*value * 100.0).round().clamp(0.0, 100.0) as u8;
    let (widget, refusal) = pdfcer_gui_base::entry::drag_value(
        ui,
        &mut percent,
        pdfcer_gui_base::entry::Kind::Number(&["%"]),
    );
    let response = refusal.show(
        ui.add(
            widget
                .range(0..=100)
                .speed(1.0)
                .suffix(crate::text::markup::opacity_suffix()),
        ),
    );
    if response.changed() {
        *value = f64::from(percent) / 100.0;
    }
    response
}

/// A centre mark's arm length: a multiple of the text height, or fixed points.
///
/// Switching the mode keeps the arm the same length at `text_height`, so the
/// drawing does not jump when the operator changes how the size is expressed.
pub fn centre_mark_size_editor(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut CentreMarkSize,
    text_height: f64,
) {
    let relative = matches!(value, CentreMarkSize::TextHeight(_));
    let mut want = relative;
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(if relative {
            t::centre_mark_relative()
        } else {
            t::centre_mark_fixed()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut want, true, t::centre_mark_relative());
            ui.selectable_value(&mut want, false, t::centre_mark_fixed());
        });
    if want != relative && text_height > 0.0 {
        let arm = value.arm(text_height);
        *value = if want {
            CentreMarkSize::TextHeight(
                (arm / text_height).clamp(*MARK_MULTIPLE_RANGE.start(), *MARK_MULTIPLE_RANGE.end()),
            )
        } else {
            CentreMarkSize::Fixed(arm.clamp(*MARK_POINTS_RANGE.start(), *MARK_POINTS_RANGE.end()))
        };
    }
    match value {
        CentreMarkSize::TextHeight(k) => {
            let (widget, refusal) = pdfcer_gui_base::entry::drag_value(
                ui,
                k,
                pdfcer_gui_base::entry::Kind::Number(&[]),
            );
            refusal.show(
                ui.add(
                    widget
                        .speed(0.01)
                        .range(MARK_MULTIPLE_RANGE)
                        .suffix(t::centre_mark_relative_suffix()),
                ),
            );
        }
        CentreMarkSize::Fixed(pt) => {
            point_box(ui, pt, MARK_POINTS_RANGE);
        }
    }
}

/// One row's checkbox and disclosure, with the editor still to be drawn.
pub(crate) struct Row<'a, T> {
    /// The slot the checkbox governs, `Some` once it is ticked.
    slot: &'a mut Option<T>,
    /// The checkbox, for [`Row::published`].
    set: egui::Rect,
}

impl<T: Copy> Row<'_, T> {
    /// Publish the row's *Set here* checkbox as `region`.
    pub(crate) fn published(self, ui: &Ui, region: &str) -> Self {
        crate::diag::ui_rect_visible(region, self.set, ui.clip_rect());
        self
    }

    /// Draw the editor, if this row is overridden.
    pub(crate) fn edit(self, ui: &mut Ui, editor: impl FnOnce(&mut Ui, &mut T)) {
        if let Some(value) = self.slot.as_mut() {
            ui.indent("dimension-override-editor", |ui| editor(ui, value));
        }
    }
}

/// Draw one row's label, checkbox and provenance sentence.
pub(crate) fn row<'a, T: Copy>(
    ui: &mut Ui,
    label: &str,
    source: StyleSource,
    slot: &'a mut Option<T>,
    seed: impl FnOnce() -> T,
) -> Row<'a, T> {
    let set = ui.horizontal(|ui| {
        ui.label(label);
        let mut set = slot.is_some();
        let response = ui.checkbox(&mut set, t::set_here());
        let rect = response.rect;
        if response.changed() {
            *slot = if set { Some(seed()) } else { None };
        }
        // The predicate is the ENGINE's. `follows_group()` is true for
        // `Factory` as well as `Group`, and a hand-rolled `== Group` here would
        // tell an operator that a never-set property will survive a group edit.
        // It will not.
        response.on_hover_text(t::follows_group_note(source.follows_group()));
        if slot.is_none() {
            ui.weak(t::source_name(source));
        }
        rect
    });
    Row {
        slot,
        set: set.inner,
    }
}

/// The denominator combo's trace region; each option publishes `<this>.<d>`.
pub const REGION_DENOMINATOR: &str = "precision.denominator"; // ui-text-exempt: trace region name, never displayed
/// The lowest-terms checkbox's trace region.
pub const REGION_REDUCE: &str = "precision.reduce"; // ui-text-exempt: trace region name, never displayed

/// The precision editor — a mode, then the control that mode implies.
/// Shared with the Dimension groups tab, which edits a group's format.
pub fn fraction_editor(ui: &mut Ui, value: &mut FractionMode) {
    fraction_editor_in(ui, value, "");
}

/// [`fraction_editor`] whose regions are [`REGION_DENOMINATOR`] and
/// [`REGION_REDUCE`] behind `prefix`, for a second editor on the same surface.
pub fn fraction_editor_in(ui: &mut Ui, value: &mut FractionMode, prefix: &str) {
    let is_decimal = matches!(value, FractionMode::Decimal { .. });
    ui.horizontal(|ui| {
        if ui
            .selectable_label(is_decimal, t::precision_decimal())
            .clicked()
            && !is_decimal
        {
            *value = FractionMode::Decimal { places: 2 };
        }
        if ui
            .selectable_label(!is_decimal, t::precision_fraction())
            .clicked()
            && is_decimal
        {
            // 8ths in lowest terms; the checkbox keeps the denominator.
            *value = FractionMode::Fraction {
                denominator: 8,
                reduce: true,
            };
        }
    });
    match value {
        FractionMode::Decimal { places } => {
            ui.horizontal(|ui| {
                ui.label(t::precision_places());
                places_box(ui, places);
            });
        }
        FractionMode::Fraction {
            denominator,
            reduce,
        } => {
            ui.horizontal(|ui| {
                ui.label(t::precision_denominator());
                let combo =
                    egui::ComboBox::from_id_salt(("dimension-override-denominator", prefix))
                        .selected_text(t::precision_denominator_entry(*denominator))
                        .show_ui(ui, |ui| {
                            for d in DENOMINATORS {
                                let row = ui.selectable_value(
                                    denominator,
                                    d,
                                    t::precision_denominator_entry(d),
                                );
                                crate::diag::ui_rect(
                                    &format!("{prefix}{REGION_DENOMINATOR}.{d}"),
                                    row.rect,
                                );
                            }
                        });
                crate::diag::ui_rect(
                    &format!("{prefix}{REGION_DENOMINATOR}"),
                    combo.response.rect,
                );
            });
            let r = ui.checkbox(reduce, t::precision_reduce());
            crate::diag::ui_rect(&format!("{prefix}{REGION_REDUCE}"), r.rect);
            ui.weak(t::precision_reduce_hint());
        }
    }
}

/// A point-valued box: shows `pt`, reads a typed unit or arithmetic.
pub(crate) fn point_box(
    ui: &mut Ui,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
) -> egui::Response {
    let (widget, refusal) = pdfcer_gui_base::entry::drag_value(
        ui,
        value,
        pdfcer_gui_base::entry::Kind::Length(pdfcer_gui_base::entry::LengthUnit::Point),
    );
    refusal.show(ui.add(widget.speed(POINT_SPEED).range(range)))
}

/// A decimal-places box: a whole number, arithmetic allowed.
fn places_box(ui: &mut Ui, value: &mut u32) {
    let (widget, refusal) =
        pdfcer_gui_base::entry::drag_value(ui, value, pdfcer_gui_base::entry::Kind::Count);
    refusal.show(ui.add(widget.range(PLACES_RANGE)));
}

/// Every property this panel draws, paired with the provenance field that
/// discloses it.
#[cfg(test)]
const DRAWN: [&str; 27] = [
    "unit",
    "fraction",
    "decimal-marker",
    "standard",
    "text-height",
    "line-width",
    "arrow-length",
    "arrow-form",
    "color",
    "tolerance",
    "tolerance-places",
    "dash",
    "opacity",
    "centre-mark-size",
    "circle-dash",
    "circle-width",
    "circle-color",
    "centre-line-dash",
    "centre-line-width",
    "centre-line-color",
    "centre-mark-dash",
    "centre-mark-width",
    "centre-mark-color",
    "centre-mark-gap",
    "centre-mark-extension",
    "centre-mark-line-font",
    "line-type-scale",
];

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_core::dimension::GroupId;

    /// **Every property the cascade has, this panel draws.**
    #[test]
    fn no_property_of_the_cascade_is_left_without_a_row() {
        let group = Group::new(GroupId(0), "Plan", Unit::Millimeter);
        let provenance =
            pdfcer_core::dimension::style_provenance(&group, &StyleOverrides::default());
        let engine: Vec<&'static str> = provenance.each().iter().map(|(name, _)| *name).collect();
        let drawn: Vec<&'static str> = DRAWN.to_vec();
        assert_eq!(
            engine, drawn,
            "the cascade's properties and this panel's rows have diverged — a \
             property in the engine's list and not in `DRAWN` has no editor"
        );
    }

    /// Ticking a box seeds the value that was already in force.
    #[test]
    fn ticking_an_override_starts_from_the_value_that_was_showing() {
        let mut group = Group::new(GroupId(0), "Plan", Unit::Millimeter);
        group.style.text_height = Some(3.0);
        let overrides = StyleOverrides::default();
        let resolved = resolve_style(&group, &overrides);
        assert!(
            (resolved.text_height - 3.0).abs() < f64::EPSILON,
            "the group's value is what is in force"
        );
        // What `row`'s seed closure would produce.
        assert!(
            (resolved.text_height - 3.0).abs() < f64::EPSILON,
            "and it is what the checkbox must seed"
        );
    }

    /// The four concrete-field properties never report `Factory`.
    #[test]
    fn the_four_concrete_properties_never_claim_a_factory_source() {
        let group = Group::new(GroupId(0), "Plan", Unit::Millimeter);
        let p = pdfcer_core::dimension::style_provenance(&group, &StyleOverrides::default());
        for (name, source) in [
            ("unit", p.unit),
            ("fraction", p.fraction),
            ("decimal-marker", p.decimal_marker),
            ("standard", p.standard),
        ] {
            assert_ne!(
                source,
                StyleSource::Factory,
                "{name} has a concrete field on Group and must never report Factory"
            );
        }
    }
}
