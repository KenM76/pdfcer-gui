//! # `spacingband` — the Format tab's line-spacing chooser
//!
//! The shared chooser (`pdfcer_gui_textprops::spacing`) over the paragraphs a
//! press acts on: those of an open edit, a sweep or a selected text object.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-bands/spacingband.md`.

use egui::Ui;
use egui_shell::commands::{CommandRegistry, ConditionSet, HandlerToken};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_textedit::{operand, paragraph};
use pdfcer_gui_textprops::selected::TextStyleDraft;
use pdfcer_gui_textprops::spacing::{self, Showing};

/// The chooser's width, in points: a preset's name and its distance.
const WIDTH: f32 = 96.0;

/// The chooser's region, and the prefix of its popup's rows.
// ui-text-exempt: trace region name, never displayed
const REGION: &str = "ribbon.linespacing";

/// Draw the chooser; the handler token comes back on the frame a choice is
/// made, and the choice is parked for the command.
pub(crate) fn draw(
    ui: &mut Ui,
    registry: &CommandRegistry,
    conditions: &ConditionSet,
    doc: Option<&OpenDoc>,
    draft: &mut TextStyleDraft,
) -> Option<HandlerToken> {
    let command = registry.get(spacing::COMMAND)?;
    let enabled = command.is_enabled(conditions);
    // Only a live control reads the page: see `fontband::draw`.
    let showing = doc
        .filter(|_| enabled)
        .and_then(|doc| showing(ui.ctx(), doc, draft));
    crate::fontband::report_enablement(spacing::COMMAND, enabled, matches!(showing, Some(Ok(_))));

    let mut chosen = None;
    let response = match showing {
        Some(Ok(showing)) => {
            ui.scope(|ui| {
                chosen = spacing::chooser(ui, "ribbon-line-spacing", showing, WIDTH, REGION); // ui-text-exempt: an egui id salt, never displayed
            })
            .response
        }
        Some(Err(_)) | None => ui.add_enabled(
            false,
            egui::Button::new(pdfcer_gui_textprops::text::spacing::label()),
        ),
    };
    pdfcer_gui_base::diag::ui_rect(
        &egui_shell::ribbon::report::band_item(spacing::COMMAND),
        response.rect,
    );
    match (showing, command.tooltip.as_ref()) {
        (Some(Err(why)), _) => {
            response.on_disabled_hover_text(why);
        }
        (Some(Ok(_)), Some(tip)) => {
            response.on_hover_text(tip);
        }
        (None, Some(tip)) => {
            response.on_disabled_hover_text(tip);
        }
        (_, None) => {}
    }
    paragraph::park(ui.ctx(), chosen?);
    Some(command.handler)
}

/// What the chooser shows for the text a press acts on, or why it has nothing
/// to show; `None` when no text is meant.
fn showing(
    ctx: &egui::Context,
    doc: &OpenDoc,
    draft: &mut TextStyleDraft,
) -> Option<Result<Showing, &'static str>> {
    let operand = operand::caret(ctx).or_else(|| draft.operand(doc))?;
    let look = paragraph::current(ctx, doc, operand.page, &operand.runs);
    Some(look.as_ref().map_or(
        Err(pdfcer_gui_textprops::text::spacing::no_paragraph()),
        Showing::of,
    ))
}
