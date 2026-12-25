//! Start the built binary, capture its diagnostic trace, find its window, and
//! never leave it running.
//!
//! Design and rationale: `docs/modules/ui-verify-core/launch.md`.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::coords::WindowFrame;
use crate::error::{Error, Result};
use crate::sys::{self, WindowHandle};
use crate::trace::Trace;

/// How to start the application.
#[derive(Clone, Debug)]
pub struct LaunchSpec {
    /// The binary to run.
    pub exe: PathBuf,
    /// The document to open — passed as `argv[1]`, the way an operator would
    /// open it from the shell.
    pub pdf: Option<PathBuf>,
    /// Arguments passed after the document.
    pub args: Vec<String>,
    /// Environment to add. The diagnostic switch goes here.
    pub env: Vec<(String, String)>,
    /// Where the captured stderr is written.
    pub stderr_path: PathBuf,
    /// How long to wait for a window to appear.
    pub window_timeout: Duration,
    /// Skip the staleness gate. An escape hatch, and it is opt-in for the
    /// reason in the module docs.
    pub allow_stale: bool,
    /// Source tree to check the binary's age against.
    pub source_root: Option<PathBuf>,
    /// Whether [`Session::place`] may move the window after it appears.
    ///
    /// **Default `true`, which is what every check that clicks anything wants**
    /// -- see `place`'s own documentation for the on-screen keyboard it dodges.
    ///
    /// Set `false` ONLY by a launch that sends no input at all. `place`
    /// overrules the position half of `PDFCER_DIAG_VIEWPORT` unconditionally,
    /// so a check that asks for a window off the desktop -- because it reads
    /// the trace and never a pixel, and would rather not cover the operator's
    /// screen while he works -- gets one at `(780, 40)` instead, and any
    /// sentence it wrote about being out of his way is false. That is the
    /// shape this project keeps paying for: a claim in a doc comment that the
    /// code below does not implement.
    ///
    /// ⚠ A `false` here is a promise that no pointer or keystroke is sent to
    /// this session. Breaking it does not fail loudly; it produces clicks aimed
    /// at coordinates `SetCursorPos` clamps, which land somewhere plausible and
    /// report a defect in the application.
    pub place: bool,
}

impl LaunchSpec {
    /// A spec with the harness's defaults.
    #[must_use]
    pub fn new(exe: impl Into<PathBuf>, stderr_path: impl Into<PathBuf>) -> Self {
        Self {
            exe: exe.into(),
            pdf: None,
            args: Vec::new(),
            env: Vec::new(),
            stderr_path: stderr_path.into(),
            // Generous: a cold start that also has to parse and raster a large
            // CAD drawing is slow, and a timeout that fires early produces a
            // SKIP that looks like a hang.
            window_timeout: Duration::from_secs(30),
            allow_stale: false,
            source_root: None,
            place: true,
        }
    }
}

/// Set by `--no-input`: the environment variable a launch without its own
/// placement is given, so the window opens off every monitor. When set, no
/// launched window is moved onto the desktop either.
static OFF_DESKTOP: OnceLock<&'static str> = OnceLock::new();

/// Above both monitors of a side-by-side pair, so no window the harness opens
/// covers the operator's work or takes a click meant for it.
const OFF_DESKTOP_VIEWPORT: &str = "-4200,-4200,1400,900";

/// The application's switch that draws its dialogs inside the main window;
/// set for every launch into a private station. See `docs/modules/ui-verify-core/station.md`.
const STATION_EMBED_VAR: &str = "PDFCER_DIAG_EMBED";

/// Refuse (SKIP) a check whose assertion is that a dialog is an OS window of
/// its own, when the run is in a private station: there every dialog is drawn
/// inside the main window, so the check would blame the application for the
/// harness's mode.
pub fn require_os_dialog_windows() -> Result<()> {
    if sys::station_desktop().is_none() {
        return Ok(());
    }
    Err(Error::new(
        "this check asserts that dialogs open in OS windows of their own, and under --no-input the application runs in a private window station, where every dialog is drawn inside the main window (see docs/modules/ui-verify-core/station.md). Run it with --no-station. Reported as SKIP: nothing was driven.",
    ))
}

/// [`require_os_dialog_windows`] for a check that has already driven and
/// passed its first part, `held`, and whose remaining steps assert the dialog
/// is an OS window (minimise to the taskbar, full screen).
pub fn require_os_dialog_windows_after(held: &str) -> Result<()> {
    if sys::station_desktop().is_none() {
        return Ok(());
    }
    Err(Error::new(format!(
        "{held} held; the remaining steps assert that the dialog is an OS window of its own, and under --no-input the application runs in a private window station, where every dialog is drawn inside the main window (see docs/modules/ui-verify-core/station.md). Run it with --no-station. Reported as SKIP: the rest was not driven."
    )))
}

/// [`Session::maximize`]'s outer size off the desktop, in physical pixels: a
/// common full-HD monitor's maximised window.
const OFF_DESKTOP_GROWN: (i32, i32) = (1936, 1056);

/// Keep every window launched from here on off the desktop; `viewport_env`
/// is the profile's placement variable.
pub fn keep_off_desktop(viewport_env: &'static str) {
    let _ = OFF_DESKTOP.set(viewport_env);
}

/// Whether an `x,y,width,height` placement overlaps any monitor.
fn on_desktop(placement: &str) -> bool {
    let n: Vec<i32> = placement
        .split(',')
        .filter_map(|v| v.trim().parse::<f32>().ok())
        .map(|v| v as i32)
        .collect();
    let [x, y, w, h] = n[..] else {
        return false;
    };
    let (dx, dy, dw, dh) = sys::desktop_bounds();
    x < dx + dw && x + w > dx && y < dy + dh && y + h > dy
}

/// **Where every launched window is put**, in desktop pixels.
const SAFE_ORIGIN_X: i32 = 780;
/// See [`SAFE_ORIGIN_X`].
const SAFE_ORIGIN_Y: i32 = 40;

/// Window frame allowance either side of the client area, in pixels.
const FRAME_PX: i32 = 16;

/// The left edge for a window `client_w` wide: [`SAFE_ORIGIN_X`], moved left
/// until the window fits a desktop starting at `desk_x` and `desk_w` wide, but
/// never left of the desktop.
fn fitted_origin_x(client_w: i32, desk_x: i32, desk_w: i32) -> i32 {
    SAFE_ORIGIN_X
        .min(desk_x + desk_w - client_w - FRAME_PX)
        .max(desk_x)
}

/// The smallest client area the harness will accept as "the window is up".
const MIN_CLIENT_PX: u32 = 200;

/// A running application, its captured trace, and its window.
pub struct Session {
    /// `RefCell` so that liveness can be asked with `&self`.
    ///
    /// `Child::try_wait` needs `&mut`, and [`Session::trace`] — which every
    /// check calls, and which is where the liveness guard has to live to be
    /// unforgettable — takes `&self` at roughly 150 call sites. Threading `&mut`
    /// through all of them would be a 150-file mechanical diff in service of a
    /// borrow, and every one of those diffs is a chance to change a check's
    /// meaning by accident. The cell is the smaller and more honest change:
    /// nothing here is shared across threads, and the borrow is held for the
    /// length of one `try_wait`.
    child: RefCell<AppChild>,
    pid: u32,
    stderr_path: PathBuf,
    window: Option<WindowHandle>,
    trace_prefix: String,
    /// Whether this check has said, in as many words, that the process is
    /// allowed to have exited.
    ///
    /// See [`Session::trace`] for what this guards and why it defaults to
    /// `false`. `Cell` for the same reason the child is a `RefCell`.
    exit_expected: Cell<bool>,
    /// Whether this check has said, in as many words, that a **thread** of the
    /// process is allowed to have panicked while the process itself lived on.
    ///
    /// See [`Session::trace`]'s "a thread can die without the process dying"
    /// section. Defaults to `false` for the same reason [`Self::exit_expected`]
    /// does: the interesting failure is the one nobody declared.
    panic_expected: Cell<bool>,
}

/// Whether a pre-window exit was the accessibility subclass failing to
/// install — the intermittent session-level `SetPropW` failure
/// [`Session::launch`] documents — as opposed to anything the application did.
fn died_installing_accessibility(err: &Error, stderr_path: &Path) -> bool {
    if !err.to_string().contains("before showing a window") {
        return false;
    }
    std::fs::read_to_string(stderr_path)
        .map(|s| s.contains("0x80070008") && s.contains("accesskit_windows"))
        .unwrap_or(false)
}

impl Session {
    /// Launch, and wait for a window.
    pub fn launch(spec: &LaunchSpec, trace_prefix: &str) -> Result<Self> {
        const ATTEMPTS: u32 = 3;
        for attempt in 1..=ATTEMPTS {
            match Self::launch_once(spec, trace_prefix) {
                Err(e)
                    if attempt < ATTEMPTS
                        && died_installing_accessibility(&e, &spec.stderr_path) =>
                {
                    eprintln!(
                        "  ⚠ launch attempt {attempt} of {ATTEMPTS} died in accesskit's SetPropW \
                         (HRESULT 0x80070008) before a window existed — the SESSION's fault, \
                         not the application's; relaunching"
                    );
                }
                other => return other,
            }
        }
        unreachable!("the last attempt returns whatever it got")
    }

    fn launch_once(spec: &LaunchSpec, trace_prefix: &str) -> Result<Self> {
        if !spec.exe.is_file() {
            return Err(Error::new(format!(
                "no binary at {}. Build it first (cargo build --release), or point the \
                 harness at one with --exe.",
                spec.exe.display()
            )));
        }
        if let Some(pdf) = &spec.pdf
            && !pdf.is_file()
        {
            return Err(Error::new(format!("no document at {}", pdf.display())));
        }
        if !spec.allow_stale
            && let Some(root) = &spec.source_root
            && let Some(msg) = staleness_complaint(&spec.exe, root)
        {
            return Err(Error::new(msg));
        }

        if let Some(dir) = spec.stderr_path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let stderr = std::fs::File::create(&spec.stderr_path).map_err(|e| {
            Error::new(format!(
                "cannot create the trace file {}: {e}",
                spec.stderr_path.display()
            ))
        })?;

        let mut cmd = Command::new(&spec.exe);
        if let Some(pdf) = &spec.pdf {
            cmd.arg(pdf);
        }
        cmd.args(&spec.args);
        for (k, v) in &spec.env {
            cmd.env(k, v);
        }
        if let Some(var) = OFF_DESKTOP.get() {
            match spec.env.iter().find(|(k, _)| k == var) {
                None => {
                    cmd.env(var, OFF_DESKTOP_VIEWPORT);
                }
                Some((_, placed)) if on_desktop(placed) => {
                    return Err(Error::new(format!(
                        "--no-input keeps every window off the desktop, and this check places \
                         its window on it ({var}={placed}). Reported as SKIP: nothing was driven."
                    )));
                }
                Some(_) => {}
            }
        }
        // In a private station every window fails `IsWindowVisible`, and eframe
        // paints an invisible window outside the winit callback that holds the
        // event loop, where an immediate viewport cannot create its window
        // (egui panics). Dialogs are drawn inside the main window instead.
        if sys::station_desktop().is_some() {
            cmd.env(STATION_EMBED_VAR, "1");
        }
        let child = AppChild::spawn(cmd, stderr)
            .map_err(|e| Error::new(format!("cannot start {}: {e}", spec.exe.display())))?;
        let pid = child.id();

        let mut session = Self {
            child: RefCell::new(child),
            pid,
            stderr_path: spec.stderr_path.clone(),
            window: None,
            trace_prefix: trace_prefix.to_owned(),
            // The safe default: a check that says nothing about exiting is
            // asserting the program survived it. See `trace`.
            exit_expected: Cell::new(false),
            panic_expected: Cell::new(false),
        };

        // Poll for the window rather than sleeping a fixed time. A fixed sleep
        // is either too short on a slow machine (a SKIP that looks like a
        // crash) or wasted on a fast one, and the harness runs this per check.
        let deadline = Instant::now() + spec.window_timeout;
        while Instant::now() < deadline {
            if let Some(status) = session.child.borrow_mut().try_wait()? {
                return Err(Error::new(format!(
                    "the application exited with {status} before showing a window. Its \
                     stderr is at {}.",
                    session.stderr_path.display()
                )));
            }
            // A window is only accepted once it has a REAL client area.
            //
            // Found the expensive way, by this harness, against the old GUI: a
            // winit window is created, becomes `IsWindowVisible`, and is
            // enumerable **while its client rect is still 0x0**. Accepting it
            // there produced a window frame whose centre was the window's own
            // top-left corner, so the layout-probe click landed on the desktop
            // behind the application, the application received no input at all,
            // and the check reported "this build does not trace its canvas
            // layout" — a confident, wrong diagnosis of the program under test
            // caused entirely by the harness measuring too early.
            //
            // That is the failure class this whole crate is about, committed by
            // the crate itself, so the fix is a precondition rather than a
            // longer sleep: keep polling until the client area is big enough to
            // be a real application window.
            if let Some(w) = sys::find_window_for_pid(pid)
                && let Ok(frame) = sys::window_frame(w)
                && frame.client_size.0 >= MIN_CLIENT_PX
                && frame.client_size.1 >= MIN_CLIENT_PX
            {
                session.window = Some(w);
                if spec.place && OFF_DESKTOP.get().is_none() {
                    session.place();
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        if session.window.is_none() {
            // DEFECTS.md D46: this sentence names a cause the function never
            // measured. The same branch is reached by a binary that crashed at
            // start-up, and the outcome is classified SKIPPED either way.
            return Err(Error::new(format!(
                "no window appeared for pid {pid} within {:?}. On a platform that cannot \
                 enumerate windows this is always the outcome, and the check is correctly \
                 reported as SKIPPED rather than failed.",
                spec.window_timeout
            )));
        }
        Ok(session)
    }

    /// The window handle.
    #[must_use]
    pub fn window(&self) -> Option<WindowHandle> {
        self.window
    }

    /// Measure the window's client area and DPI scale, now.
    pub fn frame(&self) -> Result<WindowFrame> {
        let w = self
            .window
            .ok_or_else(|| Error::new("the session has no window"))?;
        sys::window_frame(w)
    }

    /// Bring the window to the front.
    pub fn raise(&self) {
        if let Some(w) = self.window {
            sys::raise_window(w);
        }
    }

    /// Maximise the window, so a ribbon control past the fold is on screen
    /// rather than in the overflow menu. Under `--no-input` the window is
    /// instead grown to [`OFF_DESKTOP_GROWN`] where it stands: a maximised
    /// window jumps onto a monitor, over the operator's work, and an OS
    /// capture of it then photographs whatever that monitor shows.
    pub fn maximize(&self) {
        if let Some(w) = self.window {
            if OFF_DESKTOP.get().is_some() {
                sys::resize_window(w, OFF_DESKTOP_GROWN.0, OFF_DESKTOP_GROWN.1);
            } else {
                sys::maximize_window(w);
            }
        }
    }

    /// **Put the window at a known place, clear of the top of the screen.**
    ///
    /// The window keeps its size; it slides left of [`SAFE_ORIGIN_X`] as far as
    /// it must for its right edge to stay on the desktop, so a desktop narrower
    /// than origin plus width does not push controls off the screen.
    fn place(&self) {
        if let Some(w) = self.window {
            let width = sys::window_frame(w).map_or(0, |f| f.client_size.0 as i32);
            let (dx, _, dw, _) = sys::desktop_bounds();
            sys::move_window(w, fitted_origin_x(width, dx, dw), SAFE_ORIGIN_Y);
        }
    }

    /// Read and parse everything the application has written so far.
    pub fn expect_exit(&self) -> &Self {
        self.exit_expected.set(true);
        self
    }

    /// Declare that a **background thread** of this application is expected to
    /// panic during this check, so [`Self::trace`] will not treat one as a
    /// failure.
    ///
    /// Distinct from [`Self::expect_exit`], which is about the whole process.
    /// A render worker panicking leaves the window up, the event loop running
    /// and every trace line the check greps for already written — see
    /// [`Self::trace`].
    ///
    /// # The one caller, and why a panic is the MECHANISM there
    ///
    /// `checks::raster_wall`'s `TheRasterWallStopsTheZoomInsteadOfPaintingAnError` drives the zoom
    /// until the rasterizer gives out, because that is the only way to observe
    /// the operator's fourth clause in O186 — *"zoom should stop at the limit
    /// and not end up showing an error"*. Measured on 2026-09-12 against a
    /// 5.7 MB dense vector drawing, the way the engine gives out is this:
    ///
    /// ```text
    /// thread '<unnamed>' (10320) panicked at tiny-skia-0.11.4/src/pipeline/lowp.rs:350:28:
    /// index out of bounds: the len is 2991081 but the index is 510221756928
    /// ```
    ///
    /// `pdfcer-render` wraps the rasterizer in `catch_unwind` and converts that
    /// into a `RasterizerLimit` refusal, which the canvas turns into a learned
    /// ceiling (`raster-ceiling-learned`, backing off ×0.75 and ratcheting) and
    /// a bottom-bar sentence in `status-group:raster-stop`. **So the panic is
    /// not something that check tripped over; it is the delivered fix working.**
    /// A harness that treats every thread panic as a failure reports the fix as
    /// broken — which is precisely what happened the first time that check was
    /// driven, on a run whose own trace showed two clean refusals and two
    /// ceilings learned.
    ///
    /// ⚠ It stays narrow deliberately: per-[`Session`], declared at the call
    /// site, never a profile flag. Every other check keeps the full detection,
    /// because nothing else in this application is supposed to panic. If a
    /// second caller ever appears, read it sceptically — the question is always
    /// whether the panic is a **declared mechanism of the engine**, as it is
    /// here, or a bug nobody has filed yet.
    ///
    pub fn expect_thread_panic(&self) -> &Self {
        self.panic_expected.set(true);
        self
    }

    /// Read the trace, **and refuse to hand back a trace from a process that
    /// died — or from one whose worker threads died — unless the check said it
    /// might**.
    pub fn trace(&self) -> Result<Trace> {
        if !self.exit_expected.get()
            && let Some(status) = self.child.borrow_mut().try_wait()?
        {
            let tail = std::fs::read_to_string(&self.stderr_path).unwrap_or_default();
            let panic = tail
                .lines()
                .find(|l| l.contains("panicked at"))
                .unwrap_or("(no panic line in the capture)");
            return Err(Error::new(format!(
                "THE PROCESS DIED before its trace was read — {status}.\n  {panic}\n\nThis is a FAILURE of the build, not a missing precondition. The trace was still \
                 readable, and every line the check wanted may well be in it: a crash after \
                 the evidence is written is invisible to a grep. Full capture: {}\n\nIf this check genuinely expects the program to exit, say so with \
                 `session.expect_exit()` before reading the trace.",
                self.stderr_path.display()
            ))
            // FATAL, so it is reported RED. Without this it would take the
            // harness's ordinary `Err` -> SKIPPED route, and a crashed program
            // reported as "did not run" is barely better than one reported as a
            // pass. See `Error::fatal`.
            .fatal());
        }
        let trace = self.trace_unchecked()?;
        if let Some(panic) = Self::thread_panic_in(&trace)
            && !self.panic_expected.get()
        {
            return Err(Error::new(format!(
                "A THREAD OF THE APPLICATION PANICKED while the process carried on.
  {panic}

The window is still up, the event loop is still running and every trace line this check greps for may well have been written — a worker that dies is invisible to the liveness test above, which only asks whether the PROCESS exited. Full capture: {}

If this check provokes a panic on purpose, say so with `session.expect_thread_panic()`.",
                self.stderr_path.display()
            ))
            .fatal());
        }
        Ok(trace)
    }

    /// The first `panicked at` line in the capture **and the line after it**,
    /// if there is one.
    ///
    /// Reads [`Trace::other`] — the lines that did **not** carry the diagnostic
    /// prefix — rather than re-reading the file, so this costs nothing beyond
    /// a scan of what was already parsed. A panic message is exactly what that
    /// field was kept for; see its own documentation.
    ///
    /// **Two lines, not one.** Rust's panic hook writes the location first
    /// and the payload second:
    ///
    /// ```text
    /// thread '<unnamed>' panicked at tiny-skia-0.11.4/src/pipeline/mod.rs:188:9:
    /// range start index 356280245632 out of range for slice of length 1088737
    /// ```
    ///
    /// The first line says a crate and a line number; the second says *what
    /// went wrong*, and it is the one somebody can act on. Reporting only the
    /// `panicked at` line names the victim and withholds the cause — which is
    /// how the first version of this guard read, for about ten minutes.
    ///
    /// The `note: run with RUST_BACKTRACE` line is skipped: it is advice to the
    /// reader, not evidence, and it would crowd out the payload on the runs
    /// where the payload is on the line after it.
    fn thread_panic_in(trace: &Trace) -> Option<String> {
        let at = trace.other.iter().position(|l| l.contains("panicked at"))?;
        let head = trace.other[at].trim().to_owned();
        let payload = trace
            .other
            .iter()
            .skip(at + 1)
            .take(2)
            .map(|l| l.trim())
            .find(|l| !l.is_empty() && !l.starts_with("note:") && !l.contains("panicked at"));
        Some(match payload {
            Some(reason) => format!(
                "{head}
  {reason}"
            ),
            None => head,
        })
    }

    /// The trace, with no opinion about whether the process is alive.
    ///
    /// Used by [`Self::trace`] once it has decided, and by the few places that
    /// read a capture for reporting rather than for asserting.
    pub fn trace_unchecked(&self) -> Result<Trace> {
        Trace::read(&self.stderr_path, &self.trace_prefix)
    }

    /// Where the trace file is, for a failure report to point at.
    #[must_use]
    pub fn trace_path(&self) -> &Path {
        &self.stderr_path
    }

    /// The process id, for messages.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Wait until the application has actually **drawn** `frames` frames.
    pub fn settle(&self, frames: u32) {
        let floor = Duration::from_millis(u64::from(frames) * 25);
        std::thread::sleep(floor);
        // No counter yet: the first frames are still to be drawn.
        let start = self.frame_count().unwrap_or(0);
        let want = start + u64::from(frames);
        // Four times the floor, which on an idle machine is never reached and on
        // a loaded one is the difference between a false failure and a true one.
        let deadline = std::time::Instant::now() + floor * 4;
        while std::time::Instant::now() < deadline {
            if self.frame_count().is_some_and(|n| n >= want) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The newest `frame n=` count on the diagnostic channel, if there is one.
    fn frame_count(&self) -> Option<u64> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(&self.stderr_path).ok()?;
        let len = f.metadata().ok()?.len();
        let back = len.min(8192);
        f.seek(SeekFrom::Start(len - back)).ok()?;
        let mut buf = String::new();
        f.take(back).read_to_string(&mut buf).ok();
        buf.rsplit("frame n=")
            .nth(0)
            .filter(|_| buf.contains("frame n="))
            .and_then(|rest| {
                rest.split(|c: char| !c.is_ascii_digit())
                    .next()
                    .filter(|d| !d.is_empty())
                    .and_then(|d| d.parse().ok())
            })
    }
}

impl Session {
    /// **Has the application gone?**
    pub fn has_exited(&self) -> Result<bool> {
        Ok(self.child.borrow_mut().try_wait()?.is_some())
    }
}

/// The launched application: a std child on the operator's desktop, or a
/// [`sys::DesktopChild`] on the private station's desktop under `--no-input`.
enum AppChild {
    Std(Child),
    Station(sys::DesktopChild),
}

impl AppChild {
    fn spawn(mut cmd: Command, stderr: std::fs::File) -> std::io::Result<Self> {
        if let Some(desktop) = sys::station_desktop() {
            return sys::spawn_on_desktop(&cmd, desktop, &stderr).map(Self::Station);
        }
        cmd.stderr(Stdio::from(stderr));
        cmd.stdout(Stdio::null());
        cmd.stdin(Stdio::null());
        cmd.spawn().map(Self::Std)
    }

    fn id(&self) -> u32 {
        match self {
            Self::Std(c) => c.id(),
            Self::Station(c) => c.id(),
        }
    }

    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        match self {
            Self::Std(c) => c.try_wait(),
            Self::Station(c) => c.try_wait(),
        }
    }

    fn kill(&mut self) -> std::io::Result<()> {
        match self {
            Self::Std(c) => c.kill(),
            Self::Station(c) => c.kill(),
        }
    }

    fn wait(&mut self) -> std::io::Result<ExitStatus> {
        match self {
            Self::Std(c) => c.wait(),
            Self::Station(c) => c.wait(),
        }
    }
}

impl Drop for Session {
    /// Kill the child on every path — normal return, early error, or panic.
    ///
    /// See the module docs: the alternative left an invisible window
    /// consuming the operator's pointer input, twice in one session.
    fn drop(&mut self) {
        let mut child = self.child.borrow_mut();
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Is the binary older than the sources? Returns the complaint, or `None`.
pub fn staleness_complaint(exe: &Path, source_root: &Path) -> Option<String> {
    staleness_complaint_among(exe, &[source_root.to_path_buf()])
}

/// [`staleness_complaint`] over several source trees: the binary is stale when
/// any `.rs` or `.toml` under any root is newer than it.
pub fn staleness_complaint_among(exe: &Path, roots: &[PathBuf]) -> Option<String> {
    let exe_time = std::fs::metadata(exe).ok()?.modified().ok()?;
    let (path, t) = newest_source(roots)?;
    if t <= exe_time {
        return None;
    }
    Some(stale_message(exe, &path, t, exe_time))
}

/// The newest `.rs` or `.toml` under `roots`, skipping `target/`.
fn newest_source(roots: &[PathBuf]) -> Option<(PathBuf, std::time::SystemTime)> {
    let mut newest: Option<(PathBuf, std::time::SystemTime)> = None;
    let mut stack = roots.to_vec();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                // `target/` is build output; its timestamps are always newer
                // than the binary and would make this gate fire on every run.
                if path.file_name().is_some_and(|n| n == "target") {
                    continue;
                }
                stack.push(path);
                continue;
            }
            let is_source = path.extension().is_some_and(|e| e == "rs" || e == "toml");
            if !is_source {
                continue;
            }
            if let Ok(t) = entry.metadata().and_then(|m| m.modified())
                && newest.as_ref().is_none_or(|(_, best)| t > *best)
            {
                newest = Some((path, t));
            }
        }
    }

    newest
}

fn stale_message(
    exe: &Path,
    path: &Path,
    t: std::time::SystemTime,
    exe_time: std::time::SystemTime,
) -> String {
    // The GAP, in words, rather than two `SystemTime` debug prints.
    //
    let behind = t.duration_since(exe_time).map_or_else(
        |_| "an unmeasurable amount".to_owned(),
        |d| {
            let secs = d.as_secs();
            if secs <= 90 {
                format!("{secs} second(s)")
            } else if secs <= 5400 {
                format!("{} minute(s)", secs / 60)
            } else {
                format!("{} hour(s) {} minute(s)", secs / 3600, (secs % 3600) / 60)
            }
        },
    );
    format!(
        "STALE BINARY — refusing to run.\n  binary : {}\n  newest : {}\n\nThe source is \
         {behind} newer than the binary.\n\nThe traces you are about to collect would describe \
         code that is NOT the code you just wrote, and a missing trace looks exactly like a \
         broken feature.\n\n  cargo build --release\n\nPass --allow-stale only if you intend \
         to drive the older build.",
        exe.display(),
        path.display(),
    )
}

#[cfg(test)]
mod fitted_origin_tests {
    use super::{SAFE_ORIGIN_X, fitted_origin_x};

    #[test]
    fn a_window_that_fits_keeps_the_safe_origin() {
        assert_eq!(fitted_origin_x(1400, 0, 3440), SAFE_ORIGIN_X);
    }

    #[test]
    fn a_window_too_wide_for_the_rest_slides_left() {
        assert_eq!(fitted_origin_x(1400, 0, 1920), 1920 - 1400 - 16);
    }

    #[test]
    fn a_window_as_wide_as_the_desktop_starts_at_its_edge() {
        assert_eq!(fitted_origin_x(1920, 0, 1920), 0);
        assert_eq!(fitted_origin_x(1920, -1920, 1920), -1920);
    }
}

#[cfg(test)]
mod staleness_tests {
    use super::staleness_complaint_among;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    fn file_at(path: &Path, secs: u64) {
        std::fs::write(path, "x").unwrap();
        let f = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
            .unwrap();
    }

    /// A source newer than the binary in the SECOND root is found; with that
    /// root left out, the same tree answers fresh. A crate missing from the
    /// list of roots is exactly this second case.
    #[test]
    fn a_newer_source_in_any_root_makes_the_binary_stale() {
        let dir = std::env::temp_dir().join(format!("ui-verify-core-stale-{}", std::process::id()));
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let exe = dir.join("ui-verify.exe");
        file_at(&exe, 2_000_000_000);
        file_at(&a.join("old.rs"), 1_000_000_000);
        file_at(&b.join("new.rs"), 2_000_000_100);
        let only_a = staleness_complaint_among(&exe, std::slice::from_ref(&a));
        let both = staleness_complaint_among(&exe, &[a, b]);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(only_a, None);
        assert!(both.is_some_and(|m| m.contains("new.rs")));
    }
}
