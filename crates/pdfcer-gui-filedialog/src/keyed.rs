//! Picks answered on a later frame, by key.
//!
//! A caller names its pick with [`ask_as`] just before asking. Where the
//! picker cannot block (Android), the ask starts the picker and returns
//! nothing; the answer is kept under the key and the caller asks again:
//! - from code that runs every frame (a dialog's Browse button), by polling
//!   [`has_answer`] beside its click;
//! - from an action or command, by the frame re-running the token handed to
//!   [`replay_on_answer`] while it ran, which [`take_replays`] returns.
//!
//! The second ask finds the answer through [`take_answer`] and proceeds as if
//! the picker had blocked. One pick is outstanding at a time; [`cancel`]
//! abandons it and drops a late answer.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::Mutex;

/// A token the frame re-runs once the pick it started is answered.
pub type Replay = Box<dyn Any + Send>;

thread_local! {
    static NEXT_KEY: Cell<Option<&'static str>> = const { Cell::new(None) };
    static REPLAY: RefCell<Option<Replay>> = const { RefCell::new(None) };
}

struct Pending {
    id: u64,
    key: &'static str,
    replay: Option<Replay>,
}

#[derive(Default)]
struct State {
    next_id: u64,
    pending: Option<Pending>,
    ready: Vec<(&'static str, Vec<PathBuf>)>,
    replays: Vec<Replay>,
}

static STATE: Mutex<State> = Mutex::new(State {
    next_id: 0,
    pending: None,
    ready: Vec::new(),
    replays: Vec::new(),
});

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Names the next pick on this thread `key`.
pub fn ask_as(key: &'static str) {
    NEXT_KEY.with(|k| k.set(Some(key)));
}

/// While `token` is set, a pick started on this thread re-runs it when
/// answered. Set before running an action, cleared with `None` after.
pub fn replay_on_answer(token: Option<Replay>) {
    REPLAY.with(|r| *r.borrow_mut() = token);
}

/// Sets the replay token for its lifetime, restoring the one before on drop,
/// so a nested action or command names itself and the outer one survives.
pub struct Replaying(Option<Replay>);

impl Replaying {
    pub fn new(token: impl Any + Send) -> Self {
        Self(REPLAY.with(|r| r.borrow_mut().replace(Box::new(token))))
    }
}

impl Drop for Replaying {
    fn drop(&mut self) {
        let outer = self.0.take();
        REPLAY.with(|r| *r.borrow_mut() = outer);
    }
}

/// Takes the answer kept under `key`: the paths picked, never empty.
pub fn take_answer(key: &str) -> Option<Vec<PathBuf>> {
    let mut s = state();
    let at = s.ready.iter().position(|(k, _)| *k == key)?;
    Some(s.ready.remove(at).1)
}

/// Whether an answer waits under `key`.
pub fn has_answer(key: &str) -> bool {
    state().ready.iter().any(|(k, _)| *k == key)
}

/// Whether a pick is outstanding.
pub fn waiting() -> bool {
    state().pending.is_some()
}

/// Abandons the outstanding pick; its answer, if one comes, is dropped.
pub fn cancel() {
    state().pending = None;
}

/// The tokens whose picks were answered since the last call.
pub fn take_replays() -> Vec<Replay> {
    std::mem::take(&mut state().replays)
}

/// Starts the named pick: its id, or `None` when nothing named it or another
/// is outstanding. Consumes the name either way.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn begin() -> Option<u64> {
    let key = NEXT_KEY.with(Cell::take)?;
    let mut s = state();
    if s.pending.is_some() {
        return None;
    }
    s.next_id += 1;
    let id = s.next_id;
    s.ready.retain(|(k, _)| *k != key);
    let replay = REPLAY.with(|r| r.borrow_mut().take());
    s.pending = Some(Pending { id, key, replay });
    Some(id)
}

/// Whether the next pick on this thread is named.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn named() -> bool {
    NEXT_KEY.with(Cell::get).is_some()
}

/// Clears an unconsumed name, so it never answers a later, unnamed pick.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn forget_name() {
    NEXT_KEY.with(Cell::take);
}

/// Records the answer to pick `id`: kept and its replay queued when paths
/// were chosen, dropped when cancelled or abandoned.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn finish(id: u64, paths: Vec<PathBuf>) {
    let mut s = state();
    if s.pending.as_ref().is_none_or(|p| p.id != id) {
        return;
    }
    let Some(done) = s.pending.take() else { return };
    if paths.is_empty() {
        return;
    }
    s.ready.push((done.key, paths));
    if let Some(replay) = done.replay {
        s.replays.push(replay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test: the state is process-wide.
    #[test]
    fn a_named_pick_answers_once_and_cancel_drops_it() {
        assert_eq!(begin(), None, "an unnamed pick has no route");
        ask_as("k");
        replay_on_answer(Some(Box::new(7u32)));
        let id = begin().expect("named");
        assert!(waiting());
        ask_as("other");
        assert_eq!(begin(), None, "one pick at a time");
        finish(id, vec![PathBuf::from("a.png")]);
        assert!(!waiting() && has_answer("k"));
        let replays = take_replays();
        assert_eq!(replays.len(), 1);
        assert_eq!(replays[0].downcast_ref::<u32>(), Some(&7));
        assert_eq!(take_answer("k"), Some(vec![PathBuf::from("a.png")]));
        assert_eq!(take_answer("k"), None);

        ask_as("k");
        let id = begin().expect("named");
        cancel();
        finish(id, vec![PathBuf::from("late.png")]);
        assert!(!has_answer("k") && take_replays().is_empty());

        ask_as("k");
        let id = begin().expect("named");
        finish(id, Vec::new());
        assert!(
            !waiting() && !has_answer("k"),
            "a cancelled picker answers nothing"
        );
    }
}
