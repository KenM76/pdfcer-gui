//! # `panels::properties::markup::anyannot` — what every annotation takes
//!
//! Opacity for an annotation outside `set_markup_style`'s family
//! (`set_annot_opacity`), the icon colour of a caret, attachment, sound or
//! screen mark (`set_marker_style`), the colour and icon any other mark
//! carries (read-only, from `annot::Annotation`), and the redraw offer a
//! refused restyle of the selected annotation leaves behind.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/markup/anyannot.md`.

use egui::Ui;
use pdfcer_forms::annot_author::Color;
use pdfcer_forms::annot_author::restyle::StyleEdit;
use pdfcer_gui_base::entry;
use pdfcer_gui_base::redrawoffer::{RedrawOffer, Why};

use crate::text::panels::properties as t;
use crate::text::panels::textannotstyle as ts;
use pdfcer_gui_base::annotaction::AnnotAction;
use pdfcer_gui_base::annotselection::AnnotTarget;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// The opacity field's region.
pub(super) const OPACITY_REGION: &str = "properties.markup.any.opacity"; // ui-text-exempt: trace region name, never displayed
/// The marker colour swatch's region.
pub(super) const MARKER_REGION: &str = "properties.markup.any.marker"; // ui-text-exempt: trace region name, never displayed
/// The read-only colour and icon row's region.
pub(super) const FACTS_REGION: &str = "properties.markup.any.facts"; // ui-text-exempt: trace region name, never displayed
/// The redraw button's region.
pub(super) const REDRAW_REGION: &str = "properties.markup.any.redraw"; // ui-text-exempt: trace region name, never displayed

/// **The annotation's `/CA`**, through `set_annot_opacity`, which writes the
/// dictionary only and leaves the appearance bytes alone.
pub(super) fn opacity_row(
    ui: &mut Ui,
    alpha: Option<f64>,
    target: &AnnotTarget,
    actions: &mut Vec<Action>,
) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let read = (alpha.unwrap_or(1.0) * 100.0).round().clamp(0.0, 100.0) as u8;
    let mut percent = read;
    ui.horizontal(|ui| {
        ui.label(t::markup_opacity_label());
        let (widget, refusal) = entry::drag_value(ui, &mut percent, entry::Kind::Number(&["%"]));
        let response = refusal.show(
            ui.add(
                widget
                    .range(0..=100)
                    .speed(1.0)
                    .suffix(t::markup_opacity_suffix()),
            ),
        );
        crate::diag::ui_rect_visible(OPACITY_REGION, response.rect, ui.clip_rect());
        if (response.drag_stopped() || response.lost_focus()) && percent != read {
            actions.push(Action::Annot(AnnotAction::SetOpacity {
                id: target.id,
                opacity: StyleEdit::Set(f64::from(percent) / 100.0),
            }));
        }
        if alpha.is_some() && ui.button(t::markup_clear()).clicked() {
            actions.push(Action::Annot(AnnotAction::SetOpacity {
                id: target.id,
                opacity: StyleEdit::Clear,
            }));
        }
    });
}

/// **A marker's icon colour**, through `set_marker_style`.
pub(super) fn marker_row(
    ui: &mut Ui,
    colour: super::Swatch,
    target: &AnnotTarget,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.label(ts::marker_colour_label());
        let black = Color::Rgb(0.0, 0.0, 0.0);
        // ui-text-exempt: an egui id salt, never displayed
        if let Some(color) =
            super::pick(ui, "properties-annot-marker", colour, black, MARKER_REGION)
        {
            actions.push(Action::Annot(AnnotAction::SetMarkerColour {
                id: target.id,
                color,
                redraw_as_plain: false,
            }));
        }
    });
}

/// **The colour and icon the mark carries**, read-only: `/C` and `/Name` as
/// `annot::Annotation::color` and `annot::Annotation::icon` report them, for a
/// mark no restyle verb reads. The swatch is the colour as written, so an
/// absent or malformed `/C` shows as none rather than a subtype default.
pub(super) fn facts_row(ui: &mut Ui, doc: &OpenDoc, target: &AnnotTarget) {
    let Some(page) = doc.pages.get(target.page) else {
        return;
    };
    let Some(annot) = pdfcer_annot::annot::page_annotations(&doc.session.graph(), page.id)
        .into_iter()
        .find(|a| a.id == Some(target.id))
    else {
        return;
    };
    let colour = annot.color.as_deref().and_then(device);
    let response = ui.horizontal(|ui| {
        ui.label(t::facts_colour_label());
        match colour {
            Some(c) => {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 12.0), egui::Sense::hover());
                let fill = pdfcer_gui_base::colourpick::Ink::from(c).screen();
                ui.painter().rect_filled(rect, 2.0, fill);
            }
            None => {
                ui.label(egui::RichText::new(t::facts_no_colour()).weak());
            }
        }
        if let Some(icon) = &annot.icon {
            ui.separator();
            ui.label(t::facts_icon_label());
            ui.label(String::from_utf8_lossy(icon));
        }
    });
    crate::diag::ui_rect_visible(FACTS_REGION, response.response.rect, ui.clip_rect());
    crate::diag::trace_changed(FACTS_REGION, || {
        let none = || "none".to_owned(); // ui-text-exempt: trace token
        format!(
            // ui-text-exempt: diagnostic trace, never displayed
            "annot-facts-shown id={} colour={} icon={}",
            target.id.num,
            annot.color.as_ref().map_or_else(none, |c| {
                c.iter().map(f64::to_string).collect::<Vec<_>>().join(",")
            }),
            annot
                .icon
                .as_ref()
                .map_or_else(none, |i| String::from_utf8_lossy(i).into_owned()),
        )
    });
}

/// `/C`'s components as the device colour their count names (Table 164): one
/// gray, three RGB, four CMYK; any other count names none.
fn device(c: &[f64]) -> Option<Color> {
    match *c {
        [g] => Some(Color::Gray(g)),
        [r, g, b] => Some(Color::Rgb(r, g, b)),
        [c, m, y, k] => Some(Color::Cmyk(c, m, y, k)),
        _ => None,
    }
}

/// **The redraw offer** for the selected annotation, when its last restyle
/// was refused for a look pdfcer cannot redraw faithfully: the reason, and the
/// button that retries the same change with the redraw allowed.
pub(super) fn offer_row(
    ui: &mut Ui,
    offer: Option<&RedrawOffer>,
    target: &AnnotTarget,
    actions: &mut Vec<Action>,
) {
    let Some(offer) = offer.filter(|o| o.id == target.id) else {
        return;
    };
    let (why, button) = match offer.why {
        Why::TextBoxForeign => (
            ts::redraw_offer_text_box_foreign(),
            ts::redraw_as_plain_button(),
        ),
        Why::TextBoxRich => (
            ts::redraw_offer_text_box_rich(),
            ts::redraw_as_plain_button(),
        ),
        Why::MarkerForeign => (
            ts::redraw_offer_marker_foreign(),
            ts::redraw_marker_button(),
        ),
    };
    ui.label(egui::RichText::new(why).small());
    let response = ui.button(button);
    crate::diag::ui_rect_visible(REDRAW_REGION, response.rect, ui.clip_rect());
    if response.clicked() {
        actions.push(Action::Annot(offer.retry()));
    }
}
