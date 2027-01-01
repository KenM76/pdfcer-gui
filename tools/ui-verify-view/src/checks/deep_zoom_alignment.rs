//! `the_picture_stays_under_its_marks_at_deep_zoom` — **the page picture sits
//! where the canvas mapping, and so every mark and handle, says it does**,
//! at a run of zooms deep enough that only a region of the page is rendered.
//!
//! Design and rationale: `docs/modules/ui-verify-view/checks/deep_zoom_alignment.md`.

use crate::checks::driving::{declared, repo_fixture};
use crate::checks::scale_aim::current_zoom;
use crate::checks::scripteddrive::{aim, launch_with, shot, zoom_to};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::image::Image;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const FIXTURE: &str = "closed-square.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/closed-square.PROVENANCE.py`.";
const PAGE: PageGeometry = PageGeometry {
    width_pt: 400.0,
    height_pt: 300.0,
};
/// The square's top-left corner in PDF user space: a vertical stroke runs
/// down from it and a horizontal one runs right.
const CORNER: (f64, f64) = (100.0, 200.0);
/// The same corner in canvas points, y down.
const CORNER_CANVAS: (f32, f32) = (100.0, 100.0);
/// The square's stroke width, points.
const STROKE_PT: f32 = 2.0;
/// How far along each stroke from the corner it is measured, as a fraction of
/// the viewport's shorter side.
const ALONG: f32 = 0.25;
/// The first zoom measured, as a multiple of actual size. Past the zoom at
/// which the whole 400-point page still fits one picture, about 41.
const FIRST_ZOOM: f32 = 45.0;
/// Zoom rungs measured. Each leaves the rendered region a different fraction
/// of a pixel, which is where a misplaced picture shows.
const RUNGS: usize = 6;
/// Paper measured either side of the stroke, in device pixels. Kept short of
/// the shading the canvas draws along its edges.
const PAPER_PX: f32 = 24.0;
/// How far a stroke may sit from its predicted place, in device pixels: half
/// a pixel for the picture's snap to the pixel grid, the rest for measuring.
const TOLERANCE_PX: f32 = 0.7;
/// How much that distance may change from one zoom to another, in device
/// pixels. A steady part-pixel offset is the snap to the grid; a changing one
/// is the drawing wandering under the pointer.
const WANDER_PX: f32 = 0.5;
const POS_EVENT: &str = "canvas-pos";
const VIEWPORT: &str = "canvas-viewport"; // ui-text-exempt: a trace region name

/// See the module documentation.
pub struct ThePictureStaysUnderItsMarksAtDeepZoom;

impl Check for ThePictureStaysUnderItsMarksAtDeepZoom {
    fn name(&self) -> &'static str {
        "the_picture_stays_under_its_marks_at_deep_zoom"
    }

    fn defect(&self) -> &'static str {
        "at deep zoom the rendered part of the page is stretched into a rectangle it was not \
         drawn for, so lines drift from the handles and marks over them as the view changes"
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
    let (session, pointer) = launch_with(ctx, report, &pdf, "deep_zoom_alignment.trace.txt", &[])?;
    let viewport = declared(&session.trace()?, ui_rect, VIEWPORT)
        .ok_or_else(|| Error::new(format!("no `{VIEWPORT}` region.")))?;
    let mut at = aim(ctx, &session, PAGE, DocPoint::new(0, CORNER.0, CORNER.1))?;
    zoom_to(
        &session,
        &pointer,
        &mut at,
        CORNER_CANVAS,
        FIRST_ZOOM,
        Some(viewport),
    )?;

    let along = ALONG * viewport.width().min(viewport.height());
    let mut seen = Vec::with_capacity(RUNGS);
    for rung in 0..RUNGS {
        let (dx, dy, zoom) = offsets(ctx, &session, &pointer, along, rung)?;
        report.note(format!(
            "at {:.0} % the picture sits ({dx:+.2}, {dy:+.2}) px from its marks",
            zoom * 100.0
        ));
        seen.push((dx, dy));
        pointer.wheel(&session, at, 1.0, true)?;
        session.settle(60);
    }
    let _ = pointer.gone(&session);
    Ok(judge(&seen))
}

/// What is wrong with the offsets `seen` over the zooms, if anything.
fn judge(seen: &[(f32, f32)]) -> Option<String> {
    let worst = seen
        .iter()
        .fold(0.0_f32, |w, (x, y)| w.max(x.abs()).max(y.abs()));
    if worst > TOLERANCE_PX {
        return Some(format!(
            "the page picture sits up to {worst:.2} px from where the canvas maps the same \
             points, against {TOLERANCE_PX} allowed. The region's picture is being placed in a \
             rectangle other than the one the engine drew."
        ));
    }
    let wander = [
        spread(seen.iter().map(|o| o.0)),
        spread(seen.iter().map(|o| o.1)),
    ];
    let wander = wander[0].max(wander[1]);
    (wander > WANDER_PX).then(|| {
        format!(
            "the page picture moves {wander:.2} px against its marks from one zoom to another, \
             against {WANDER_PX} allowed, so the drawing drifts under the pointer while zooming."
        )
    })
}

/// The distance between the largest and the smallest of `values`.
fn spread(values: impl Iterator<Item = f32>) -> f32 {
    let (lo, hi) = values.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    hi - lo
}

/// How far the square's vertical stroke (x) and horizontal stroke (y) are from
/// their mapped places, in device pixels, and the zoom they were measured at.
fn offsets(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    along: f32,
    rung: usize,
) -> Result<(f32, f32, f32)> {
    pointer.gone(session)?;
    let png = ctx.out(&format!("deep_zoom_alignment.{rung}.png"));
    let image = shot(session, pointer, &png)?;
    let trace = session.trace()?;
    let region = trace.last(POS_EVENT).and_then(|l| l.get("region"));
    if region.is_none_or(|r| r == "none") {
        return Err(Error::new(format!(
            "`{POS_EVENT}` reports no region picture at this zoom, so the whole page was drawn \
             and the fault this check looks for cannot occur."
        )));
    }
    let zoom = current_zoom(session)?;
    let scale = session.frame()?.scale;
    let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, PAGE, 0)?;
    let step = f64::from(along / zoom);
    let down = mapping.doc_to_window(DocPoint::new(0, CORNER.0, CORNER.1 - step))?;
    let right = mapping.doc_to_window(DocPoint::new(0, CORNER.0 + step, CORNER.1))?;
    let width = STROKE_PT * zoom * scale;
    let (vx, vy) = (down.x() * scale, down.y() * scale);
    let (hx, hy) = (right.x() * scale, right.y() * scale);
    let x = stroke_centre(vx, width, |i| darkness(&image, i, vy as u32))?;
    let y = stroke_centre(hy, width, |i| darkness(&image, hx as u32, i))?;
    Ok((x - vx, y - hy, zoom))
}

/// The darkness-weighted centre of the one stroke within [`PAPER_PX`] of where
/// `expected` puts it, in device pixels. `darkness_at` answers 0 for paper, 1 for ink.
fn stroke_centre(
    expected: f32,
    width: f32,
    darkness_at: impl Fn(u32) -> Option<f32>,
) -> Result<f32> {
    let half = width / 2.0 + PAPER_PX;
    let (from, to) = (expected - half, expected + half);
    if from < 0.0 {
        return Err(Error::new(
            "the stroke is too near the window's edge to be measured whole.",
        ));
    }
    let (mut ink, mut moment) = (0.0_f32, 0.0_f32);
    for i in from as u32..=to as u32 {
        let d = darkness_at(i).ok_or_else(|| {
            Error::new("the stroke is too near the window's edge to be measured whole.")
        })?;
        ink += d;
        // Relative to `expected`, which keeps the sum small enough for f32.
        moment += d * (i as f32 + 0.5 - expected);
    }
    if (ink - width).abs() > 2.0 {
        return Err(Error::new(format!(
            "expected a {width:.1} px stroke near {expected:.1} and found {ink:.1} px of ink, so \
             something else is in the measured strip or the stroke is not there."
        )));
    }
    Ok(expected + moment / ink)
}

/// 0 for white, 1 for black; `None` outside the picture.
fn darkness(image: &Image, x: u32, y: u32) -> Option<f32> {
    let p = image.pixel(x, y)?;
    let sum = u16::from(p.r) + u16::from(p.g) + u16::from(p.b);
    Some(1.0 - f32::from(sum) / 765.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steady_offset_passes_and_a_wandering_one_does_not() {
        assert_eq!(judge(&[(0.0, -0.3), (0.1, -0.25)]), None);
        assert!(judge(&[(0.6, 0.0), (-0.5, 0.0)]).is_some());
        assert!(judge(&[(0.9, 0.0), (0.9, 0.0)]).is_some());
    }
}
