//! # `app::actions::signing` — the app's side of `pdfcer_gui_signdialog::verbs`
//!
//! The signing verbs live in `pdfcer-gui-signdialog`; this module supplies
//! the [`HOST`] they run against: the edit funnels, the draw layer, the
//! pickers, the same-file test and the RC4 save sentence.

use pdfcer_gui_signdialog::verbs::{DrawLayer, Host};

/// What every signing verb runs against.
pub(super) const HOST: Host = Host {
    edit: super::funnel::funnel(),
    add_text: super::funnel::funnel(),
    #[cfg(feature = "signing")]
    evidence: super::funnel::funnel(),
    draw_layer: |doc, label, options| super::drawlayer::onto(doc, label, options).ok(),
    layer_for_add: |doc, label| {
        super::drawlayer::for_add(doc, label).map(|layer| {
            layer.map(|l| DrawLayer {
                id: l.id,
                receipt: l.receipt,
            })
        })
    },
    window: crate::dialogs::signhost::HOST,
    #[cfg(feature = "signing")]
    pick_evidence: crate::app::files::pick_validation_evidence,
    #[cfg(feature = "timestamp")]
    same_file: crate::app::files::same_file,
    #[cfg(feature = "signing")]
    after_save: pdfcer_gui_privacy::rc4::after_save,
};
