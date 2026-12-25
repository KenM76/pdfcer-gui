//! Two windows sharing the clipboard: launching each off the desktop with its
//! clipboard captured to a directory, and the Edit tab's clipboard commands.

use crate::checks::driving::{self, SHELL_DIAG_ENV};
use crate::checks::{CheckContext, CheckReport};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

/// Where each window is placed: off the desktop.
const OFFSCREEN: &str = "-4200,-4200,1400,900";
/// Where the app writes what it puts on the clipboard.
pub const CAPTURE_ENV: &str = "PDFCER_DIAG_CLIPBOARD_DIR"; // ui-text-exempt: an environment variable name
const MODE: &str = "edit"; // ui-text-exempt: a ribbon mode id
const TAB: &str = "clipboard"; // ui-text-exempt: a ribbon tab id
/// The capture file the copy writes for the private format, by suffix.
pub const CLIP_FILE: &str = "-pdfcer_gui_ObjectClip.bin"; // ui-text-exempt: a capture file name

/// The size of the private-format capture file, when there is one.
pub fn clip_file_len(dir: &std::path::Path) -> Option<u64> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(std::result::Result::ok)
        .find(|e| e.file_name().to_string_lossy().ends_with(CLIP_FILE))
        .and_then(|e| e.metadata().ok())
        .map(|m| m.len())
}

/// Edit mode, then the Clipboard tab.
pub fn to_edit_tab(session: &Session, pointer: &ScriptedPointer, ui_rect: &str) -> Result<()> {
    driving::click_mode_segment(session, pointer, ui_rect, MODE)?;
    crate::checks::shared::click_tab(session, pointer, ui_rect, TAB)
}

/// Click `name` on the band, following it into a collapsed group.
pub fn click(
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    name: &str,
) -> Result<()> {
    let Some(item) = driving::declared_or_in_overflow(session, pointer, ui_rect, name)? else {
        return Err(Error::new(format!(
            "the Edit tab declares no `{name}`, on the band or in a collapsed group."
        )));
    };
    crate::input::Click::click_rect(pointer, session, item)?;
    session.settle(30);
    Ok(())
}

/// Launch a copy of `fixture` off the desktop, capturing its clipboard to `dir`;
/// `role` names the artifacts.
pub fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    dir: &std::path::Path,
    fixture: &str,
    role: &str,
) -> Result<(Session, ScriptedPointer)> {
    let exe = ctx
        .resolve_exe()
        .ok_or_else(|| Error::new("no binary to drive. Pass --exe."))?;
    let viewport_env = ctx
        .profile
        .viewport_env
        .ok_or_else(|| Error::new("the profile has no viewport variable."))?;
    let source = driving::repo_fixture(fixture, "It is checked in.")?;
    let doc = ctx.out(&format!("cross-window-{role}.pdf"));
    std::fs::copy(&source, &doc).map_err(|e| Error::new(format!("copying {fixture}: {e}")))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("cross-window-{role}.trace.txt")));
    spec.pdf = Some(doc);
    for (k, v) in [
        (ctx.profile.diag_env.0, ctx.profile.diag_env.1),
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
    ] {
        spec.env.push((k.to_owned(), v.to_owned()));
    }
    spec.env
        .push((CAPTURE_ENV.to_owned(), dir.display().to_string()));
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(
        &mut spec,
        ctx.out(&format!("cross-window-{role}.pointer.txt")),
    )?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.note(format!("{role} window: pid {}", session.pid()));
    session.settle(40);
    Ok((session, pointer))
}
