//! Small helpers many checks share: counting invocations and selection from
//! the trace, resolving the binary, locating engine fixtures, clicking a tab or
//! a band command, and aiming at a document point.

use crate::checks::CheckContext;
use crate::checks::driving::{
    INVOKE_EVENT, ITEM_PREFIX, declared, declared_names, list, list_str, shell_trace,
};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry, WindowPoint};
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
             build does not have that command on that tab — check `pdfcer_gui_chrome::manifest` and \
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

/// A document point in window-logical points, for the scripted pointer; refuses
/// a point on a page the canvas is not showing.
pub fn aim_window(
    ctx: &CheckContext,
    session: &Session,
    page: PageGeometry,
    at: DocPoint,
) -> Result<WindowPoint> {
    let trace = session.trace()?;
    let shown = trace
        .last(ctx.profile.vocab.canvas_event)
        .and_then(|l| l.get_usize("page"));
    if shown != Some(at.page) {
        return Err(Error::new(format!(
            "the canvas is showing page {}, and this check's point is on page {}. Converting a \
             document point against another page's rect would put it somewhere plausible and \
             wrong.",
            shown.map_or_else(|| "an unreported index".to_owned(), |p| (p + 1).to_string()),
            at.page + 1
        )));
    }
    let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, page, at.page)?;
    mapping.doc_to_window(at)
}

/// Click a tab by id.
pub fn click_tab(
    session: &Session,
    driver: &impl crate::input::Click,
    ui_rect: &str,
    tab: &str,
) -> Result<()> {
    let region = format!("ribbon.tab.{tab}");
    let trace = session.trace()?;
    let rect = crate::checks::driving::declared(&trace, ui_rect, &region).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{region}` region. Tabs it did declare: {}. \
             If `{region}` is missing while Read mode is selected, that is the finding rather \
             than a harness problem: the command would be unreachable in the mode the operator \
             asked for it in.",
            crate::checks::driving::list(&crate::checks::driving::declared_names(
                &trace,
                ui_rect,
                "ribbon.tab."
            ))
        ))
    })?;
    let before = crate::checks::driving::shell_trace(session)?
        .events(crate::checks::driving::TAB_EVENT)
        .filter(|l| l.get("tab") == Some(tab))
        .count();
    driver.click_rect(session, rect)?;
    session.settle(12);
    let after = crate::checks::driving::shell_trace(session)?
        .events(crate::checks::driving::TAB_EVENT)
        .filter(|l| l.get("tab") == Some(tab))
        .count();
    if after <= before {
        return Err(Error::new(format!(
            "the click on `{region}` produced no new `{} tab={tab}` line.",
            crate::checks::driving::TAB_EVENT
        )));
    }
    Ok(())
}

/// Click a ribbon band control by command id, and confirm the shell saw it.
pub fn click_band_item(
    session: &Session,
    driver: &impl crate::input::Click,
    ui_rect: &str,
    id: &str,
) -> Result<()> {
    let region = format!("{}{id}", crate::checks::driving::ITEM_PREFIX);
    let trace = session.trace()?;
    let rect = crate::checks::driving::declared(&trace, ui_rect, &region).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{region}` region, so `{id}` has no control to click. \
             Band controls it did declare: {}.",
            crate::checks::driving::list(&crate::checks::driving::declared_names(
                &trace,
                ui_rect,
                crate::checks::driving::ITEM_PREFIX
            ))
        ))
    })?;
    if !rect.is_substantial() {
        return Err(Error::new(format!(
            "`{region}` was declared at {rect:?}, which has no usable area to click."
        )));
    }
    let before = crate::checks::driving::shell_trace(session)?
        .events(crate::checks::driving::INVOKE_EVENT)
        .filter(|l| l.get("id") == Some(id))
        .count();
    driver.click_rect(session, rect)?;
    session.settle(16);
    let after = crate::checks::driving::shell_trace(session)?
        .events(crate::checks::driving::INVOKE_EVENT)
        .filter(|l| l.get("id") == Some(id))
        .count();
    if after <= before {
        return Err(Error::new(format!(
            "the click on `{region}` produced no new `{} id={id}` line, so no click reached the \
             ribbon and nothing after it would mean anything. Trace: {}.",
            crate::checks::driving::INVOKE_EVENT,
            session.trace_path().display()
        )));
    }
    Ok(())
}

/// Click a region the *application* declared (a dialog control), by name.
pub fn click_region(
    session: &Session,
    driver: &crate::input::Driver,
    ui_rect: &str,
    name: &str,
) -> Result<()> {
    let trace = session.trace()?;
    let rect = application_region(&trace, ui_rect, name)?;
    // `frame_of`, never `session.frame()`: a dialog is its own viewport.
    driver.click_at(
        crate::checks::driving::frame_of(session, &trace, ui_rect, name)?.declared_center(rect),
    )?;
    session.settle(12);
    Ok(())
}

/// [`click_region`] through the scripted pointer, in the viewport the region
/// was declared in.
pub fn click_region_in(
    session: &Session,
    pointer: &crate::input::scripted::ScriptedPointer,
    ui_rect: &str,
    name: &str,
) -> Result<()> {
    let trace = session.trace()?;
    let rect = application_region(&trace, ui_rect, name)?;
    let viewport = crate::checks::driving::declared_in(&trace, ui_rect, name).and_then(|(_, v)| v);
    pointer.click_in(session, viewport.as_deref(), WindowPoint::centre_of(rect))?;
    session.settle(12);
    Ok(())
}

/// The rect `name` was last declared at, refused when absent or arealess.
fn application_region(
    trace: &crate::trace::Trace,
    ui_rect: &str,
    name: &str,
) -> Result<crate::geom::LRect> {
    let prefix = name.split_inclusive(['-', '.']).next().unwrap_or(name);
    let rect = crate::checks::driving::declared(trace, ui_rect, name).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{name}` region. Regions it did declare beginning \
             `{prefix}`: {}.",
            crate::checks::driving::list(&crate::checks::driving::declared_names(
                trace, ui_rect, prefix
            ))
        ))
    })?;
    if !rect.is_substantial() {
        return Err(Error::new(format!(
            "`{name}` was declared at {rect:?}, which has no usable area to click."
        )));
    }
    Ok(rect)
}

/// Click a ribbon tab, then the item on it, following it into the overflow if
/// the group has collapsed.
pub fn open_from_tab(
    session: &Session,
    driver: &impl crate::input::Click,
    ui_rect: &str,
    tab: &str,
    item: &str,
) -> Result<()> {
    let trace = session.trace()?;
    let tab_region =
        crate::checks::driving::declared(&trace, ui_rect, &format!("ribbon.tab.{tab}"))
            .ok_or_else(|| {
                Error::new(format!(
                    "no `ribbon.tab.{tab}` region. Tabs declared: {}.",
                    list(&declared_names(&trace, ui_rect, "ribbon.tab."))
                ))
            })?;
    driver.click_rect(session, tab_region)?;
    session.settle(14);
    let found = crate::checks::driving::declared_or_in_overflow(session, driver, ui_rect, item)?
        .ok_or_else(|| {
            Error::new(format!(
                "no `{item}` region on the {tab} tab or in its overflow. Items declared: {}.",
                list(&declared_names(
                    &session.trace().unwrap_or_default(),
                    ui_rect,
                    &format!("ribbon.item.{tab}.")
                ))
            ))
        })?;
    driver.click_rect(session, found)?;
    session.settle(20);
    Ok(())
}

/// The window point at `x`, `y`.
pub fn point(x: f32, y: f32) -> WindowPoint {
    WindowPoint::centre_of(LRect::new(
        crate::geom::Pt::new(x, y),
        crate::geom::Pt::new(x, y),
    ))
}

/// The newest `name` line, waiting up to 30 settles.
pub fn await_line(session: &Session, name: &str) -> Result<Option<crate::trace::TraceLine>> {
    for _ in 0..30 {
        if let Some(line) = session.trace()?.events(name).last() {
            return Ok(Some(line.clone()));
        }
        session.settle(10);
    }
    Ok(None)
}

/// Aim a document point at the canvas as it is laid out **right now**.
pub fn aim(
    ctx: &CheckContext,
    session: &Session,
    page: PageGeometry,
    at: DocPoint,
) -> Result<crate::coords::ScreenPoint> {
    Ok(session
        .frame()?
        .to_screen(aim_window(ctx, session, page, at)?))
}

/// The newest `name` line after `mark` satisfying `ok`, waiting up to 30 settles.
pub fn await_line_where(
    session: &Session,
    name: &str,
    mark: usize,
    ok: impl Fn(&crate::trace::TraceLine) -> bool,
) -> Result<Option<crate::trace::TraceLine>> {
    for _ in 0..30 {
        let trace = session.trace()?;
        if let Some(line) = trace
            .events(name)
            .filter(|l| l.lineno > mark && ok(l))
            .last()
        {
            return Ok(Some(line.clone()));
        }
        session.settle(10);
    }
    Ok(None)
}
