//! `a_stretched_shape_keeps_its_line_weight` — a grip drag that stretches a
//! shape unevenly keeps its line width when the Tool row's *Scale line weight*
//! switch is off, which is how it ships (O468).
//!
//! Driven off the desktop on the grip-gesture fixture: a Shift corner drag
//! (free, so `sx != sy`) on a stroked path. The commit must trace
//! `keep_weight=true`, and the engine's own report must list nothing it
//! scaled anyway: `weight_scaled=0`. A build that passed the engine's default
//! traces `keep_weight=false`, which is how this check fails.

use crate::checks::driving::{self, SHELL_DIAG_ENV, click_mode_segment};
use crate::checks::scripteddrive::{at_fraction, offscreen};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;

const MODE: &str = "edit";
const APPLIED_EVENT: &str = "transform-objects-applied";
const DECLINED_EVENT: &str = "resize-declined";
const OUTLINE_REGION: &str = "canvas.selection-outline";
/// Grip travel as fractions of the selection box: x-dominant, so uneven.
const DRAG_X_OF_SHAPE: f32 = 0.25;
const DRAG_Y_OF_SHAPE: f32 = 0.04;

/// See the module documentation.
pub struct AStretchedShapeKeepsItsLineWeight;

impl Check for AStretchedShapeKeepsItsLineWeight {
    fn name(&self) -> &'static str {
        "a_stretched_shape_keeps_its_line_weight"
    }

    fn defect(&self) -> &'static str {
        "stretching a shape by a grip thickens or thins its lines with the pull, although the \
             Tool row's Scale line weight switch is off"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        match drive(ctx, &mut report) {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

/// The launched session on the grip-gesture fixture, with what the later
/// steps need to aim.
struct Driven {
    session: Session,
    pointer: crate::input::scripted::ScriptedPointer,
    page: PageGeometry,
    target: DocPoint,
    ui_rect: &'static str,
}

fn launch(ctx: &CheckContext, report: &mut CheckReport) -> Result<Driven> {
    let vocab = &ctx.profile.vocab;
    let exe = ctx.resolve_exe().ok_or_else(|| {
        Error::new(format!(
            "no binary to drive. Pass --exe, or build the profile's default at {}.",
            ctx.profile.default_exe
        ))
    })?;
    // PINNED: `--pdf` and `--doc-point` are IGNORED here.
    // `fixture::grip_gesture_target` holds the point and the reason. A
    // check whose subject cannot exist under an arbitrary aim must not be
    // steerable into a place where its subject does not exist.
    let (pdf, target) = crate::fixture::grip_gesture_target();
    if !pdf.is_file() {
        return Err(Error::new(format!(
            "the grip-gesture fixture is not at {}. Every check that drags a selection grip \
             needs it; `fixture::grip_gesture_target` says which point on it is the measurable \
             one, and what it cost to find out.",
            pdf.display()
        )));
    }
    report.note(format!(
        "--pdf and --doc-point are IGNORED: this check pins {} at page 0, 300, 500 — the \
         one place on that sheet where a grip drag can be measured",
        pdf.display()
    ));
    let ui_rect = vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;
    let page: PageGeometry = match ctx.page_size {
        Some((w, h)) => PageGeometry {
            width_pt: w,
            height_pt: h,
        },
        None => crate::fixture::page_geometry(&pdf).ok_or_else(|| {
            Error::new(format!(
                "cannot read a page size from {}. Pass --page-size WxH.",
                pdf.display()
            ))
        })?,
    };

    let mut spec = LaunchSpec::new(&exe, ctx.out("keeps-line-weight.trace.txt"));
    spec.pdf = Some(pdf.clone());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = offscreen(ctx, &mut spec, "keeps-line-weight")?;

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!(
        "launched {} as pid {}",
        exe.display(),
        session.pid()
    ));
    session.settle(40);

    Ok(Driven {
        session,
        pointer,
        page,
        target,
        ui_rect,
    })
}

/// Switch to Edit and click the shape, so its outline and grips are drawn.
fn select(ctx: &CheckContext, report: &mut CheckReport, d: &Driven) -> Result<()> {
    let vocab = &ctx.profile.vocab;
    let (session, pointer, target) = (&d.session, &d.pointer, d.target);
    // --- 1: Edit, the one mode whose canvas selects content ----------------
    click_mode_segment(session, pointer, d.ui_rect, MODE)?;
    session.settle(20);

    // --- 2: select the shape -----------------------------------------------
    let trace = session.trace()?;
    let mapping = CanvasMapping::from_trace(&trace, vocab, d.page, target.page)?;
    let window_point = mapping.doc_to_window(DocPoint::new(target.page, target.x, target.y))?;
    pointer.click(session, window_point)?;
    session.settle(16);

    let trace = session.trace()?;
    let selected = trace
        .last(vocab.click_event)
        .and_then(|l| l.get_usize(vocab.click_selection_field))
        .or_else(|| {
            trace
                .last(vocab.canvas_event)
                .and_then(|l| l.get_usize(vocab.canvas_selection_field))
        });
    if selected == Some(0) {
        return Err(Error::new(format!(
            "the click at (page {}, {:.1}, {:.1}) selected nothing, so there are no grips to \
             drag. A fact about the fixture and the point, not about the constraint — aim at a \
             shape. SKIPPED rather than FAILED for exactly that reason.",
            target.page + 1,
            target.x,
            target.y
        )));
    }
    report.note("the click selected a shape, so the outline and its grips are drawn");
    Ok(())
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let d = launch(ctx, report)?;
    select(ctx, report, &d)?;
    let (session, pointer, ui_rect) = (&d.session, &d.pointer, d.ui_rect);

    let trace = session.trace()?;
    let outline = driving::declared(&trace, ui_rect, OUTLINE_REGION).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{OUTLINE_REGION}` region, so the grips cannot be \
             found. Trace: {}.",
            session.trace_path().display()
        ))
    })?;
    let from = at_fraction(outline, 1.0, 1.0);
    let to = at_fraction(outline, 1.0 + DRAG_X_OF_SHAPE, 1.0 + DRAG_Y_OF_SHAPE);
    let mark = trace.mark();
    pointer.send(
        session,
        &format!(
            "drag {:.1} {:.1} {:.1} {:.1} steps=8 mods=shift",
            from.x(),
            from.y(),
            to.x(),
            to.y()
        ),
    )?;
    session.settle(30);
    pointer.gone(session)?;
    let trace = session.trace()?;
    let Some(applied) = trace.last_after(APPLIED_EVENT, mark) else {
        let declined = trace
            .events(DECLINED_EVENT)
            .filter_map(|l| l.get("reason").map(str::to_owned))
            .last();
        return Err(Error::new(format!(
            "the stretch committed no transform (declined: {declined:?}), so there is no line \
             weight to measure. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("committed: `{}`", applied.raw));
    if applied.get("keep_weight") != Some("true") {
        return Ok(Some(format!(
            "★★★ `{}` must carry keep_weight=true: the Scale line weight switch ships off, so \
             a stretch keeps each line's width. The commit asked the engine to scale it.",
            applied.raw
        )));
    }
    if applied.get("weight_scaled") != Some("0") {
        return Ok(Some(format!(
            "★★★ `{}`: the engine reports line weights it could not keep. On a plain stroked \
             path it keeps every one, so a non-zero count is the engine scaling them anyway.",
            applied.raw
        )));
    }
    Ok(None)
}
