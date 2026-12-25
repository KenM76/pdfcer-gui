//! Start a process on a named desktop, which `std::process::Command` cannot.
//!
//! Contract: [`spawn_on_desktop`] runs the program, arguments, environment
//! overrides and working directory a `Command` was configured with, with
//! `STARTUPINFO.lpDesktop` set, stdin and stdout on `NUL` and stderr on the
//! given file. The returned [`DesktopChild`] mirrors the part of
//! `std::process::Child` the harness uses.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::ExitStatusExt;
use std::process::{Command, ExitStatus};

use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess, INFINITE, PROCESS_INFORMATION,
    STARTF_USESTDHANDLES, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};

/// A process started by [`spawn_on_desktop`]. The process handle closes on drop.
pub struct DesktopChild {
    process: HANDLE,
    pid: u32,
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// One argument quoted so `CommandLineToArgvW` and the MSVC runtime read it
/// back unchanged.
fn quote_into(out: &mut Vec<u16>, arg: &OsStr) {
    let units: Vec<u16> = arg.encode_wide().collect();
    let plain = !units.is_empty()
        && !units
            .iter()
            .any(|&c| c == u16::from(b' ') || c == u16::from(b'\t') || c == u16::from(b'"'));
    if plain {
        out.extend_from_slice(&units);
        return;
    }
    out.push(u16::from(b'"'));
    let mut slashes = 0usize;
    for &c in &units {
        if c == u16::from(b'\\') {
            slashes += 1;
            continue;
        }
        // Backslashes double only before a quote, which itself is escaped.
        let n = if c == u16::from(b'"') {
            slashes * 2 + 1
        } else {
            slashes
        };
        out.extend(std::iter::repeat_n(u16::from(b'\\'), n));
        out.push(c);
        slashes = 0;
    }
    out.extend(std::iter::repeat_n(u16::from(b'\\'), slashes * 2));
    out.push(u16::from(b'"'));
}

fn command_line(cmd: &Command) -> Vec<u16> {
    let mut out = Vec::new();
    quote_into(&mut out, cmd.get_program());
    for a in cmd.get_args() {
        out.push(u16::from(b' '));
        quote_into(&mut out, a);
    }
    out.push(0);
    out
}

/// The inherited environment with the command's overrides applied, as a
/// sorted `CREATE_UNICODE_ENVIRONMENT` block. Names compare case-blind.
fn environment(cmd: &Command) -> Vec<u16> {
    let key = |k: &OsStr| k.to_string_lossy().to_uppercase();
    let mut vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    for (k, v) in cmd.get_envs() {
        vars.retain(|(have, _)| key(have) != key(k));
        if let Some(v) = v {
            vars.push((k.to_owned(), v.to_owned()));
        }
    }
    vars.sort_by_cached_key(|(k, _)| key(k));
    let mut block = Vec::new();
    for (k, v) in vars {
        block.extend(k.encode_wide());
        block.push(u16::from(b'='));
        block.extend(v.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}

fn inheritable(f: &File) -> std::io::Result<HANDLE> {
    let h = f.as_raw_handle() as HANDLE;
    // SAFETY: `h` is a live handle owned by `f`, which outlives the spawn.
    if unsafe { SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(h)
}

/// Start `cmd` on `desktop` (`station\desktop`), stderr to `stderr`.
pub fn spawn_on_desktop(
    cmd: &Command,
    desktop: &str,
    stderr: &File,
) -> std::io::Result<DesktopChild> {
    let null_in = File::open("NUL")?;
    let null_out = std::fs::OpenOptions::new().write(true).open("NUL")?;
    let mut desk = wide(OsStr::new(desktop));
    let mut line = command_line(cmd);
    let env = environment(cmd);
    let dir = cmd.get_current_dir().map(|d| wide(d.as_os_str()));
    let si = STARTUPINFOW {
        cb: u32::try_from(std::mem::size_of::<STARTUPINFOW>()).unwrap_or(0),
        lpDesktop: desk.as_mut_ptr(),
        dwFlags: STARTF_USESTDHANDLES,
        hStdInput: inheritable(&null_in)?,
        hStdOutput: inheritable(&null_out)?,
        hStdError: inheritable(stderr)?,
        ..STARTUPINFOW::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    // SAFETY: every pointer is to a NUL-terminated buffer owned by this frame
    // and alive for the call; `line` is mutable as CreateProcessW requires.
    let ok = unsafe {
        CreateProcessW(
            std::ptr::null(),
            line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
            CREATE_UNICODE_ENVIRONMENT,
            env.as_ptr().cast(),
            dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
            &raw const si,
            &raw mut pi,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the thread handle is ours and unused.
    unsafe { CloseHandle(pi.hThread) };
    Ok(DesktopChild {
        process: pi.hProcess,
        pid: pi.dwProcessId,
    })
}

impl DesktopChild {
    /// The process id.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.pid
    }

    fn wait_ms(&self, ms: u32) -> std::io::Result<Option<ExitStatus>> {
        // SAFETY: our own open process handle.
        if unsafe { WaitForSingleObject(self.process, ms) } != WAIT_OBJECT_0 {
            return Ok(None);
        }
        let mut code = 0u32;
        // SAFETY: as above; `code` is a live out pointer.
        if unsafe { GetExitCodeProcess(self.process, &raw mut code) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Some(ExitStatus::from_raw(code)))
    }

    /// The exit status if the process has ended, without waiting.
    pub fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.wait_ms(0)
    }

    /// End the process. Ending an ended process is not an error.
    pub fn kill(&mut self) -> std::io::Result<()> {
        // SAFETY: our own open process handle.
        if unsafe { TerminateProcess(self.process, 1) } == 0 && self.wait_ms(0)?.is_none() {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// Wait for the process to end.
    pub fn wait(&mut self) -> std::io::Result<ExitStatus> {
        self.wait_ms(INFINITE)?
            .ok_or_else(|| std::io::Error::other("the wait ended without the process ending"))
    }
}

impl Drop for DesktopChild {
    fn drop(&mut self) {
        // SAFETY: our own process handle, closed once.
        unsafe { CloseHandle(self.process) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quoted(arg: &str) -> String {
        let mut out = Vec::new();
        quote_into(&mut out, OsStr::new(arg));
        String::from_utf16_lossy(&out)
    }

    #[test]
    fn arguments_quote_as_the_msvc_runtime_reads_them() {
        assert_eq!(quoted("plain"), "plain");
        assert_eq!(quoted(""), "\"\"");
        assert_eq!(quoted("a b"), "\"a b\"");
        assert_eq!(quoted(r"D:\a b\"), r#""D:\a b\\""#);
        assert_eq!(quoted(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quoted(r"no\space"), r"no\space");
    }
}
