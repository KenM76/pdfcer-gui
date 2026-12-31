# `ui-verify/sys/win32_station` and `win32_spawn`

**Under `--no-input` the application under test runs in a private window
station, so nothing it copies reaches the operator's clipboard.**

## Why a station and not a desktop

The clipboard, its change counter (`GetClipboardSequenceNumber`) and the
registered-format atoms belong to the **window station**, not to the desktop.
An application on a hidden desktop of `WinSta0` still copies over whatever the
operator copied in another program, so a copying check run off-screen while
he works replaces his clipboard.

The alternative, snapshotting his clipboard before a check and restoring it
after, has a race window: he copies during the check and the restore throws
his copy away. The station has no window.

## How it works

1. `main::ClipWatch::isolate` runs before any window exists on the main
   thread and calls `sys::isolate`:
   - `CreateWindowStationW(NULL, ..)`. A standard user cannot create a named
     station; with a NULL name the system names it `Service-0x0-<luid>$`.
   - `CreateDesktopW("Default")` creates in the *process's* station, so the
     process switches to the new station for the call and back after it.
   - `SetThreadDesktop` moves the main thread onto that desktop, so
     `EnumWindows`, `GetClientRect`, `PostMessageW` and the rest reach the
     application's windows. It fails if the thread already owns a window or
     hook.
2. `launch::AppChild::spawn` starts the application with
   `STARTUPINFO.lpDesktop = "<station>\Default"` through
   `sys::spawn_on_desktop`, because `std::process::Command` cannot set it.
   Program, arguments, environment overrides and working directory are read
   back from the configured `Command`; stdin and stdout go to `NUL`, stderr
   to the trace file. Every launch into the station also sets
   `PDFCER_DIAG_EMBED=1` (`launch::STATION_EMBED_VAR`); see the first gotcha.
3. Every harness clipboard call (`with_clipboard`, `clipboard_sequence`,
   `register_format`) runs inside `sys::in_station`, which switches the
   **process** onto the private station for the call. The thread's desktop
   alone does not decide which clipboard a call reaches; the process's
   station does. A format id must be registered in the station the
   application registered it in, or the two disagree about its number.
   The switch is re-entrant through a thread-local flag: `replace_open`
   registers formats inside `with_clipboard`, and a plain mutex around the
   switch deadlocks there.
4. Each run prints
   `clipboard: operator seq A->B, station seq C->D (station desktop ...)`.
   `A == B` is the property this exists for.

`--no-station` turns it off and runs the application on the operator's own
station. It is the falsification control, and the escape hatch if
station creation fails. A failed creation refuses the run (exit 2) and names
the flag; it never falls back silently.

## Gotchas, each with its mechanism

- **No dialog can be an OS window in the station.** `IsWindowVisible` is
  false for every window there: `WS_VISIBLE` is set, but the desktop window
  above it is never shown. eframe 0.35 paints a window it believes invisible
  directly from `ApplicationHandler::new_events`, outside the winit callback
  that holds the event loop; on such a frame `show_viewport_immediate`
  creates no window and egui panics ("the user callback was never called").
  So the launch sets the application's `PDFCER_DIAG_EMBED`, which draws every
  dialog inside the main window. A check whose assertion *is* that a dialog
  is an OS window calls `launch::require_os_dialog_windows` and SKIPs in the
  station, naming `--no-station`: `dialogs_open_in_their_own_window` and
  `closing_the_document_asks_about_its_model_window`. Mechanism and
  measurements: `D:/dev/rag/egui/in_a_private_window_station_every_eframe_window_is_invisible_so_an_immediate_viewport_panics.md`.
  The same eframe path is reached for a minimised root window on a normal
  desktop; a dialog opened while the application is minimised is inferred,
  not driven, to panic the same way.
- **An embedded dialog has other geometry and other key routing, so a check
  calibrated on an OS window can fail on a healthy application.** Drawn
  inside the main window, a dialog's content is the main window's size less
  its title bar, and the pointer script's `move` reaches the root viewport
  only. Each check below adapts instead of skipping:
  - `every_card_switch_is_in_one_window_beside_its_status` rolls the window's
    list to its end and back (`roll_window`): a shorter window clips its last
    row, declined as `ui-rect-clipped`.
  - `the_3d_viewer_opens_walking_with_ghost_on_and_walks_by_keys` rests the
    pointer on the picture before its keys (`over_picture`): an embedded
    viewer takes walking keys only while hovered (`navwalk::walk_keys`).
  - The measure checks drop grid spots on any control drawn over the picture (`on_control`), whose
    tips reach the grid on a short picture and turn the view instead of
    picking. They turn the model to a middle pitch, where the box's top and
    sides are both broad, and add spots where the 7x7 grid falls short: a
    second grid between its spots for the surface measure, and a fine row
    scan for `tube-b`, a fiftieth of the picture wide, for the face measure.
  - `the_3d_viewer_reads_the_light_on_a_surface` re-reads the grid when its
    first spot falls off a picture whose height moved with the footer.
  - `the_model_viewer_zooms_at_the_pointer_and_fills_the_screen` drives its
    zoom, then SKIPs through `launch::require_os_dialog_windows_after`: an
    embedded viewer has no minimise or full-screen control
    (`model3d::window`).
- **Window lookup cannot filter on visibility**, because no window there is
  `IsWindowVisible`. So in station mode
  `sys::find_window_for_pid` and `sys::windows_for_pid` accept a hidden
  top-level window of the pid unless its class is one of
  `win32::HELPER_CLASSES`: the IME windows, `Winit Thread Event Target`
  (0 x 0) and `WglDummy Window`. The last has a client area of about the
  window's size, so the `MIN_CLIENT_PX` gate in `launch` alone does not
  reject it.
- **The station outlives the run.** The NULL-named station is named after the
  logon session, so every run in one logon opens the same station and finds
  the previous run's clipboard on it. `ClipWatch::isolate` empties it first.
  A check that pastes must still copy first.
- **Pixels come from the application, not the screen.** `GetDC(NULL)` on the
  driving thread sees the private desktop, not the monitor. Off-screen checks
  already photograph through `scripteddrive::shot`, the application's own
  frame readback, so nothing changes for them.
- **Other threads stay on the operator's desktop.** Only the main thread is
  moved. A check that makes window calls from a spawned thread reaches the
  operator's desktop, not the application's.

## Verified

Measured by driving the binary, not by unit tests. The figures are in
`OPERATOR_REQUESTS.md` row O470.
