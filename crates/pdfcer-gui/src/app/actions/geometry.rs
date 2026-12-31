//! The host `pdfcer-gui-objectverbs` runs its page-geometry verbs through: the
//! edit funnel, plus the canvas, align-panel, layer and signing pieces that
//! live in the app.

use pdfcer_gui_objectverbs::actions::Host;

/// Every pointer the page-geometry verbs need.
pub(super) const HOST: Host = Host {
    edit: super::funnel::funnel(),
    optimize: super::funnel::funnel(),
    format: super::funnel::funnel(),
    erased: pdfcer_gui_canvas::shapes::erased,
    draw_layer: super::drawlayer::for_add,
    signed_note: pdfcer_gui_annots::signed_note,
};
