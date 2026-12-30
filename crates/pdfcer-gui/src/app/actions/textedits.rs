//! The text-commit verbs' wiring: what the application lends
//! `pdfcer_gui_textedit::actions`.

use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::EditError;
use pdfcer_gui_textedit::actions::Host;

pub(super) const HOST: Host = Host {
    worded: super::funnel::funnel(),
    text: super::funnel::funnel(),
    add: super::funnel::funnel(),
    block: super::funnel::funnel(),
    edit_text_refused: pdfcer_gui_statusbar::decline::record_edit_text_refusal,
    encryption_refused,
    draw_layer: super::drawlayer::for_add,
};

/// Whether the engine refused because the document is encrypted, recording
/// the session's cause when it did.
fn encryption_refused(session: &EditSession, error: &EditError) -> bool {
    let encrypted = crate::app::unlock::Refusal::encrypted(error);
    if encrypted && let Some(cause) = session.output().encryption_refusal_cause() {
        crate::app::unlock::record_cause(cause);
    }
    encrypted
}
