//! # `app::actions::pages` — the application's side of the page verbs
//!
//! The verbs live in `pdfcer_gui_pages::actions`, reached through a
//! [`PageDoc`] over the open document. This module supplies the [`HOST`] that
//! handle carries: the edit funnel, the Extract body, the same-file test and
//! the pickers the page dialogs ask through.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/actions.md`.

use crate::app::state::OpenDoc;
pub use pdfcer_gui_pages::actions::{
    Host, PageAction, PageDoc, PagePolicy, Pick, Refused, delete, resync, trace_labels,
};

/// What every page verb runs against.
pub(crate) const HOST: Host = Host {
    edit: super::funnel::host_edit,
    extract: super::extract::extract,
    same_file: crate::app::files::same_file,
    answered,
    pick,
};

fn answered(pick: Pick) -> bool {
    use crate::app::files::{DIAG_BATES_FOLDER, DIAG_BATES_SOURCES, DIAG_SPLIT_FOLDER_PATH};
    crate::app::files::answered(match pick {
        Pick::SplitFolder => DIAG_SPLIT_FOLDER_PATH,
        Pick::BatesSources => DIAG_BATES_SOURCES,
        Pick::BatesFolder => DIAG_BATES_FOLDER,
    })
}

fn pick(pick: Pick) -> Vec<std::path::PathBuf> {
    use crate::app::files::{self, Picked};
    let folder = match pick {
        Pick::BatesSources => return files::pick_bates_sources(),
        Pick::SplitFolder => files::pick_split_folder(),
        Pick::BatesFolder => files::pick_bates_folder(),
    };
    match folder {
        Picked::Path(path) => vec![path],
        _ => Vec::new(),
    }
}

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
