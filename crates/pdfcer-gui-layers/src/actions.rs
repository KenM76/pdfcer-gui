//! # `pdfcer_gui_layers::actions` — `Action::Layer`: create, change, delete, merge and flatten layers, and arrange the list
//!
//! Contract: each [`LayerAction`] is one `EditSession` verb through the edit
//! funnel, so it is one undo entry and its sentence reaches the status bar.
//! A verb that reports `changed: false` wrote nothing and is still `Ok`; the
//! refusals the operator can act on are worded by
//! [`pdfcer_gui_base::text::panels::layeredit::LayerRefusal`]. Every edit and refusal
//! goes through the app's funnel, handed in as a [`Host`].

use pdfcer_attach::layer_edit::{
    HiddenLayerPolicy, LayerContentPolicy, LayerEdit, LayerEditOutcome, LayerFlattenOutcome,
    LayerMergeOutcome,
};
use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_gui_base::layeraction::{LayerAction, OrderAction};
use pdfcer_model::object::ObjId;

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

use crate::text::panels::layeredit as t;
use pdfcer_gui_base::text::panels::layeredit::LayerRefusal;

pub mod layerassign;
mod layerorder;

/// What the layer verbs need from the app.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel every verb runs through, and where a refusal is told.
    pub edit: Funnel<EditError>,
}

/// Apply one layer act.
pub fn apply(host: Host, doc: &mut OpenDoc, action: LayerAction) {
    if let LayerAction::DrawOn { layer } = action {
        doc.draw_layer = layer;
        crate::diag::trace(|| format!("layer-draw-on layer={layer:?}")); // ui-text-exempt: diagnostic trace, never displayed
        return;
    }
    if let LayerAction::Assign { layer } = action {
        layerassign::apply(host, doc, layer);
        return;
    }
    if let LayerAction::Order(OrderAction::Move(m)) = &action
        && !layerorder::worth_moving(host, doc, m)
    {
        return;
    }
    let label = action.label();
    host.edit.run(doc, label, 0, 1, |session| {
        run(session, action).inspect_err(|e| word_refusal(host, e))
    });
}

fn run(session: &mut EditSession, action: LayerAction) -> Result<Vec<String>, EditError> {
    match action {
        LayerAction::Add { name } => {
            let id = session.layers_mut().add_layer(&name, &LayerEdit::new())?;
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("layer-added id={}_{} name={name:?}", id.num, id.generation)
            });
            Ok(vec![t::added(&name)])
        }
        LayerAction::Edit { layer, edit } => {
            let out: LayerEditOutcome = session.layers_mut().set_layer_properties(layer, &edit)?;
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "layer-edited id={}_{} changed={} view-differs={}",
                    layer.num, layer.generation, out.changed, out.view_differs
                )
            });
            Ok(said_of_edit(&out))
        }
        LayerAction::Delete { layer, policy } => {
            let name = name_of(session, layer);
            let out = session.layers_mut().delete_layer(layer, policy)?;
            let removed = policy == LayerContentPolicy::RemoveContent;
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "layer-deleted id={}_{} changed={} removed={removed} sections={} annotations={}",
                    layer.num, layer.generation, out.changed, out.sections, out.annotations
                )
            });
            Ok(vec![t::deleted(&name, removed, &out)])
        }
        LayerAction::Merge { target, merged } => {
            let names: Vec<String> = merged.iter().map(|&l| name_of(session, l)).collect();
            let into = name_of(session, target);
            let out: LayerMergeOutcome = session.layers_mut().merge_layers(target, &merged)?;
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "layer-merged into={}_{} changed={} layers={} bindings={} annotations={} xobjects={} memberships={}",
                    target.num,
                    target.generation,
                    out.changed,
                    out.layers,
                    out.bindings,
                    out.annotations,
                    out.xobjects,
                    out.memberships
                )
            });
            Ok(vec![t::merged(&names, &into, &out)])
        }
        LayerAction::Flatten { hidden } => {
            let out: LayerFlattenOutcome = session.layers_mut().flatten_layers(hidden)?;
            let removed = hidden == HiddenLayerPolicy::Remove;
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "layer-flattened changed={} removed={removed} layers={} hidden={} sections={} paints={}",
                    out.changed, out.layers, out.hidden_layers, out.sections, out.paints
                )
            });
            Ok(vec![t::flattened(&out)])
        }
        LayerAction::Order(op) => layerorder::run(session, op),
        // Applied by `layerassign`, which reads its operand from the document.
        LayerAction::Assign { .. } | LayerAction::DrawOn { .. } => Ok(Vec::new()),
    }
}

/// What the operator is told after a property edit.
fn said_of_edit(out: &LayerEditOutcome) -> Vec<String> {
    if out.view_differs {
        vec![t::view_differs().to_owned()]
    } else {
        Vec::new()
    }
}

/// The layer's display name, read before the delete takes it away.
fn name_of(session: &EditSession, layer: ObjId) -> String {
    pdfcer_core::layers::read_layers(&session.view())
        .layers
        .into_iter()
        .find(|l| l.id == layer)
        .map(|l| l.name)
        .unwrap_or_default()
}

/// Word the refusals the operator can act on; the rest keep the funnel's
/// generic sentence and the engine's words on the trace.
fn word_refusal(host: Host, error: &EditError) {
    if let Some(why) = refusal_of(error) {
        refuse(host, why);
    }
}

fn refusal_of(error: &EditError) -> Option<LayerRefusal> {
    Some(match error {
        EditError::EmptyLayerName => LayerRefusal::EmptyName,
        EditError::LayerNotFound { .. } => LayerRefusal::NotFound,
        EditError::LayerInMembership { .. } => LayerRefusal::InMembership,
        EditError::LayerHasWidget { .. } => LayerRefusal::HasWidget,
        EditError::LayerContentNotRewritable { .. } => LayerRefusal::ContentNotRewritable,
        EditError::HiddenLayersNeedPolicy { .. } => LayerRefusal::HiddenNeedChoice,
        EditError::LayerDataNotEditable { .. } => LayerRefusal::DataNotEditable,
        EditError::NotALayerFolder { .. } => LayerRefusal::NotAFolder,
        EditError::LayerOrderPathNotFound { .. } => LayerRefusal::OrderPathNotFound,
        EditError::LayerOrderInexpressible => LayerRefusal::OrderInexpressible,
        EditError::LayerOrderNotEditable { .. } => LayerRefusal::OrderNotEditable,
        _ => return None,
    })
}

/// Tell the status bar a layer verb wrote nothing, and why.
fn refuse(host: Host, why: LayerRefusal) {
    crate::diag::trace(|| format!("layer-refused why={why:?}")); // ui-text-exempt: diagnostic trace, never displayed
    (host.edit.decline)(Declined::Layer(why));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_data_an_edit_would_destroy_is_refused_in_words() {
        let why = refusal_of(&EditError::LayerDataNotEditable {
            entry: "/D",           // ui-text-exempt: a PDF key
            reason: "is a stream", // ui-text-exempt: test data
        });
        assert_eq!(why, Some(LayerRefusal::DataNotEditable));
        assert!(LayerRefusal::DataNotEditable.line().contains("nothing was"));
    }

    #[test]
    fn a_layer_is_not_added_over_a_configuration_stream() {
        // ui-text-exempt: a fixture's file name
        let mut doc =
            pdfcer_gui_base::opendoc::fixtures::open_local_fixture("layer-config-stream.pdf");
        let add = LayerAction::Add {
            name: "Welds".to_owned(), // ui-text-exempt: test data
        };
        let refused = run(
            std::sync::Arc::get_mut(&mut doc.session).expect("one holder"),
            add,
        )
        .expect_err("the edit is refused");
        assert_eq!(refusal_of(&refused), Some(LayerRefusal::DataNotEditable));
        assert!(!doc.session.history().can_undo());
    }

    #[test]
    fn a_visibility_change_a_viewer_overrides_is_disclosed() {
        let mut out = LayerEditOutcome {
            changed: true,
            view_differs: false,
        };
        assert!(said_of_edit(&out).is_empty());
        out.view_differs = true;
        assert_eq!(said_of_edit(&out), [t::view_differs()]);
    }
}
