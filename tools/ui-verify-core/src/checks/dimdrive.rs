//! Shared off-screen driving: launch a fixture with a ribbon invoke, press a
//! declared region, click a page point, pick a colour in a swatch's picker. The ce dimension checks use
//! `fixtures/dimension-scaled.pdf` through [`run`]; others name theirs through
//! [`run_on`].

use super::scripteddrive::at_fraction;
use crate::checks::driving::{SHELL_DIAG_ENV, declared_in, repo_fixture};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry, WindowPoint};
use crate::error::{Error, Result};
use crate::geom::LRect;
use crate::input::Click;
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;

pub const OFFSCREEN: &str = "-4200,-4200,1400,1000";
pub const FIXTURE: &str = "dimension-scaled.pdf";
pub const METHOD: &str = "Rebuild it with `python fixtures/dimension-scaled.PROVENANCE.py`.";
pub const PAGE: PageGeometry = PageGeometry {
    width_pt: 400.0,
    height_pt: 300.0,
};

/// A checked-in fixture, how to rebuild it, and its page size.
pub struct Fixture {
    pub file: &'static str,
    pub method: &'static str,
    pub page: PageGeometry,
}

const DIMENSION_SCALED: Fixture = Fixture {
    file: FIXTURE,
    method: METHOD,
    page: PAGE,
};

pub type Body =
    fn(&CheckContext, &mut CheckReport, &Session, &ScriptedPointer) -> Result<Option<String>>;

pub fn run(
    check: &dyn Check,
    ctx: &CheckContext,
    invoke: &str,
    stem: &str,
    body: Body,
) -> CheckReport {
    run_on(check, ctx, &DIMENSION_SCALED, invoke, stem, body)
}

pub fn run_on(
    check: &dyn Check,
    ctx: &CheckContext,
    fixture: &Fixture,
    invoke: &str,
    stem: &str,
    body: Body,
) -> CheckReport {
    run_on_with(check, ctx, fixture, invoke, stem, &[], body)
}

/// [`run_on`], with `env` added to the launch's environment.
pub fn run_on_with(
    check: &dyn Check,
    ctx: &CheckContext,
    fixture: &Fixture,
    invoke: &str,
    stem: &str,
    env: &[(&str, String)],
    body: Body,
) -> CheckReport {
    let mut report = CheckReport::new(check.name(), check.defect());
    let launched = launch_with(ctx, &mut report, fixture, invoke, stem, env);
    let driven = launched.and_then(|(session, pointer)| {
        let outcome = body(ctx, &mut report, &session, &pointer);
        let parked = pointer.gone(&session);
        match outcome? {
            Some(failure) => Ok(Some(failure)),
            None => parked.map(|_| None),
        }
    });
    match driven {
        Ok(Some(failure)) => report.fail(failure),
        Ok(None) => report.pass(),
        Err(why) => report.from_error(&why),
    }
}

/// Copy `fixture` to the scratch folder and launch it off-screen with the
/// ribbon `invoke`, the diagnostic trace, and `env`.
pub fn launch_with(
    ctx: &CheckContext,
    report: &mut CheckReport,
    fixture: &Fixture,
    invoke: &str,
    stem: &str,
    env: &[(&str, String)],
) -> Result<(Session, ScriptedPointer)> {
    let doc = ctx.out(&format!("{stem}.pdf"));
    std::fs::copy(repo_fixture(fixture.file, fixture.method)?, &doc)
        .map_err(|e| Error::new(format!("copying {}: {e}", fixture.file)))?;
    launch_path(ctx, report, doc, invoke, stem, env)
}

/// [`launch_with`] on the file at `doc` itself, which the session may write.
pub fn launch_path(
    ctx: &CheckContext,
    report: &mut CheckReport,
    doc: std::path::PathBuf,
    invoke: &str,
    stem: &str,
    env: &[(&str, String)],
) -> Result<(Session, ScriptedPointer)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(doc);
    for (k, v) in [
        (ctx.profile.diag_env.0, ctx.profile.diag_env.1),
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
        ("PDFCER_DIAG_INVOKE", invoke),
    ] {
        spec.env.push((k.to_owned(), v.to_owned()));
    }
    for (k, v) in env {
        spec.env.push(((*k).to_owned(), v.clone()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out(&format!("{stem}.pointer.txt")))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!("launched as pid {}", session.pid()));
    session.settle(60);
    Ok((session, pointer))
}

pub fn ui_rect_event(ctx: &CheckContext) -> Result<&'static str> {
    ctx.profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))
}

/// Click `region` where it was last declared; an error naming it when it is not.
pub fn press(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
) -> Result<()> {
    let (rect, vp) =
        declared_in(&session.trace()?, ui_rect_event(ctx)?, region).ok_or_else(|| {
            Error::new(format!(
                "`{region}` was never declared. Trace: {}.",
                session.trace_path().display()
            ))
        })?;
    pointer.click_in(session, vp.as_deref(), WindowPoint::centre_of(rect))?;
    session.settle(30);
    Ok(())
}

/// [`press`] `region` after wheeling inside the region `pane` until it lies
/// wholly within it; an error when twelve turns do not bring it in.
pub fn press_in_pane(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    pane: &str,
) -> Result<()> {
    let event = ui_rect_event(ctx)?;
    let find = |name: &str| -> Result<(LRect, Option<String>)> {
        declared_in(&session.trace()?, event, name).ok_or_else(|| {
            Error::new(format!(
                "`{name}` was never declared. Trace: {}.",
                session.trace_path().display()
            ))
        })
    };
    for _ in 0..12 {
        let (outer, vp) = find(pane)?;
        if outer.contains_rect(find(region)?.0) {
            return press(ctx, session, pointer, region);
        }
        pointer.wheel_in(session, vp.as_deref(), WindowPoint::centre_of(outer), -3.0)?;
        session.settle(12);
    }
    Err(Error::new(format!(
        "twelve wheel turns in `{pane}` never brought `{region}` into it. Trace: {}.",
        session.trace_path().display()
    )))
}

/// Press `opener` (a dock tab or a folded heading) when `region` has not been drawn yet.
pub fn reveal(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    opener: &str,
) -> Result<()> {
    if declared_in(&session.trace()?, ui_rect_event(ctx)?, region).is_none() {
        press(ctx, session, pointer, opener)?;
    }
    Ok(())
}

/// Click `at` (page points) on page 1 of `dimension-scaled.pdf`.
pub fn click_page(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    at: (f64, f64),
) -> Result<()> {
    click_on(ctx, session, pointer, &DIMENSION_SCALED, 0, at)
}

/// Click `at` (page points) on page index `page` of `fixture`, through the
/// current canvas mapping.
pub fn click_on(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    fixture: &Fixture,
    page: usize,
    at: (f64, f64),
) -> Result<()> {
    let mapping =
        CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, fixture.page, page)?;
    let point = mapping.doc_to_window(DocPoint::new(page, at.0, at.1))?;
    pointer.hover(session, point)?;
    session.settle(10);
    pointer.click(session, point)?;
    session.settle(20);
    Ok(())
}

/// Open ribbon tab `tab` if `item` is not drawn, then click `item`, on the
/// tab or in its overflow.
pub fn press_on_tab(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    item: &str,
    tab: &str,
) -> Result<()> {
    let ui_rect = ui_rect_event(ctx)?;
    reveal(ctx, session, pointer, item, tab)?;
    let found = crate::checks::driving::declared_or_in_overflow(session, pointer, ui_rect, item)?
        .ok_or_else(|| {
        Error::new(format!(
            "no `{item}` on `{tab}` or in its overflow. Trace: {}.",
            session.trace_path().display()
        ))
    })?;
    pointer.click_rect(session, found)?;
    session.settle(40);
    Ok(())
}

/// Open the swatch at `region`, pick inside its picker, close it.
pub fn pick_colour(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    picker: &str,
) -> Result<Option<String>> {
    into_view(ctx, session, pointer, region)?;
    press(ctx, session, pointer, region)?;
    let Some((rect, vp)) = declared_in(&session.trace()?, ui_rect_event(ctx)?, picker) else {
        return Ok(Some(format!(
            "`{region}` was pressed and no picker opened (`{picker}`). Trace: {}.",
            session.trace_path().display()
        )));
    };
    // The lower part is the saturation/value square; the top holds the
    // preview button, which opens a nested popup.
    pointer.click_in(session, vp.as_deref(), at_fraction(rect, 0.35, 0.80))?;
    session.settle(16);
    // The close is the commit: `colourpick::show` answers on the frame it closes.
    pointer.key(session, vp.as_deref(), "Escape", None)?;
    session.settle(40);
    Ok(None)
}

/// Opens the picker on `region`, presses its space tab `tab`, and closes it:
/// a tab switch alone is a commit. `Some(failure)` when the tab is not drawn.
pub fn pick_space(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    tab: &str,
) -> Result<Option<String>> {
    into_view(ctx, session, pointer, region)?;
    press(ctx, session, pointer, region)?;
    let Some((_, vp)) = declared_in(&session.trace()?, ui_rect_event(ctx)?, tab) else {
        return Ok(Some(format!(
            "`{region}`'s picker opened with no `{tab}` tab. Trace: {}.",
            session.trace_path().display()
        )));
    };
    press(ctx, session, pointer, tab)?;
    pointer.key(session, vp.as_deref(), "Escape", None)?;
    session.settle(40);
    Ok(None)
}

/// The Properties tab's body, where the wheel is aimed.
const PANEL_BODY: &str = "dock.body.file.properties";
/// How many wheel steps to spend bringing a row into view.
const SCROLL_NOTCHES: usize = 12;

/// Wheel the Properties panel until `region` is on screen; the section sits
/// below the object's geometry rows, under the fold of an off-screen window.
pub fn into_view(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
) -> Result<()> {
    into_view_of(ctx, session, pointer, region, PANEL_BODY)
}

/// Wheel over the scrolling region `body` until `region` is on screen.
pub fn into_view_of(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    body: &str,
) -> Result<()> {
    let ui_rect = ui_rect_event(ctx)?;
    for _ in 0..SCROLL_NOTCHES {
        let trace = session.trace()?;
        if declared_in(&trace, ui_rect, region).is_some() {
            return Ok(());
        }
        let Some((under, vp)) = declared_in(&trace, ui_rect, body) else {
            break;
        };
        pointer.wheel_in(session, vp.as_deref(), WindowPoint::centre_of(under), -3.0)?;
        session.settle(15);
    }
    Ok(())
}

/// `stroke-style-shown`: what the Line and opacity section displays.
const STYLE_SHOWN: &str = "stroke-style-shown"; // ui-text-exempt: a trace event name, never displayed

/// Click `region`, replace its text with `text`, and press Enter.
pub fn type_into(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    region: &str,
    text: &str,
) -> Result<()> {
    into_view(ctx, session, pointer, region)?;
    let vp = declared_in(&session.trace()?, ui_rect_event(ctx)?, region).and_then(|(_, vp)| vp);
    press(ctx, session, pointer, region)?;
    pointer.key(session, vp.as_deref(), "A", Some("ctrl"))?;
    pointer.type_text(session, vp.as_deref(), text)?;
    pointer.key(session, vp.as_deref(), "Enter", None)?;
    session.settle(40);
    Ok(())
}

/// The last `stroke-style-shown` line after trace line `mark`, or a token
/// saying there was none, which every caller's assertion then rejects.
pub fn shown_since(session: &Session, mark: usize) -> Result<String> {
    Ok(session
        .trace()?
        .last_after(STYLE_SHOWN, mark)
        .map_or_else(|| format!("<no {STYLE_SHOWN} line>"), |l| l.raw.clone()))
}

/// `annot-select`: what a click selected.
pub const SELECTED: &str = "annot-select"; // ui-text-exempt: a trace event name, never displayed
/// The fixture's dimension runs (100,150)→(300,150) with a 30 pt standoff,
/// whose side is the engine's; both candidates for its line, left of centre.
const LINE_CANDIDATES: [(f64, f64); 2] = [(130.0, 180.0), (130.0, 120.0)];

/// The last `annot-select` after `mark` names a ce dimension.
pub fn selected_after(session: &Session, mark: usize) -> Result<Option<String>> {
    Ok(session
        .trace()?
        .last_after(SELECTED, mark)
        .filter(|l| l.get("kind") == Some("CeDimension"))
        .map(|l| l.raw.clone()))
}

/// Select the dimension by its line; the window y of the line click.
pub fn select_by_line(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<f32> {
    for at in LINE_CANDIDATES {
        let mark = session.trace()?.mark();
        click_page(ctx, session, pointer, at)?;
        if selected_after(session, mark)?.is_some() {
            let mapping =
                CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, PAGE, 0)?;
            return Ok(mapping.doc_to_window(DocPoint::new(0, at.0, at.1))?.y());
        }
    }
    Err(Error::new(format!(
        "a click on either side of the fixture's ce dimension at 30 pt selected nothing, so the \
         Select tool is not armed or the fixture changed. Trace: {}.",
        session.trace_path().display()
    )))
}

/// The plain region event [`drew_after`] reads.
const DREW_RECT: &str = "ui-rect"; // ui-text-exempt: a trace event name, never displayed

/// Whether a `ui-rect` named `region` was traced after `mark`. The feature's
/// own surface missing is a FAIL; [`press`] alone would report it as a
/// harness error, which the runner files as a SKIP.
pub fn drew_after(session: &Session, region: &str, mark: usize) -> Result<bool> {
    let trace = session.trace()?;
    Ok(trace
        .events(DREW_RECT)
        .any(|l| l.lineno > mark && l.get("name") == Some(region)))
}
