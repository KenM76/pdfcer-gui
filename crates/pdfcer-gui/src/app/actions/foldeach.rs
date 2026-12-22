//! # `app::actions::foldeach` — the application's half of the fold recipe
//!
//! The recipe itself is `pdfcer_gui_foundation::foldeach`, re-exported here.
//! This half names the application: [`within_undo_depth`] records a decline,
//! and [`fold_or_say`] words an unfolded run.

use pdfcer_core::edit::{CommandKind, EditError, EditSession, MAX_UNDO_DEPTH};

pub(super) use pdfcer_gui_foundation::foldeach::{Folded, OnRefusal, Run, each};

/// Refuses a gesture of `commands` engine commands that the undo stack
/// cannot hold, so cannot fold, and puts the reason on the status line.
pub(crate) fn within_undo_depth(commands: usize) -> Result<(), EditError> {
    if commands > MAX_UNDO_DEPTH {
        crate::app::status::decline::record_too_many_for_one_undo(commands, MAX_UNDO_DEPTH);
        return Err(EditError::SelectionTooLargeForOneUndo {
            targets: commands,
            limit: MAX_UNDO_DEPTH,
        });
    }
    Ok(())
}

/// Folds a gesture's `pieces` commands into one undo entry, keeping each of
/// `said`'s sentences once, and says so when the fold does not happen.
pub(super) fn fold_or_say(
    session: &mut EditSession,
    pieces: usize,
    kind: CommandKind,
    said: &mut Vec<String>,
) {
    let mut seen: Vec<String> = Vec::new();
    for sentence in said.drain(..) {
        if !seen.contains(&sentence) {
            seen.push(sentence);
        }
    }
    *said = seen;
    if !session.coalesce_last(pieces, kind) {
        said.push(crate::text::arrange::line_takes_several_undo_presses(
            pieces,
        ));
    }
}

/// [`within_undo_depth`] over the items, [`each`], then one `coalesce_last`
/// labelled `kind` over every command pushed.
pub(super) fn fold_each<T, E>(
    session: &mut EditSession,
    items: impl ExactSizeIterator<Item = T>,
    kind: CommandKind,
    on_refusal: OnRefusal,
    step: impl FnMut(&mut EditSession, T) -> Result<Option<Vec<String>>, E>,
) -> Result<Folded<E>, EditError> {
    pdfcer_gui_foundation::foldeach::fold_each(
        session,
        items,
        kind,
        on_refusal,
        within_undo_depth,
        step,
    )
}
