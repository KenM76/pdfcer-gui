//! The redaction verbs' wiring: what the application lends
//! `pdfcer_gui_redact::actions`.

use pdfcer_gui_redact::actions::Host;

pub(super) const HOST: Host = Host {
    edit: super::funnel::funnel(),
    worded: super::funnel::funnel(),
    delete: super::vector::apply,
};
