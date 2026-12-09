//! Small helpers many checks share: counting invocations and selection from
//! the trace, resolving the binary, and locating engine fixtures.

use crate::checks::driving::{INVOKE_EVENT, shell_trace};
use crate::error::{Error, Result};
use crate::launch::Session;

/// How many times the shell has reported command `id` invoked.
pub fn invokes(session: &Session, id: &str) -> Result<usize> {
    Ok(shell_trace(session)?
        .events(INVOKE_EVENT)
        .filter(|l| l.get("id") == Some(id))
        .count())
}

/// The selection size the last `canvas` line reported; 0 before any.
pub fn selection_count(session: &Session) -> Result<usize> {
    Ok(session
        .trace()?
        .events("canvas") // ui-text-exempt: a trace event name
        .last()
        .and_then(|l| l.get_usize("sel"))
        .unwrap_or(0))
}

/// The binary to drive, or an error saying how to name one.
pub fn resolve_exe(ctx: &crate::checks::CheckContext) -> Result<std::path::PathBuf> {
    ctx.resolve_exe().ok_or_else(|| {
        Error::new(format!(
            "no binary to drive. Pass --exe, or build the profile's default at {}.",
            ctx.profile.default_exe
        ))
    })
}

/// A fixture under the engine repository's synthetic corpus, if present.
pub fn engine_fixture(rel: &str) -> Option<std::path::PathBuf> {
    let path = std::path::Path::new("D:/Dev/pdfcer/fixtures/synthetic").join(rel);
    path.is_file().then_some(path)
}

/// A launch of `exe` on `pdf` with both diagnostic traces on, tracing to `trace`.
pub fn spec_for(
    ctx: &crate::checks::CheckContext,
    exe: &std::path::Path,
    pdf: &std::path::Path,
    trace: &str,
) -> crate::launch::LaunchSpec {
    let mut spec = crate::launch::LaunchSpec::new(exe, ctx.out(trace));
    spec.pdf = Some(pdf.to_path_buf());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    let shell = crate::checks::driving::SHELL_DIAG_ENV;
    spec.env.push((shell.0.to_owned(), shell.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    spec
}

/// A screenshot saved as `name`, kept as an artifact, and loaded.
pub fn shot(
    ctx: &crate::checks::CheckContext,
    report: &mut crate::report::CheckReport,
    session: &Session,
    pointer: &crate::input::scripted::ScriptedPointer,
    name: &str,
) -> Result<crate::image::Image> {
    let path = ctx.out(name);
    pointer.screenshot(session, &path)?;
    report.artifact(path.clone());
    crate::image::Image::load_png(&path)
}
