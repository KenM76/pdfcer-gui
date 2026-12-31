//! # `markupband` — the Format ▸ Markup controls the ribbon cannot draw itself
//!
//! [`draw`] shows one control over the selected mark and parks what the
//! operator chose for the dispatcher; it never writes to the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-bands/markupband.md`.

mod controls;
mod current;

use egui::{Response, Ui};
use egui_shell::commands::{CommandRegistry, ConditionSet, HandlerToken};
use pdfcer_forms::annot_author::restyle::{MarkupStyle, StyleEdit};
use pdfcer_forms::annot_author::{Color, LineEnding};
use pdfcer_gui_base::annotselection::AnnotTarget;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::panels::properties as t;
use pdfcer_gui_chrome::ribbontabs;

use current::{Current, Operand, resolved};

/// The edit a control parked, and the mark it was showing.
type Parked = Option<(AnnotTarget, MarkupEdit)>;

/// One property of one mark, parked for the dispatcher.
#[derive(Debug, Clone, PartialEq)]
pub enum MarkupEdit {
    /// `/C` — the outline colour.
    Stroke(StyleEdit<Color>),
    /// `/IC` — the interior colour, or its removal (*no fill*).
    Interior(StyleEdit<Color>),
    /// `/BS` `/W` — the stroke width, in points. A bare `f64`: an absent width
    /// means the standard's 1.0, so there is nothing for a removal to do.
    Width(f64),
    /// `/CA` — the constant opacity, `0.0`–`1.0`.
    Opacity(StyleEdit<f64>),
    /// `/LE` — the pair of line endings, or the removal of the key.
    ///
    /// `Set((None, None))` states *no arrowheads*; `Clear` takes `/LE` out of
    /// the file. Both draw the same line.
    Endings(StyleEdit<(LineEnding, LineEnding)>),
    /// `/BS` `/S` + `/D` — the line style: `Set` dashes the border, `Clear`
    /// makes it solid.
    ///
    /// An edit to any other property leaves the mark's dash as it is, including
    /// one pdfcer did not author.
    Dash(StyleEdit<pdfcer_forms::annot_author::BorderDash>),
}

impl MarkupEdit {
    /// Turn the parked property into the partial override the engine takes.
    #[must_use]
    pub fn into_style(self) -> MarkupStyle {
        match self {
            Self::Stroke(edit) => MarkupStyle {
                stroke: Some(edit),
                ..MarkupStyle::default()
            },
            Self::Interior(edit) => MarkupStyle {
                interior: Some(edit),
                ..MarkupStyle::default()
            },
            Self::Width(width) => MarkupStyle {
                width: Some(width),
                ..MarkupStyle::default()
            },
            Self::Opacity(edit) => MarkupStyle {
                opacity: Some(edit),
                ..MarkupStyle::default()
            },
            Self::Dash(edit) => MarkupStyle {
                dash: Some(edit),
                ..MarkupStyle::default()
            },
            Self::Endings(edit) => MarkupStyle {
                endings: Some(edit),
                ..MarkupStyle::default()
            },
        }
    }
}

/// Draw one Format ▸ Markup custom item, or nothing.
///
/// `None` for a `kind` that is not this band's and for a command the registry
/// does not hold. The handler token comes back on the frame an edit is parked.
pub fn draw(
    ui: &mut Ui,
    kind: &str,
    registry: &CommandRegistry,
    conditions: &ConditionSet,
    doc: Option<&OpenDoc>,
    parked: &mut Option<(AnnotTarget, MarkupEdit)>,
) -> Option<HandlerToken> {
    let id = command_for(kind)?;
    let command = registry.get(id)?;

    // A greyed control is never asked for a value: showing one would be a claim
    // about a mark that is not selected.
    let operand = if command.is_enabled(conditions) {
        resolved(doc)
    } else {
        Operand::Absent
    };
    let live = matches!(operand, Operand::Ready(..));

    let mut invoked = false;
    let response = ui
        .add_enabled_ui(live, |ui| {
            let Operand::Ready(target, current) = &operand else {
                controls::placeholder(ui, kind);
                return;
            };
            invoked = control(ui, kind, *current, target, parked);
        })
        .response;

    pdfcer_gui_base::diag::ui_rect(&egui_shell::ribbon::report::band_item(id), response.rect);
    let locked = matches!(operand, Operand::Locked);
    hover(response, locked, live, command.tooltip.as_deref());

    invoked.then_some(command.handler)
}

/// Draw the live control for `kind`; whether it parked an edit.
fn control(
    ui: &mut Ui,
    kind: &str,
    current: Current,
    target: &AnnotTarget,
    parked: &mut Parked,
) -> bool {
    match kind {
        k if k == ribbontabs::MARKUP_STROKE => controls::stroke(ui, current, target, parked),
        k if k == ribbontabs::MARKUP_FILL => controls::fill(ui, current, target, parked),
        k if k == ribbontabs::MARKUP_WIDTH => controls::width(ui, current, target, parked),
        k if k == ribbontabs::MARKUP_OPACITY => controls::opacity(ui, current, target, parked),
        k if k == ribbontabs::MARKUP_DASH => controls::dash(ui, current, target, parked),
        k if k == ribbontabs::MARKUP_ENDINGS => controls::endings(ui, current, target, parked),
        // A kind added to `command_for` and forgotten here draws nothing,
        // rather than another property's control under its tooltip.
        _ => false,
    }
}

/// Say why the control is as it is: the lock's sentence for a locked mark, the
/// command's own tooltip for every other state.
fn hover(response: Response, locked: bool, live: bool, tooltip: Option<&str>) {
    if locked {
        response.on_disabled_hover_text(t::markup_locked());
    } else if let Some(tip) = tooltip {
        if live {
            response.on_hover_text(tip);
        } else {
            response.on_disabled_hover_text(tip);
        }
    }
}

/// The command each custom kind draws the control for; `None` when the kind is
/// not this band's.
#[must_use]
pub fn command_for(kind: &str) -> Option<&'static str> {
    match kind {
        // ui-text-exempt: command ids, never displayed.
        k if k == ribbontabs::MARKUP_STROKE => Some("format.colour"),
        k if k == ribbontabs::MARKUP_FILL => Some("format.fill"),
        k if k == ribbontabs::MARKUP_WIDTH => Some("format.line_width"),
        k if k == ribbontabs::MARKUP_OPACITY => Some("format.opacity"),
        k if k == ribbontabs::MARKUP_DASH => Some("format.line_style"),
        k if k == ribbontabs::MARKUP_ENDINGS => Some("format.arrowheads"),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
