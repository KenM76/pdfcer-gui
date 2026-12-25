//! Small helpers many checks share: counting invocations and selection from
//! the trace, resolving the binary, and locating engine fixtures.

use crate::checks::driving::{
    INVOKE_EVENT, ITEM_PREFIX, declared, declared_names, list, list_str, shell_trace,
};
use crate::error::{Error, Result};
use crate::geom::LRect;
use crate::input::Click;
use crate::launch::Session;
use crate::trace::Trace;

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

/// Locate a declared control and refuse a degenerate rectangle.
fn control(trace: &Trace, ui_rect: &str, name: &str) -> Result<LRect> {
    let rect = declared(trace, ui_rect, name).ok_or_else(|| {
        Error::new(format!(
            "the active tab publishes its controls' rects and none of them is `{name}`. This \
             build does not have that command on that tab — check `shell::manifest` and \
             `shell::commands`. Controls declared: {}.",
            list(&declared_names(trace, ui_rect, ITEM_PREFIX))
        ))
    })?;
    if !rect.is_substantial() {
        return Err(Error::new(format!(
            "`{name}` was declared at {rect:?}, which has no usable area. A click aimed at a \
             degenerate rectangle proves nothing."
        )));
    }
    Ok(rect)
}

/// Click a band control and confirm the **shell** reported the invoke.
pub fn click_command(
    session: &Session,
    driver: &impl Click,
    ui_rect: &str,
    (region, id): (&str, &str),
    settle: u32,
) -> Result<()> {
    let rect = control(&session.trace()?, ui_rect, region)?;
    let before = invokes(session, id)?;
    driver.click_rect(session, rect)?;
    session.settle(settle);
    if invokes(session, id)? <= before {
        return Err(Error::new(format!(
            "`{region}` DID NOT TAKE THE CLICK: it was declared at {rect:?} and the click produced \
             no `{INVOKE_EVENT} id={id}`. A document with pages is open, so a greyed control is \
             the wrong reading for a `doc.open`/`doc.pages` gate. Commands the shell reported \
             invoked this run: {}.",
            list_str(
                &shell_trace(session)?
                    .events(INVOKE_EVENT)
                    .filter_map(|l| l.get("id"))
                    .collect::<Vec<&str>>()
            )
        )));
    }
    Ok(())
}
