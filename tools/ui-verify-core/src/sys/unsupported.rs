//! The non-Windows implementation: the same API, every call refusing clearly.
//!
//! ## Why this file exists at all
//!
//! The harness drives a Windows window with the Windows input API and cannot
//! work anywhere else. It would be easy to say so with a `compile_error!` —
//! and that would break `cargo check --workspace` on any non-Windows machine,
//! which is how a crate gets quietly removed from the workspace members list.
//! A verification harness that has been removed from the build verifies
//! nothing.
//!
//! So the crate compiles everywhere, every platform call fails with a sentence
//! naming the platform, and the checks resolve to SKIPPED with that sentence
//! as the reason. That is the honest outcome: on a Linux box the harness has
//! learned nothing about the application, and "learned nothing" must never be
//! printed as a pass.
//!
//! ## Keeping it honest
//!
//! Every function here mirrors [`super::win32`]'s signature exactly. If the
//! Windows API grows a function and this one does not, the non-Windows build
//! breaks immediately and loudly, which is the intended failure mode — much
//! better than a stub that silently returns a plausible zero.
//!
//! Design and rationale: `docs/modules/ui-verify-core/sys/unsupported.md`.

use crate::coords::WindowFrame;
use crate::error::{Error, Result};
use crate::geom::PixRect;

/// Stands in for the Windows handle so the rest of the crate type-checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowHandle(isize);

fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::new(format!(
        "{what} is not available on this platform ({}). ui-verify drives a Windows \
         window through the Windows input API; on any other platform every check \
         reports SKIPPED rather than a result.",
        std::env::consts::OS
    )))
}

/// Always `None`: there is no window to find.
#[must_use]
pub fn find_window_for_pid(_pid: u32) -> Option<WindowHandle> {
    None
}

/// Always refuses.
pub fn window_frame(_w: WindowHandle) -> Result<WindowFrame> {
    refuse("measuring a window's client area")
}

/// No-op: there is nothing to raise.
pub fn raise_window(_w: WindowHandle) {}

/// Always `None`: there are no windows to ask about.
#[must_use]
pub const fn window_at(_x: i32, _y: i32) -> Option<WindowHandle> {
    None
}

/// No-op: there is nothing to move.
pub const fn move_window(_w: WindowHandle, _x: i32, _y: i32) {}

/// Does nothing. See [`raise_window`] for why the no-op stubs are silent while
/// the reading ones refuse: a check that cannot maximise still runs, it just
/// runs against whatever size the window happened to open at.
pub fn maximize_window(_w: WindowHandle) {}

/// Always false.
#[must_use]
pub fn is_minimized(_w: WindowHandle) -> bool {
    false
}

/// Does nothing.
pub fn restore_quietly(_w: WindowHandle) {}

/// Always refuses.
pub fn cursor_position() -> Result<(i32, i32)> {
    refuse("reading the pointer position")
}

/// Always refuses.
pub fn set_cursor_position(_x: i32, _y: i32) -> Result<()> {
    refuse("moving the pointer")
}

/// No-op: there is no pointer to click with.
pub fn mouse_button(_down: bool) {}

/// No-op: the secondary button, off Windows. See the win32 twin.
pub fn mouse_button_secondary(_down: bool) {}

/// No-op: there is no window server here to resize. See the win32 twin.
pub fn resize_window(_w: WindowHandle, _width: i32, _height: i32) {}

/// No-op: there is no window to type into.
/// Turn the mouse wheel. No-op off Windows.
pub fn wheel(_notches: i32) {}

pub fn key_stroke(_vk: u16) {}

/// Does nothing.
pub fn key_stroke_with(_modifiers: &[u16], _vk: u16) {}

/// Always `false` — there is no window server here, so nothing can be
/// confirmed to be in front. `false` rather than `true` so a caller that
/// gates typing on it refuses rather than types blind.
pub fn windows_for_pid(_pid: u32) -> Vec<WindowHandle> {
    Vec::new()
}

/// Always `None` — there is no window server here.
/// Name a window. Unsupported here; see the win32 twin.
#[must_use]
pub fn describe_window(_w: WindowHandle) -> String {
    "an unidentified window (this platform has no window inspection)".to_string()
}

/// Always `None` — there is no window manager to ask.
#[must_use]
pub fn dark_caption(_w: WindowHandle) -> Option<bool> {
    None
}

pub fn pid_of_window(_w: WindowHandle) -> Option<u32> {
    None
}

/// Always `false` — there is no window server here, so nothing can be
/// confirmed to be in front. `false` rather than `true` so a caller that
/// gates typing on it refuses rather than types blind.
pub fn is_foreground(_w: WindowHandle) -> bool {
    false
}

/// Always `None` — there is no window server here.
pub fn foreground_window() -> Option<WindowHandle> {
    None
}

/// Always refuses.
pub fn capture_screen(_region: PixRect) -> Result<Vec<u8>> {
    refuse("capturing the screen")
}

/// See the win32 implementation. Runs `body` with no modifiers held.
pub fn with_modifiers<T>(_modifiers: &[u16], body: impl FnOnce() -> T) -> T {
    body()
}

/// Always `None` — there is no clipboard here.
#[must_use]
pub fn clipboard_text() -> Option<String> {
    None
}

/// Always `false` — nothing was cleared, because there is nothing to clear.
pub fn clear_clipboard() -> bool {
    false
}

/// `CF_UNICODETEXT`.
pub const CF_UNICODETEXT: u32 = 13;
/// `CF_DIB`.
pub const CF_DIB: u32 = 8;
/// `CF_DIBV5`.
pub const CF_DIBV5: u32 = 17;

/// Always 0 — there is no clipboard here.
#[must_use]
pub fn clipboard_sequence() -> u32 {
    0
}

/// Always 0 — there is no clipboard here.
#[must_use]
pub fn register_format(_name: &str) -> u32 {
    0
}

/// Always `false` — there is no clipboard here.
pub fn set_clipboard(_items: &[(u32, Vec<u8>)]) -> bool {
    false
}

/// Always `None` — there is no clipboard here.
#[must_use]
pub fn clipboard_bytes(_format: u32) -> Option<Vec<u8>> {
    None
}

/// Always empty — there is no clipboard here.
#[must_use]
pub fn snapshot() -> Vec<(u32, Vec<u8>)> {
    Vec::new()
}

/// Always `false` — there is no clipboard here.
pub fn restore(_saved: &[(u32, Vec<u8>)]) -> bool {
    false
}

/// Always `None` — there is no clipboard here, so there are no formats on it.
#[must_use]
pub fn clipboard_formats() -> Option<Vec<(u32, String)>> {
    None
}

/// Always `false` off Windows: there is no keyboard to have a latch on, and
/// [`key_stroke_with`] here is a no-op. See the Windows implementation for what
/// this is for.
#[must_use]
pub const fn caps_lock_is_on() -> bool {
    false
}

/// A zero-size desktop, which every caller reads as *"there are no bounds to
/// check a coordinate against here"*.
#[must_use]
pub const fn desktop_bounds() -> (i32, i32, i32, i32) {
    (0, 0, 0, 0)
}

/// Does nothing.
pub fn type_char(_ch: char) {}

/// Posts nothing.
pub fn post_key(_w: WindowHandle, _vk: u16, _down: bool) -> bool {
    false
}

/// Posts nothing.
pub fn post_chord(_w: WindowHandle, _modifiers: &[u16], _vk: u16) -> bool {
    false
}

/// Always refuses: there are no window stations here.
pub fn isolate() -> Result<&'static str> {
    refuse("a private window station")
}

/// Always `None` — no private station was made.
#[must_use]
pub fn station_desktop() -> Option<&'static str> {
    None
}

/// Always 0 — there is no clipboard here.
#[must_use]
pub fn operator_clipboard_sequence() -> u32 {
    0
}

/// Uninhabited: [`spawn_on_desktop`] never returns one here.
pub enum DesktopChild {}

/// Always refuses: there are no desktops to start a process on.
pub fn spawn_on_desktop(
    _cmd: &std::process::Command,
    _desktop: &str,
    _stderr: &std::fs::File,
) -> std::io::Result<DesktopChild> {
    Err(std::io::Error::other(
        "there are no window stations on this platform",
    ))
}

impl DesktopChild {
    /// Unreachable.
    #[must_use]
    pub fn id(&self) -> u32 {
        match *self {}
    }
    /// Unreachable.
    pub fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        match *self {}
    }
    /// Unreachable.
    pub fn kill(&mut self) -> std::io::Result<()> {
        match *self {}
    }
    /// Unreachable.
    pub fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        match *self {}
    }
}
