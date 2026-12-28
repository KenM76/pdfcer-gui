//! # `links` — applying `LinkAction`
//!
//! Each arm is one `EditSession` link verb through the vector-edit funnel:
//! one undo entry, a trace a driven check reads, and the verb's disclosures
//! on the status line.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/links.md`.

use pdfcer_core::edit::{LinkBorder, LinkTarget};
use pdfcer_edit_error::EditError;
use pdfcer_gui_base::linkaction::LinkAction;
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Rect;

use crate::text::linkedit as t;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

/// Apply one link verb.
pub fn apply(funnel: Funnel<Worded>, doc: &mut OpenDoc, action: LinkAction) {
    match action {
        LinkAction::Add {
            page,
            rect,
            target,
            border,
        } => add(funnel, doc, page, rect, &target, border.as_ref()),
        LinkAction::SetTarget { id, target } => set_target(funnel, doc, id, &target),
        LinkAction::SetBorder { id, border } => set_border(funnel, doc, id, border.as_ref()),
    }
}

fn add(
    funnel: Funnel<Worded>,
    doc: &mut OpenDoc,
    page: usize,
    rect: Rect,
    target: &LinkTarget,
    border: Option<&LinkBorder>,
) {
    funnel.run(doc, "add-link", page, 1, |session| {
        session
            .links_mut()
            .add_link(page, rect, target, border)
            .map(|id| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "add-link-applied page={page} id={} target={} border={}",
                        id.num,
                        target_word(target),
                        border.is_some()
                    )
                });
                vec![t::added(page + 1)]
            })
            .map_err(Worded)
    });
}

fn set_target(funnel: Funnel<Worded>, doc: &mut OpenDoc, id: ObjId, target: &LinkTarget) {
    funnel.run(doc, "set-link-target", 0, 1, |session| {
        session
            .links_mut()
            .set_link_target(id, target)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "set-link-target-applied id={} target={} replaced={}",
                        id.num,
                        target_word(target),
                        change.replaced_action.as_deref().unwrap_or("none")
                    )
                });
                let mut notes = vec![t::retargeted().to_owned()];
                notes.extend(change.replaced_action.as_deref().map(t::replaced_action));
                notes
            })
            .map_err(Worded)
    });
}

fn set_border(funnel: Funnel<Worded>, doc: &mut OpenDoc, id: ObjId, border: Option<&LinkBorder>) {
    funnel.run(doc, "set-link-border", 0, 1, |session| {
        session
            .links_mut().set_link_border(id, border)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "set-link-border-applied id={} visible={} width={} colour={} appearance_replaced={}",
                        id.num,
                        border.is_some(),
                        border.map_or(0.0, |b| b.width),
                        border.map_or_else(
                            || "none".to_owned(),
                            |b| pdfcer_gui_base::colourpick::trace_key(b.color)
                        ),
                        change.appearance_replaced
                    )
                });
                let mut notes = vec![t::bordered(border.is_some()).to_owned()];
                if change.appearance_replaced {
                    notes.push(t::appearance_replaced().to_owned());
                }
                notes
            })
            .map_err(Worded)
    });
}

/// The target's kind, for the trace.
fn target_word(target: &LinkTarget) -> String {
    match target {
        LinkTarget::Page { page_index, .. } => format!("page:{page_index}"),
        LinkTarget::Named(key) => format!("named:{}", String::from_utf8_lossy(key)),
        LinkTarget::Uri(uri) => format!("uri:{uri}"),
        _ => "other".to_owned(),
    }
}

/// An engine refusal, worded where the engine's sentence names a key.
pub struct Worded(pub EditError);

impl std::fmt::Display for Worded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            EditError::NamedDestinationNotFound { name } => f.write_str(&t::name_not_found(name)),
            EditError::LinkUriInvalid { reason } => f.write_str(&t::uri_invalid(reason)),
            EditError::LinkBorderWidthInvalid { .. } => f.write_str(t::width_invalid()),
            EditError::EmptyGeometry => f.write_str(t::no_area()),
            other => other.fmt(f),
        }
    }
}
