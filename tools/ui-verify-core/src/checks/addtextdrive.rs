//! Launching on a PDF with Add text armed, off the desktop, behind a scripted
//! pointer, and pressing a declared region in its own viewport.

use crate::checks::driving::{SHELL_DIAG_ENV, declared_in, declared_names, list};
use crate::checks::{CheckContext, CheckReport};
use crate::coords::WindowPoint;
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

pub const INVOKE: &str = "mode.edit,edit.add_text"; // ui-text-exempt: command ids, never displayed
/// Off the desktop, so no OS input can reach it and none of his is taken.
pub const OFFSCREEN: &str = "-4200,-4200,1400,900";

/// Launch on `pdf` with Add text armed, off the desktop; `stem` names the
/// trace and pointer files.
pub fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    pdf: &std::path::Path,
    stem: &str,
) -> Result<(Session, ScriptedPointer)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(pdf.to_path_buf());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.env
        .push((viewport_env.to_owned(), OFFSCREEN.to_owned()));
    spec.env
        .push(("PDFCER_DIAG_INVOKE".to_owned(), INVOKE.to_owned()));
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out(&format!("{stem}.pointer.txt")))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!("launched as pid {}", session.pid()));
    session.settle(45);
    Ok((session, pointer))
}

/// Click a declared region at its centre, in its own viewport.
pub fn press(
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    region: &str,
) -> Result<()> {
    let trace = session.trace()?;
    let (rect, viewport) = declared_in(&trace, ui_rect, region).ok_or_else(|| {
        let prefix = region.rsplit_once('.').map_or(region, |(head, _)| head);
        Error::new(format!(
            "no `{region}` region. Declared under `{prefix}`: {}.",
            list(&declared_names(&trace, ui_rect, prefix))
        ))
    })?;
    pointer.click_in(session, viewport.as_deref(), WindowPoint::centre_of(rect))?;
    session.settle(20);
    Ok(())
}
