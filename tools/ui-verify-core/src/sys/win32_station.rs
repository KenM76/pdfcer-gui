//! A private window station for `--no-input` runs, so the application under
//! test copies into a clipboard that is not the operator's.
//!
//! Contract: [`isolate`] creates the station and a desktop in it, moves
//! the calling thread onto that desktop and returns the `station\desktop` path
//! a launch passes as `STARTUPINFO.lpDesktop`. From then on every clipboard
//! call in this module tree runs through [`in_station`], which switches the
//! PROCESS onto the private station for the call and back after it: the
//! clipboard and the registered-format atoms belong to the process's window
//! station, not to the thread's desktop. [`operator_clipboard_sequence`] reads
//! the operator's station. The handles close when the harness exits.
//!
//! Design and rationale: `docs/modules/ui-verify-core/station.md`.

use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::GENERIC_ALL;
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows_sys::Win32::System::StationsAndDesktops::{
    CreateDesktopW, CreateWindowStationW, GetProcessWindowStation, GetUserObjectInformationW,
    HDESK, HWINSTA, SetProcessWindowStation, SetThreadDesktop, UOI_NAME,
};

use crate::error::{Error, Result};

/// Every access right to a window station (`WINSTA_ALL_ACCESS`).
const WINSTA_ALL_ACCESS: u32 = 0x37F;

/// The desktop created in the private station.
const DESKTOP_NAME: &str = "Default";

/// The private station, once [`isolate`] has made it.
struct Isolated {
    station: isize,
    operator: isize,
    desktop: String,
    /// Serialises the process-wide station switch in [`in_station`].
    switch: Mutex<()>,
}

static ISOLATED: OnceLock<Isolated> = OnceLock::new();

fn os_error(what: &str) -> Error {
    Error::new(format!(
        "cannot {what}: {}. Pass --no-station to run with the operator's clipboard.",
        std::io::Error::last_os_error()
    ))
}

/// Create the private station and its desktop, move the calling thread onto
/// it, and return `station\desktop`. The calling thread must own no window or
/// hook yet. A second call returns the first call's path.
pub fn isolate() -> Result<&'static str> {
    if let Some(done) = ISOLATED.get() {
        return Ok(&done.desktop);
    }
    // SAFETY: a null name asks the system to name the station (a standard
    // user may not create a named one); default security, this user.
    let station =
        unsafe { CreateWindowStationW(std::ptr::null(), 0, WINSTA_ALL_ACCESS, std::ptr::null()) };
    if station.is_null() {
        return Err(os_error("create a private window station"));
    }
    let name = object_name(station)?;
    // SAFETY: plain query; the handle is the process's and is never closed.
    let operator = unsafe { GetProcessWindowStation() };
    let desk = create_desktop_in(station, operator)?;
    // SAFETY: our own open desktop handle; the thread has no windows yet.
    if unsafe { SetThreadDesktop(desk) } == 0 {
        return Err(os_error("move the driving thread onto the private desktop"));
    }
    let done = ISOLATED.get_or_init(|| Isolated {
        station: station as isize,
        operator: operator as isize,
        desktop: format!("{name}\\{DESKTOP_NAME}"),
        switch: Mutex::new(()),
    });
    Ok(&done.desktop)
}

/// Create desktop [`DESKTOP_NAME`] in `station`. `CreateDesktopW` acts on
/// the process's station, so the process switches to `station` for the call.
fn create_desktop_in(station: HWINSTA, operator: HWINSTA) -> Result<HDESK> {
    // SAFETY: plain calls with live station handles.
    if unsafe { SetProcessWindowStation(station) } == 0 {
        return Err(os_error("switch to the private window station"));
    }
    let wide: Vec<u16> = DESKTOP_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated and outlives the call; the device,
    // mode and security pointers may be null.
    let desk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            GENERIC_ALL,
            std::ptr::null(),
        )
    };
    let made = os_error("create the private desktop");
    // SAFETY: as above.
    if unsafe { SetProcessWindowStation(operator) } == 0 {
        return Err(os_error("switch back to the operator's window station"));
    }
    if desk.is_null() { Err(made) } else { Ok(desk) }
}

/// The name of a window station.
fn object_name(station: HWINSTA) -> Result<String> {
    let mut buf = [0u16; 256];
    let mut needed = 0u32;
    let bytes = u32::try_from(std::mem::size_of_val(&buf)).unwrap_or(0);
    // SAFETY: `buf` holds `bytes` bytes; `needed` is a live out pointer.
    let ok = unsafe {
        GetUserObjectInformationW(
            station,
            UOI_NAME,
            buf.as_mut_ptr().cast(),
            bytes,
            &raw mut needed,
        )
    };
    if ok == 0 {
        return Err(os_error("name the private window station"));
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Ok(String::from_utf16_lossy(&buf[..len]))
}

/// `station\desktop` once [`isolate`] has run, for a launch's `lpDesktop`.
#[must_use]
pub fn station_desktop() -> Option<&'static str> {
    ISOLATED.get().map(|i| i.desktop.as_str())
}

/// Puts the process back on the operator's station when dropped.
struct SwitchBack(isize);

impl Drop for SwitchBack {
    fn drop(&mut self) {
        // SAFETY: the operator's own station handle, never closed.
        unsafe { SetProcessWindowStation(self.0 as HWINSTA) };
    }
}

thread_local! {
    /// Whether this thread is already inside [`in_station`]: a clipboard
    /// funnel calls `register_format` while the clipboard is open, and the
    /// switch mutex is not re-entrant.
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Clears [`INSIDE`] when dropped.
struct Leave;

impl Drop for Leave {
    fn drop(&mut self) {
        INSIDE.set(false);
    }
}

/// Run `body` with the process on the private station when there is one, so
/// a clipboard call inside it reaches the application's clipboard. Nested
/// calls on one thread run `body` on the station already entered.
pub(super) fn in_station<T>(body: impl FnOnce() -> T) -> T {
    let Some(iso) = ISOLATED.get() else {
        return body();
    };
    if INSIDE.get() {
        return body();
    }
    let _held = iso
        .switch
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    INSIDE.set(true);
    let _leave = Leave;
    // SAFETY: our own open station handle; undone by `SwitchBack` on every path.
    let switched = unsafe { SetProcessWindowStation(iso.station as HWINSTA) } != 0;
    let _back = switched.then_some(SwitchBack(iso.operator));
    body()
}

/// The operator's clipboard change counter, whichever station the
/// application under test copies into.
#[must_use]
pub fn operator_clipboard_sequence() -> u32 {
    // SAFETY: plain query; outside `in_station` the process is on the
    // operator's station.
    unsafe { GetClipboardSequenceNumber() }
}
