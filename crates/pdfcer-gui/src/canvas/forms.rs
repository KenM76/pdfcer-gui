//! # `canvas::forms` — filling a form **where it is drawn**
//!
//! The field model, the focus, the editors and the per-frame layer are
//! `pdfcer_gui_forms::canvas`, re-exported here. This module is the wiring:
//! it reads the armed tool into the layer's gates, hands it this frame's
//! pages, and names the canvas painters the layer draws with ([`HOST`]).
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/canvas.md`.

pub use pdfcer_gui_forms::canvas::layer::{band_select, looks, right_click_hits_a_field};
pub use pdfcer_gui_forms::canvas::{
    Reveal, advance, boxes, click_at, editor, escape_spent, live_draft, placed, ring_takes_space,
    set_reveal, settle,
};

use egui::Ui;
use pdfcer_gui_forms::canvas::layer;

use crate::canvas::strip::{DrawnPage, PageView};
use crate::canvas::tool::CanvasTool;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// What the frame lets [`overlay`] do.
#[derive(Clone, Copy)]
pub(super) struct Gates {
    /// The armed tool.
    pub tool: CanvasTool,
    /// The mode edits content (Edit): a click selects a field rather than
    /// filling it.
    pub authoring: bool,
    /// The pick filter's Form fields row is on.
    pub fields: bool,
}

/// The canvas painters the form layer draws with.
pub(crate) const HOST: layer::Host = layer::Host {
    draw_grips: crate::canvas::overlay::draw_grips,
    shade: crate::canvas::overlay::draw_field_shade,
    target: crate::canvas::overlay::draw_field_target,
    spotlight: crate::canvas::overlay::draw_field_spotlight,
    selection_region: crate::canvas::overlay::SELECTION_OUTLINE_REGION,
};

/// **The one entry point.** Run the form layer over the pages this frame
/// drew.
pub(super) fn overlay(
    ui: &mut Ui,
    doc: &OpenDoc,
    pages: &[PageView],
    drawn: &[DrawnPage],
    gates: Gates,
    actions: &mut Vec<Action>,
) {
    let views: Vec<_> = pages
        .iter()
        .map(|v| layer::PageView {
            page: v.page,
            map: v.map,
        })
        .collect();
    let sensed: Vec<_> = drawn
        .iter()
        .map(|d| layer::DrawnPage {
            page: d.page,
            response: &d.response,
        })
        .collect();
    let frame = layer::Frame {
        pages: &views,
        drawn: &sensed,
    };
    let gates = layer::Gates {
        authoring: gates.authoring,
        fields: gates.fields,
        typing: types_into_fields(gates.tool),
        offered: offer(doc, gates.tool),
    };
    layer::overlay(ui, doc, frame, gates, HOST, actions);
}

/// Whether this frame offers form filling at all — the two document-wide
/// gates, asked once.
pub(crate) fn offer(doc: &OpenDoc, tool: CanvasTool) -> bool {
    offered_in(tool) && doc.annotations_visible() && doc.session.forms().fill_refusal().is_none()
}

/// Whether the canvas draws signature tags this frame — the signing strip's
/// condition, so the strip never counts boxes the page will not let you click.
pub(crate) fn offers_signing(doc: &OpenDoc, tool: CanvasTool) -> bool {
    offer(doc, tool)
}

/// Whether this tool offers form filling at all.
#[must_use]
pub fn offered_in(tool: CanvasTool) -> bool {
    matches!(tool, CanvasTool::Select) || types_into_fields(tool)
}

/// Whether this tool is a text tool, whose click on a field fills it even
/// where the Select tool would select the field for authoring.
#[must_use]
pub fn types_into_fields(tool: CanvasTool) -> bool {
    matches!(
        tool,
        CanvasTool::Text | CanvasTool::TextEdit(pdfcer_gui_textedit::TextEditKind::Edit)
    )
}

/// See `canvas/forms/tool_tests.rs` — a separate file under **R2**.
#[cfg(test)]
mod tool_tests;
