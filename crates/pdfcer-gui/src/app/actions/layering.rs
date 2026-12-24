//! The host `pdfcer-gui-layers` runs its verbs through: the edit funnel.

use pdfcer_gui_base::layeraction::LayerAction;
use pdfcer_gui_layers::actions::Host;

use crate::app::state::OpenDoc;

/// Every pointer the layer verbs need.
const HOST: Host = Host {
    edit: super::funnel::funnel(),
};

/// Apply one layer act: `Action::Layer`.
pub(super) fn apply(doc: &mut OpenDoc, action: LayerAction) {
    pdfcer_gui_layers::actions::apply(HOST, doc, action);
}
