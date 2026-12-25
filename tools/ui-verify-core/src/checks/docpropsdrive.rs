//! Launching on a repository fixture off the desktop with a command run on
//! opening, by default Document properties.

use crate::checks::driving::{SHELL_DIAG_ENV, repo_fixture};
use crate::checks::{CheckContext, CheckReport};
use crate::error::{Error, Result};
use crate::launch::{LaunchSpec, Session};

pub const OFFSCREEN: &str = "-4200,-4200,1200,1350";
pub const INVOKE: &str = "file.document_properties";

/// Launch on `fixtures/<fixture>` with Document properties open, off the
/// desktop. `method` says how to rebuild a missing fixture; `stem` names the
/// trace.
pub fn launch_on(
    ctx: &CheckContext,
    report: &mut CheckReport,
    fixture: &str,
    method: &str,
    stem: &str,
) -> Result<Session> {
    launch_invoking(ctx, report, (fixture, method), stem, INVOKE)
}

/// [`launch_on`] with `invoke` run on opening instead of Document properties.
pub fn launch_invoking(
    ctx: &CheckContext,
    report: &mut CheckReport,
    (fixture, method): (&str, &str),
    stem: &str,
    invoke: &str,
) -> Result<Session> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(repo_fixture(fixture, method)?);
    for (k, v) in [
        (ctx.profile.diag_env.0, ctx.profile.diag_env.1),
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
        ("PDFCER_DIAG_INVOKE", invoke),
    ] {
        spec.env.push((k.to_owned(), v.to_owned()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.note(format!("launched as pid {}", session.pid()));
    session.settle(60);
    Ok(session)
}
