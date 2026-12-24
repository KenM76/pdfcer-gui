//! The host `pdfcer-gui-bookmarks` runs its verbs through: the edit funnel.

use pdfcer_gui_base::subactions::BookmarkAction;
use pdfcer_gui_bookmarks::actions::Host;

use crate::app::state::OpenDoc;

/// Every pointer the bookmark verbs need.
const HOST: Host = Host {
    edit: super::funnel::funnel(),
};

/// Apply one bookmark verb: `Action::Bookmark`.
pub(super) fn apply(doc: &mut OpenDoc, action: BookmarkAction) {
    pdfcer_gui_bookmarks::actions::apply(HOST, doc, action);
}
