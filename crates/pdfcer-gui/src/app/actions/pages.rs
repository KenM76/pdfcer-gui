//! # `app::actions::pages` — the application's side of the page verbs
//!
//! The verbs live in `pdfcer_gui_pages::actions`, reached through a
//! [`PageDoc`] over the open document. This module supplies the [`HOST`] that
//! handle carries: the edit funnel, the Extract body and the same-file test.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/actions.md`.

use crate::app::state::OpenDoc;
pub use pdfcer_gui_pages::actions::{
    Host, PageAction, PageDoc, PagePolicy, Refused, delete, resync, trace_labels,
};

/// What every page verb runs against.
pub(crate) const HOST: Host = Host {
    edit: super::funnel::host_edit,
    extract: super::extract::extract,
    same_file: crate::app::files::same_file,
};

/// The open document as a page verb sees it.
pub(crate) fn page_doc(doc: &mut OpenDoc) -> PageDoc<'_> {
    PageDoc::new(doc, HOST)
}

/// Apply one page verb; the Pages panel's picks follow the edit.
pub(super) fn apply(
    doc: &mut OpenDoc,
    panels: &mut crate::panels::PanelsState,
    action: PageAction,
    policy: PagePolicy,
) {
    let selection = &mut panels.pages_mut().selection;
    pdfcer_gui_pages::actions::apply(&mut page_doc(doc), selection, action, policy);
}

impl crate::app::unlock::Refusal for Refused {
    fn encrypted(&self) -> bool {
        match self {
            Self::Engine(error) => crate::app::unlock::Refusal::encrypted(error),
            Self::Worded(_) => false,
        }
    }
}
