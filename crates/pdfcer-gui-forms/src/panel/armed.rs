//! The grouping-node deletion the operator has armed in the Forms panel and
//! not yet confirmed. `pdfcer_gui_formdialogs::actions::groups` arms and performs it; the
//! panel's Groups section draws it.

use std::cell::RefCell;

use pdfcer_forms::verbs::FieldGroupDeletion;

/// A grouping-node deletion the operator has asked about and not yet confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Armed {
    /// The `OpenDoc::edit_epoch` this preview was taken against.
    ///
    /// See the module header's staleness table. A preview whose epoch is not
    /// the document's current one describes a form that has since changed and
    /// must not be drawn from.
    pub epoch: u64,
    /// What the engine says deleting it would remove.
    ///
    /// `nodes_removed` here is a **prediction** — core says so explicitly, and
    /// overwrites it with the truth in the returned report of the deletion
    /// itself. The pre-press sentence is allowed to be a prediction; the
    /// post-press one is not, and `pdfcer_gui_formdialogs::actions::groups::delete` builds it from the report.
    pub preview: FieldGroupDeletion,
}

thread_local! {
    /// The one armed preview, if any.
    static ARMED: RefCell<Option<Armed>> = const { RefCell::new(None) };
}

/// What the operator has armed, if it still describes the document on screen.
#[must_use]
pub fn armed(epoch: u64) -> Option<Armed> {
    ARMED.with_borrow(|slot| slot.as_ref().filter(|a| a.epoch == epoch).cloned())
}

/// Store, or clear, the armed preview.
pub fn set_armed(armed: Option<Armed>) {
    ARMED.with_borrow_mut(|slot| *slot = armed);
}
