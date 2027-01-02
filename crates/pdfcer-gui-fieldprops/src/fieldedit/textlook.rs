//! The rows for the text a form field draws: its face, size and colour, which
//! `/DA` holds as one string, so every edit here writes all three.
//!
//! Design and rationale:
//! `docs/modules/pdfcer-gui-fieldprops/fieldedit/textlook.md`.

use egui::Ui;
use pdfcer_fonts::fontdata::Std14;
use pdfcer_fonts::vartext::TextColor;
use pdfcer_forms::forms::Field;
use pdfcer_forms::verbs::author_spec::FieldAppearance;
use pdfcer_forms::verbs::field_edit_types::FieldEdit;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::entry;
use pdfcer_gui_base::fieldaction::FieldAction;

use super::{TEXT_COLOUR_REGION, TEXT_FONT_REGION, TEXT_SIZE_REGION};
use crate::drafts::FieldDrafts;
use crate::text::panels::formfield as t;

/// `/DA` — the face, size and colour the field draws its own text in.
/// `OPERATOR_REQUESTS.md` O202's other half; the box's own fill and outline are
/// `crate::widgetedit`'s rows, a different dictionary set by a different verb.
pub(super) fn text_appearance_rows(
    ui: &mut Ui,
    field: &Field,
    fqn: &str,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) {
    let current = current_appearance(field);

    ui.add_space(4.0);
    ui.label(t::text_heading());

    let Some(ink) = current.ink else {
        ui.label(
            egui::RichText::new(t::text_colour_unshowable())
                .small()
                .weak(),
        );
        return;
    };

    font_row(ui, &current.font, ink, current.size, fqn, actions);
    text_size_row(ui, &current, ink, fqn, state, actions);
    text_colour_row(ui, &current.font, ink, current.size, fqn, actions);
}

/// The face, as the fourteen every reader has built in.
fn font_row(
    ui: &mut Ui,
    font: &Face,
    ink: TextColor,
    size: f64,
    fqn: &str,
    actions: &mut Vec<Action>,
) {
    let selected = match font {
        Face::Builtin(f) => t::text_font_name(*f).to_owned(),
        Face::Embedded(key) => t::text_font_embedded(&String::from_utf8_lossy(key)),
    };
    let mut chosen: Option<Std14> = match font {
        Face::Builtin(f) => Some(*f),
        Face::Embedded(_) => None,
    };
    let before = chosen;

    let response = ui
        .horizontal(|ui| {
            ui.label(t::label_text_font());
            egui::ComboBox::from_id_salt("properties-field-text-font")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for f in Std14::ALL {
                        ui.selectable_value(&mut chosen, Some(f), t::text_font_name(f));
                    }
                });
        })
        .response;
    crate::diag::ui_rect_visible(TEXT_FONT_REGION, response.rect, ui.clip_rect());
    response.on_hover_text(t::label_text_font_hover());

    if let Some(f) = chosen
        && chosen != before
    {
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit: appearance_edit(&Face::Builtin(f), size, ink),
                touched: t::touched_text_font(),
            }
            .into(),
        );
    }
}

/// `Tf`'s size, with **zero meaning auto** — Table 224's own convention, not
/// this pane's.
fn text_size_row(
    ui: &mut Ui,
    current: &Appearance,
    ink: TextColor,
    fqn: &str,
    state: &mut FieldDrafts,
    actions: &mut Vec<Action>,
) {
    let draft = state.field_props_mut();
    ui.horizontal(|ui| {
        ui.label(t::label_text_size());
        // Auto (zero) reads as a word, so it carries no unit.
        let auto = draft.font_size <= 0.0;
        let kind = entry::Kind::Length(entry::LengthUnit::Point);
        let (widget, refusal) = if auto {
            entry::drag_value_unlabelled(ui, &mut draft.font_size, kind)
        } else {
            entry::drag_value(ui, &mut draft.font_size, kind)
        };
        let response = refusal.show(
            ui.add(
                widget
                    .speed(0.5)
                    .range(0.0..=1440.0)
                    .custom_formatter(|n, _| {
                        if n <= 0.0 {
                            t::text_size_auto().to_owned()
                        } else {
                            format!("{n:.0}")
                        }
                    }),
            ),
        );
        crate::diag::ui_rect_visible(TEXT_SIZE_REGION, response.rect, ui.clip_rect());
        let response = response.on_hover_text(t::label_text_size_hover());
        if (response.drag_stopped() || response.lost_focus())
            && (draft.font_size - current.size).abs() > f64::EPSILON
        {
            actions.push(
                FieldAction::EditProperties {
                    field: fqn.to_owned(),
                    edit: appearance_edit(&current.font, draft.font_size, ink),
                    touched: t::touched_text_size(),
                }
                .into(),
            );
        }
    });
}

/// The ink the value's glyphs are drawn in.
fn text_colour_row(
    ui: &mut Ui,
    font: &Face,
    ink: TextColor,
    size: f64,
    fqn: &str,
    actions: &mut Vec<Action>,
) {
    use pdfcer_gui_colourpick::colourpick::{self, Pick, Shown, Spaces};
    let picked = ui
        .horizontal(|ui| {
            ui.label(t::label_text_colour())
                .on_hover_text(t::label_text_colour_hover());
            colourpick::show(
                ui,
                // ui-text-exempt: an egui id salt, never displayed
                "properties-field-text-colour",
                Shown::Agreed(Pick {
                    ink: ink.into(),
                    opacity: None,
                }),
                Spaces::ALL,
                TEXT_COLOUR_REGION,
                "",
            )
        })
        .inner;

    if let Some(pick) = picked {
        let picked: TextColor = pick.ink.into();
        actions.push(
            FieldAction::EditProperties {
                field: fqn.to_owned(),
                edit: appearance_edit(font, size, picked),
                touched: t::touched_text_colour(),
            }
            .into(),
        );
    }
}

/// What the field's `/DA` says today, in the shape the three rows need.
pub(super) struct Appearance {
    /// The face its `Tf` names.
    font: Face,
    /// Points; `0.0` is Table 224's auto-size.
    pub(super) size: f64,
    /// The ink, or `None` when the file states one in a space that has no
    /// `TextColor` — see [`text_appearance_rows`] on why that removes the group
    /// rather than just the swatch.
    ink: Option<TextColor>,
}

/// A `/DA`'s `Tf` face, split by whether this pane can re-author it.
enum Face {
    /// One of the fourteen: `FieldFont::Standard`, which cannot fail for want
    /// of a resource because pdfcer authors the `/DR` entry.
    Builtin(Std14),
    /// A key already in `/AcroForm` `/DR` `/Font` — `FieldFont::Resource`,
    /// which the engine refuses by name if it is not there.
    Embedded(Vec<u8>),
}

/// §12.7.3.3's own default: a `/DA` that sets no colour draws in the
/// graphics-state black, so that is what the swatch opens on rather than a
/// colour this pane invented.
const DEFAULT_INK: TextColor = TextColor::Gray(0.0);

/// Read the field's effective `/DA`.
pub(super) fn current_appearance(field: &Field) -> Appearance {
    let parsed = field
        .default_appearance
        .as_deref()
        .and_then(|da| pdfcer_fonts::vartext::parse_default_appearance(da).ok());
    let Some(da) = parsed else {
        return Appearance {
            font: Face::Builtin(Std14::Helvetica),
            size: 0.0,
            ink: Some(DEFAULT_INK),
        };
    };
    Appearance {
        font: face_of(&da.font_name),
        size: da.font_size,
        ink: (!da.color_unmodelled).then(|| da.color.unwrap_or(DEFAULT_INK)),
    }
}

/// A `/DA` resource key, as one of the fourteen when it names one.
fn face_of(key: &[u8]) -> Face {
    pdfcer_gui_prefs::fieldlook::builtin_face(key)
        .map_or_else(|| Face::Embedded(key.to_vec()), Face::Builtin)
}

/// One `FieldEdit` carrying a whole `/DA`.
fn appearance_edit(font: &Face, size: f64, ink: TextColor) -> FieldEdit {
    let appearance = match font {
        Face::Builtin(f) => FieldAppearance::standard(*f, size, ink),
        Face::Embedded(key) => FieldAppearance::resource(key.clone(), size, ink),
    };
    FieldEdit::new().with_appearance(appearance)
}
