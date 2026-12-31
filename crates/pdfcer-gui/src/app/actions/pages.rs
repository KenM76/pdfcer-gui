//! # `app::actions::pages` — the application's side of the page verbs
//!
//! The verbs live in `pdfcer_gui_pagedialogs::actions`, reached through a
//! [`PageDoc`] over the open document. This module supplies the [`HOST`] that
//! handle carries: the edit funnel, the save picker Extract asks through, the
//! same-file test and the pickers the page dialogs ask through.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/actions.md`.

use crate::app::state::OpenDoc;
use pdfcer_gui_base::subactions::PageAction;
use pdfcer_gui_pagedialogs::actions::{Host, PageDoc, PagePolicy, Pick, Refused, SavePick};

/// What every page verb runs against.
pub(crate) const HOST: Host = Host {
    funnel: super::funnel::funnel(),
    pick_save_path,
    same_file: crate::app::files::same_file,
    answered,
    pick,
};

fn pick_save_path(suggested: &std::path::Path, title: &str) -> SavePick {
    use crate::app::files::{self, Picked};
    match files::pick_save_path(suggested, title) {
        Picked::Path(path) => SavePick::Path(path),
        Picked::Cancelled => SavePick::Cancelled,
        Picked::Unavailable => SavePick::NoPicker,
    }
}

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
    panels: &mut pdfcer_gui_panels::PanelsState,
    action: PageAction,
    policy: PagePolicy,
) {
    let selection = &mut panels.pages_mut().selection;
    pdfcer_gui_pagedialogs::actions::apply(&mut page_doc(doc), selection, action, policy);
}

impl crate::app::unlock::Refusal for Refused {
    fn encrypted(&self) -> bool {
        match self {
            Self::Engine(error) => crate::app::unlock::Refusal::encrypted(error),
            Self::Worded(_) => false,
        }
    }
}

/// `Action::InsertPagesFromOpenDocument`, run against the application's open
/// documents.
pub(super) fn from_open_document(
    app: &mut crate::app::PdfcerApp,
    source_slot: usize,
    pages: &[usize],
    position: pdfcer_pageops::InsertPosition,
    take: bool,
) {
    let policy = PagePolicy {
        separations: app.settings.separations,
        labels: app.prefs.page_labels,
    };
    let docs = pdfcer_gui_pagedialogs::actions::crossdoc::OpenDocs {
        active_slot: app.active_slot,
        parked: &mut app.parked,
        status: &mut app.status,
    };
    pdfcer_gui_pagedialogs::actions::crossdoc::insert_from_open_document(
        docs,
        HOST,
        policy,
        source_slot,
        pages,
        position,
        take,
    );
}
