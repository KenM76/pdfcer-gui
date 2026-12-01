//! `shift_constrains_a_resize` — **a corner keeps its proportions and Shift
//! frees it**, driven end to end,
//! and proved by the *difference* between two drags in one process.
//!
//! Design and rationale: `docs/modules/ui-verify/checks/shift_constrains.md`.

use crate::checks::driving::{self, SHELL_DIAG_ENV, click_mode_segment};
use crate::checks::scripteddrive::{at_fraction, offscreen};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;

/// The mode whose canvas may select page content.
const MODE: &str = "edit";
/// `resize-commit grip=… sx=… sy=… ax=… ay=…` — the shell's own report.
const COMMIT_EVENT: &str = "resize-commit";
/// `resize-declined reason=…` — the six worded refusals.
const DECLINED_EVENT: &str = "resize-declined";
/// `constrain lock=…` — traced once per transition by `canvas::constrain`.
const CONSTRAIN_EVENT: &str = "constrain";
/// The region the selection outline publishes.
const OUTLINE_REGION: &str = "canvas.selection-outline";

/// How far the south-east grip travels on x, as a fraction of **the selection
/// box's own width**.
const DRAG_X_OF_SHAPE: f32 = 0.25;
/// How far the south-east grip travels on y, as a fraction of **the selection
/// box's own height**.
const DRAG_Y_OF_SHAPE: f32 = 0.04;

/// How different the two unconstrained factors must be before this check will
/// claim to have measured anything.
const MIN_DISCRIMINATION: f64 = 0.05;

/// See the module documentation.
pub struct ShiftConstrainsAResize;

impl Check for ShiftConstrainsAResize {
    fn name(&self) -> &'static str {
        "shift_constrains_a_resize"
    }

    fn defect(&self) -> &'static str {
        "a corner drag distorts the shape, or Shift does not free it — a corner keeps the \
         proportions unless Shift is held (O469), and the operator is told when it is"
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

/// One completed resize's two factors, read off `resize-commit`.
#[derive(Debug, Clone, Copy)]
struct Factors {
    sx: f64,
    sy: f64,
}

#[allow(clippy::too_many_lines)]
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let vocab = &ctx.profile.vocab;
    let exe = ctx.resolve_exe().ok_or_else(|| {
        Error::new(format!(
            "no binary to drive. Pass --exe, or build the profile's default at {}.",
            ctx.profile.default_exe
        ))
    })?;
    // PINNED: `--pdf` and `--doc-point` are read and IGNORED here.
    //
    //
    // ⇒ `fixture::grip_gesture_target` holds the point and the reason. A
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

    let mut spec = LaunchSpec::new(&exe, ctx.out("shift-constrains.trace.txt"));
    spec.pdf = Some(pdf.clone());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = offscreen(ctx, &mut spec, "shift-constrains")?;

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!(
        "launched {} as pid {}",
        exe.display(),
        session.pid()
    ));
    session.settle(40);

    // --- 1: Edit, the one mode whose canvas selects content ----------------
    click_mode_segment(&session, &pointer, ui_rect, MODE)?;
    session.settle(20);

    // --- 2: select the shape -----------------------------------------------
    let trace = session.trace()?;
    let mapping = CanvasMapping::from_trace(&trace, vocab, page, target.page)?;
    let window_point = mapping.doc_to_window(DocPoint::new(target.page, target.x, target.y))?;
    pointer.click(&session, window_point)?;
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

    // --- 3: the Shift drag on a corner, which stretches freely: the CONTROL --
    let free = match one_drag(&session, &pointer, ui_rect, Some("shift"))? {
        Ok(f) => f,
        Err(why) => return Ok(Some(why)),
    };
    report.note(format!(
        "with Shift: sx={:.4} sy={:.4} — the free control",
        free.sx, free.sy
    ));
    let spread = (free.sx - free.sy).abs();
    if spread < MIN_DISCRIMINATION {
        return Err(Error::new(format!(
            "the Shift drag produced sx={:.4} and sy={:.4}, which differ by only {spread:.4}. \
             The travel is {DRAG_X_OF_SHAPE}×{DRAG_Y_OF_SHAPE} of the box's own extents, so a \
             square pair means either Shift did not free the corner or the drag never reached \
             the grip; a control that is already square cannot tell a locked corner from a free \
             one, so this is SKIPPED rather than passed. Trace: {}.",
            free.sx,
            free.sy,
            session.trace_path().display()
        )));
    }

    // Put the shape back, so the second drag's factors are relative to the same
    // extents as the first's.
    pointer.key(&session, None, "Z", Some("ctrl"))?;
    session.settle(20);

    // --- 4: the same travel with no key: a corner keeps the proportions ------
    let locked = match one_drag(&session, &pointer, ui_rect, None)? {
        Ok(f) => f,
        Err(why) => return Ok(Some(why)),
    };
    report.note(format!(
        "★ unmodified: sx={:.4} sy={:.4}",
        locked.sx, locked.sy
    ));

    // Tolerance, not equality: both numbers cross the trace through `{:.4}`.
    if (locked.sx - locked.sy).abs() > 1e-3 {
        let shot = ctx.out("shift-constrains-aspect.png");
        if crate::capture::window_to_png(&session, &shot).is_ok() {
            report.artifact(shot);
        }
        return Ok(Some(format!(
            "★ A CORNER DRAG DISTORTED THE SHAPE. The same travel gave sx={:.4} sy={:.4} with \
             Shift and sx={:.4} sy={:.4} without it; a corner must keep the proportions unless \
             Shift is held (O469). `constrain::resize` decides from the grip and Shift, and \
             `resizing::drag` applies `constrain::aspect` before the in-flight return, so the \
             ghost and the commit agree. Trace: {}.",
            free.sx,
            free.sy,
            locked.sx,
            locked.sy,
            session.trace_path().display()
        )));
    }

    // The travel is x-dominant, so the kept factor is the free run's `sx`. A
    // build that averaged the pair, or kept `sy`, passes the squareness test
    // and fails here.
    if (locked.sx - free.sx).abs() > 0.02 {
        return Ok(Some(format!(
            "★ THE CORNER KEPT THE WRONG FACTOR: {:.4}, where the drag's dominant axis gave \
             {:.4} free. `constrain::aspect` keeps the factor further from unity; keeping the \
             other shrinks a shape the operator was enlarging. Trace: {}.",
            locked.sx,
            free.sx,
            session.trace_path().display()
        )));
    }
    report.note(format!(
        "★★ the corner kept its proportions on the dominant factor: {:.4}",
        locked.sx
    ));

    // --- 5: and holding Shift was announced --------------------------------
    let trace = session.trace()?;
    let announced = trace
        .events(CONSTRAIN_EVENT)
        .filter_map(|l| l.get("lock").map(str::to_owned))
        .any(|l| l == "Free");
    if !announced {
        let shot = ctx.out("shift-constrains-caption.png");
        if crate::capture::window_to_png(&session, &shot).is_ok() {
            report.artifact(shot);
        }
        return Ok(Some(format!(
            "Shift freed the corner and was never announced: no `{CONSTRAIN_EVENT} lock=Free` \
             line was traced. An operator who holds Shift and sees the shape distort must be \
             told the key did it; `constrain::resize` announces. Trace: {}.",
            session.trace_path().display()
        )));
    }
    report.note("★ and it was announced — `constrain lock=Free` reached the status row");
    Ok(None)
}

fn one_drag(
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &'static str,
    mods: Option<&str>,
) -> Result<std::result::Result<Factors, String>> {
    let trace = session.trace()?;
    let outline = driving::declared(&trace, ui_rect, OUTLINE_REGION).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{OUTLINE_REGION}` region, so the harness does not \
             know where the grips are. It refuses to guess: a guessed grip position lands \
             inside the object, which is a MOVE drag, and this check would then measure the \
             wrong gesture."
        ))
    })?;
    // (1.0, 1.0) is the bottom-right corner, where `handles` centres the
    // south-east grip. Not the centre: that is `Grip::Move`.
    let from = at_fraction(outline, 1.0, 1.0);
    let to = at_fraction(outline, 1.0 + DRAG_X_OF_SHAPE, 1.0 + DRAG_Y_OF_SHAPE);

    let before = session.trace()?.events(COMMIT_EVENT).count();
    let mods = mods.map_or(String::new(), |m| format!(" mods={m}"));
    pointer.send(
        session,
        &format!(
            "drag {:.1} {:.1} {:.1} {:.1} steps=8{mods}",
            from.x(),
            from.y(),
            to.x(),
            to.y()
        ),
    )?;
    session.settle(30);

    let trace = session.trace()?;
    let Some(commit) = trace.events(COMMIT_EVENT).nth(before) else {
        let declined = trace
            .events(DECLINED_EVENT)
            .filter_map(|l| l.get("reason").map(str::to_owned))
            .last();
        return Ok(Err(match declined {
            Some(reason) => format!(
                "the grip drag was DECLINED: reason={reason}. `NotAPath` means the point aimed \
                 at text or a picture; `ManyObjects` means the click selected more than one. \
                 Both are honest refusals and neither is what this check is for. Trace: {}.",
                session.trace_path().display()
            ),
            None => format!(
                "the grip drag committed nothing and declined nothing — the state the whole \
                 resize feature is a fix for. Before asking about the constraint, look at \
                 `resize_scales_a_shape`, which measures that alone. Trace: {}.",
                session.trace_path().display()
            ),
        }));
    };
    // A missing or unparsable field answers 0.0, which fails every assertion
    // downstream — the safe direction: a check that could not read a number must
    // not report that the number was right.
    Ok(Ok(Factors {
        sx: commit.get("sx").and_then(|v| v.parse().ok()).unwrap_or(0.0),
        sy: commit.get("sy").and_then(|v| v.parse().ok()).unwrap_or(0.0),
    }))
}
