//! # `foldeach` — one engine verb per item, folded into one undo step
//!
//! The engine moves, deletes and pastes most selectable kinds one per
//! command, so a gesture over several runs the verb per item and then
//! `coalesce_last` over what it pushed. This is that recipe, written once:
//! [`each`] runs the verb and keeps its disclosures, and [`fold_each`] runs
//! the caller's undo-depth check, then [`each`], then the fold. The check is
//! the caller's because refusing it records a decline, which the application
//! owns (`pdfcer-gui`'s `app::actions::foldeach::within_undo_depth`).
//!
//! What was applied before a refusal stays applied and is still folded: the
//! only public way to take a command back is `EditSession::undo`, which leaves
//! it on the Redo stack, where Redo would re-apply a partial edit the operator
//! never saw. The caller words the partial result and an unfolded run.

use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_session::kind::CommandKind;

/// What [`each`] does at an item the engine refuses.
#[derive(Clone, Copy)]
pub enum OnRefusal {
    /// Stop: no item after it is tried.
    Stop,
    /// Try the rest.
    Continue,
}

/// What one run managed.
pub struct Run<E> {
    /// Engine commands pushed: one per item applied.
    pub pushed: usize,
    /// The verbs' disclosures, each sentence once, in the order first said.
    pub told: Vec<String>,
    /// The first refusal.
    pub failure: Option<E>,
}

/// [`Run`] plus whether its commands became one undo entry.
pub struct Folded<E> {
    pub run: Run<E>,
    pub folded: bool,
}

/// Runs `step` per item. `step` returns `Ok(None)` when it pushed nothing for
/// that item (a cascade already took it), and the item's disclosures when it
/// pushed one command.
pub fn each<T, E>(
    session: &mut EditSession,
    items: impl IntoIterator<Item = T>,
    on_refusal: OnRefusal,
    mut step: impl FnMut(&mut EditSession, T) -> Result<Option<Vec<String>>, E>,
) -> Run<E> {
    let mut run = Run {
        pushed: 0,
        told: Vec::new(),
        failure: None,
    };
    for item in items {
        match step(session, item) {
            Ok(None) => {}
            Ok(Some(lines)) => {
                run.pushed += 1;
                for line in lines {
                    if !run.told.contains(&line) {
                        run.told.push(line);
                    }
                }
            }
            Err(e) => {
                run.failure.get_or_insert(e);
                if matches!(on_refusal, OnRefusal::Stop) {
                    break;
                }
            }
        }
    }
    run
}

/// `within_undo_depth` over the item count, [`each`], then one
/// `coalesce_last` labelled `kind` over every command pushed.
pub fn fold_each<T, E>(
    session: &mut EditSession,
    items: impl ExactSizeIterator<Item = T>,
    kind: CommandKind,
    on_refusal: OnRefusal,
    within_undo_depth: impl FnOnce(usize) -> Result<(), EditError>,
    step: impl FnMut(&mut EditSession, T) -> Result<Option<Vec<String>>, E>,
) -> Result<Folded<E>, EditError> {
    within_undo_depth(items.len())?;
    let run = each(session, items, on_refusal, step);
    let folded = session.history_mut().coalesce_last(run.pushed, kind);
    Ok(Folded { run, folded })
}
