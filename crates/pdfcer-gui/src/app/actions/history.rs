//! # `app::actions::history` — stepping the command log, in both directions
//!
//! `Direction`, its four per-direction answers, and [`history_step`] — a
//! separate file from [`super::apply`] under **R2**'s 1,500-line ceiling.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/actions/history.md`.

use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;

use super::apply::vector_edit;

use crate::app::state::OpenDoc;

/// Which end of the command log a step moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    /// Take back the most recent command — `edit.undo`, `Ctrl+Z`.
    Undo,
    /// Re-apply the most recently undone one — `edit.redo`, `Ctrl+Y` /
    /// `Ctrl+Shift+Z`.
    Redo,
}

impl Direction {
    /// What a step **would** move, without moving it.
    fn peek(self, session: &EditSession) -> Option<pdfcer_session::kind::CommandKind> {
        match self {
            Self::Undo => session.revision().undo_kind(),
            Self::Redo => session.revision().redo_kind(),
        }
    }

    /// Move the log by one command.
    fn step(self, session: &mut EditSession) -> Option<pdfcer_session::kind::CommandKind> {
        match self {
            Self::Undo => session.history_mut().undo(),
            Self::Redo => session.history_mut().redo(),
        }
    }

    /// The trace event naming the request: `undo` / `redo`.
    fn event(self) -> &'static str {
        match self {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::Undo => "undo",
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::Redo => "redo",
        }
    }

    /// [`vector_edit`]'s label — the event naming what the engine did.
    fn applied(self) -> &'static str {
        match self {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::Undo => "undo-applied",
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::Redo => "redo-applied",
        }
    }

    /// The worded decline for an empty stack.
    fn declined(self) -> crate::app::status::decline::Declined {
        use crate::app::status::decline::Declined;
        match self {
            Self::Undo => Declined::NothingToUndo,
            Self::Redo => Declined::NothingToRedo,
        }
    }
}

/// **Move the command log by one, as the document change it is.**
pub(super) fn history_step(doc: &mut OpenDoc, direction: Direction) {
    let event = direction.event();
    let Some(kind) = direction.peek(&doc.session) else {
        // Unreachable from a control and reachable from a chord. See
        // `Declined::NothingToUndo`: the QAT button is greyed by
        // `undo.available`, and `Ctrl+Z` is offered in every mode because the
        // command is on no tab, so this is the keyboard's path and it is the
        // commonest keystroke in editing. It is both traced and worded — the
        // trace for whoever reads a run from a machine they cannot see, the
        // sentence for the operator who is looking at the page rather than at
        // an 18 pt icon.
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("{event}-declined reason=empty-stack")
        });
        crate::app::status::decline::record_history_empty(direction.declined());
        return;
    };
    // Before the mutation, so the depth is the one the operator is acting on
    // and the kind is the one they asked to move. Both come from `peek`, which
    // reads the same slot `step` is about to pop.
    let depth = doc.session.history().undo_depth();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("{event} kind={kind:?} undo_depth={depth}")
    });

    let page = doc.view.page_index;
    vector_edit(doc, direction.applied(), page, 1, |session| {
        // `peek` answered `Some` against this same session and nothing has run
        // between then and here but `Arc::get_mut`, so `None` is unreachable.
        // It is dropped rather than unwrapped because a panic in the apply
        // phase loses the operator's document, and because the honest report of
        // a step that moved nothing is the one `vector_edit` already makes: an
        // epoch bump and an empty disclosure list.
        let _ = direction.step(session);
        // The turbofish is the price of `vector_edit`'s generic error type, and
        // it is paid here alone: this is the one caller whose closure never
        // fails, so it is the one place `E` is unconstrained. Named as the
        // engine's own error rather than as `Infallible`, because that is the
        // type every *other* verb reaching this function reports and a reader
        // comparing the arms should not have to notice a second one.
        Ok::<_, EditError>(Vec::new())
    });
    // A restack renumbers the objects it passed, and an inserted node the
    // nodes after it, so after the undo or redo the selection's indices name
    // other objects or nodes.
    if matches!(
        kind,
        pdfcer_session::kind::CommandKind::RestackObjects
            | pdfcer_session::kind::CommandKind::InsertNode
            | pdfcer_session::kind::CommandKind::GroupObjects
            | pdfcer_session::kind::CommandKind::UngroupForm
    ) {
        doc.selection.clear();
    }
}

/// Name the next undo and redo step in the Undo and Redo buttons' hover text,
/// or give them their standing text when there is no step, no wording for
/// it, or a text draft owns the two commands.
pub(crate) fn label_buttons(
    commands: &mut egui_shell::commands::CommandRegistry,
    session: Option<&EditSession>,
    composing: bool,
) {
    use pdfcer_gui_base::text::undosteps;
    use pdfcer_gui_textedit::text::commands as t;
    let session = session.filter(|_| !composing);
    let undo = session
        .and_then(|s| s.revision().undo_kind())
        .and_then(undosteps::undo_tip)
        .unwrap_or_else(|| t::edit_undo().tooltip.to_owned());
    let redo = session
        .and_then(|s| s.revision().redo_kind())
        .and_then(undosteps::redo_tip)
        .unwrap_or_else(|| t::edit_redo().tooltip.to_owned());
    // ui-text-exempt: registered command ids, never displayed.
    let changed = commands.set_tooltip("edit.undo", Some(undo.clone()))
        | commands.set_tooltip("edit.redo", Some(redo.clone())); // ui-text-exempt: a command id
    if changed {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("history-tips undo=\"{undo}\" redo=\"{redo}\"")
        });
    }
}
