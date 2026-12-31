//! `a_handle_grabbed_off_centre_does_not_jump` — **a Bézier handle pressed
//! beside its centre moves by the pointer's travel**, not by the travel plus
//! the distance it was missed by.
//!
//! Design and rationale: `docs/modules/ui-verify-objects/checks/handle_grab_offset.md`.

use crate::checks::driving::{click_mode_segment, declared, repo_fixture};
use crate::checks::scripteddrive::{aim, launch_with, offset};
use crate::checks::{Check, CheckContext};
use crate::coords::{DocPoint, PageGeometry, WindowPoint};
use crate::error::{Error, Result};
use crate::geom::LRect;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const FIXTURE: &str = "polyline-nodes.pdf";
const METHOD: &str = "It is checked in; restore it from version control.";
const PAGE: PageGeometry = PageGeometry {
    width_pt: 612.0,
    height_pt: 792.0,
};
/// The middle of the fixture's first straight segment, PDF user space.
const ON_PATH: (f64, f64) = (150.0, 260.0);
const MODE: &str = "edit";
/// `canvas-handles n=…`.
const HANDLES_EVENT: &str = "canvas-handles";
/// `handle-commit node=… side=… to=[x y]`.
const COMMIT_EVENT: &str = "handle-commit";
const HANDLE: &str = "canvas.handle.0"; // ui-text-exempt: a trace region name
/// How many anchor regions the overlay publishes.
const PUBLISHED_ANCHORS: usize = 6;
/// Where the press lands relative to the handle's centre, logical points:
/// inside the 7-point mark, and well over [`TOLERANCE`] on each axis.
const MISS: (f32, f32) = (3.0, -3.0);
/// The pointer's travel, logical points.
const TRAVEL: (f32, f32) = (40.0, 40.0);
/// How far the mark may land from its start plus [`TRAVEL`], per axis.
const TOLERANCE: f32 = 1.0;

/// See the module documentation.
pub struct AHandleGrabbedOffCentreDoesNotJump;

impl Check for AHandleGrabbedOffCentreDoesNotJump {
    fn name(&self) -> &'static str {
        "a_handle_grabbed_off_centre_does_not_jump"
    }

    fn defect(&self) -> &'static str {
        "pressing a Bézier handle a little beside its centre and dragging snaps the handle's \
         centre to the pointer, so the curve jumps on the grab"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;
    let pdf = repo_fixture(FIXTURE, METHOD)?;
    let (session, pointer) = launch_with(ctx, report, &pdf, "handle_grab_offset.trace.txt", &[])?;
    click_mode_segment(&session, &pointer, ui_rect, MODE)?;
    session.settle(20);

    let at = aim(ctx, &session, PAGE, DocPoint::new(0, ON_PATH.0, ON_PATH.1))?;
    pointer.click(&session, at)?;
    session.settle(12);
    pointer.double_click(&session, at)?;
    session.settle(20);

    let before = descend_to_a_handle(&session, &pointer, ui_rect)?;
    let commits = session.trace()?.events(COMMIT_EVENT).count();
    let from = offset(WindowPoint::centre_of(before), MISS.0, MISS.1);
    pointer.drag(&session, from, offset(from, TRAVEL.0, TRAVEL.1), 8)?;
    session.settle(30);

    let trace = session.trace()?;
    let Some(commit) = trace.events(COMMIT_EVENT).nth(commits) else {
        return Ok(Some(format!(
            "a press {MISS:?} from the handle's centre, inside its mark, dragged by {TRAVEL:?} \
             and no `{COMMIT_EVENT}` followed. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("the drag committed: `{}`", commit.raw));
    let after = declared(&trace, ui_rect, HANDLE)
        .ok_or_else(|| Error::new(format!("no `{HANDLE}` region after the drag.")))?;
    let (a, b) = (
        WindowPoint::centre_of(before),
        WindowPoint::centre_of(after),
    );
    let extra = (b.x() - a.x() - TRAVEL.0, b.y() - a.y() - TRAVEL.1);
    report.note(format!(
        "the pointer moved {TRAVEL:?} and the handle moved ({:.2}, {:.2})",
        b.x() - a.x(),
        b.y() - a.y()
    ));
    if extra.0.abs() > TOLERANCE || extra.1.abs() > TOLERANCE {
        return Ok(Some(format!(
            "the handle was pressed {MISS:?} from its centre and moved ({:.2}, {:.2}) points \
             further than the pointer did. A jump by the miss itself means the grab offset was \
             thrown away.",
            extra.0, extra.1
        )));
    }
    let _ = pointer.gone(&session);
    Ok(None)
}

/// Double-click each published anchor until one draws a handle, and answer
/// the first handle's mark.
fn descend_to_a_handle(
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
) -> Result<LRect> {
    for n in 0..PUBLISHED_ANCHORS {
        // Read again every time: a descent lays the marks out afresh.
        let trace = session.trace()?;
        let Some(anchor) = declared(&trace, ui_rect, &format!("canvas.anchor.{n}")) else {
            continue;
        };
        pointer.double_click(session, WindowPoint::centre_of(anchor))?;
        session.settle(16);
        let trace = session.trace()?;
        let drawn = trace
            .last(HANDLES_EVENT)
            .and_then(|l| l.get_usize("n"))
            .unwrap_or(0);
        if drawn > 0
            && let Some(handle) = declared(&trace, ui_rect, HANDLE)
        {
            return Ok(handle);
        }
    }
    Err(Error::new(format!(
        "none of the {PUBLISHED_ANCHORS} published anchors drew a Bézier handle, so there is \
         nothing to grab. Trace: {}.",
        session.trace_path().display()
    )))
}
