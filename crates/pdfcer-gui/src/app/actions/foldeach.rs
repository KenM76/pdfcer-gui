//! # `app::actions::foldeach` — the application's half of the fold recipe
//!
//! The recipe itself is `pdfcer_gui_foundation::foldeach`. This half names the
//! application: [`within_undo_depth`] records a decline, and [`fold_or_say`]
//! words an unfolded run; the edit funnel hands both to every crate.

use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_session::{apply::MAX_UNDO_DEPTH, kind::CommandKind};

/// Refuses a gesture of `commands` engine commands that the undo stack
/// cannot hold, so cannot fold, and puts the reason on the status line.
pub(crate) fn within_undo_depth(commands: usize) -> Result<(), EditError> {
    if commands > MAX_UNDO_DEPTH {
        pdfcer_gui_statusbar::decline::record_too_many_for_one_undo(commands, MAX_UNDO_DEPTH);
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
    if !session.history_mut().coalesce_last(pieces, kind) {
        said.push(crate::text::arrange::line_takes_several_undo_presses(
            pieces,
        ));
    }
}
