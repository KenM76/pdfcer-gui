//! `a_finger_flings_the_pages_and_keeps_them_centred` — O481. A one-finger
//! swipe up the canvas in Read mode, slanted 20 pt sideways, on four pages
//! that fit the canvas's width. Oracle, from the `canvas-place` lines after
//! the swipe: the view keeps moving after the finger lifts (`src=fling`
//! lines, past the last `src=pan`), every pan and fling line keeps the
//! horizontal offset the open placed (centred, no drift), and the fling
//! comes to rest on its own short of the document's end and lets the view go
//! (`src=none` last). The same swipe with "How far a flick glides" at 50%
//! carries the pages a markedly shorter way (O483). Per-frame steps are not
//! read: off the desktop frames arrive unevenly, and the fling is timed by the
//! clock, not by the frame.
//! Driven off the desktop with a scripted touch.

use super::dimdrive::{Fixture, launch_with, ui_rect_event};
use crate::checks::driving::declared;
use crate::checks::shared::point;
use crate::checks::{Check, CheckContext, CheckReport};
use crate::coords::{PageGeometry, WindowPoint};
use crate::error::{Error, Result};
use crate::trace::TraceLine;

const FIXTURE: Fixture = Fixture {
    file: "labelled-pages.pdf",
    method: "Rebuild it from its PROVENANCE file.",
    page: PageGeometry {
        width_pt: 300.0,
        height_pt: 200.0,
    },
};
const VIEWPORT: &str = "canvas-viewport"; // ui-text-exempt: a trace region name
const PLACE: &str = "canvas-place"; // ui-text-exempt: trace event name

pub struct AFingerFlingsThePagesAndKeepsThemCentred;

impl Check for AFingerFlingsThePagesAndKeepsThemCentred {
    fn name(&self) -> &'static str {
        "a_finger_flings_the_pages_and_keeps_them_centred"
    }

    fn defect(&self) -> &'static str {
        "Finger scrolling stops dead when the finger lifts, the pages drift sideways under a vertical swipe, or the glide setting changes nothing"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        super::planted::run(self, ctx, drive)
    }
}

fn want(line: &TraceLine) -> Option<(f32, f32)> {
    pair(line, "want", ',')
}

fn pair(line: &TraceLine, key: &str, sep: char) -> Option<(f32, f32)> {
    let (x, y) = line.get(key)?.split_once(sep)?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// The furthest down the view can go: the open's offset plus the strip's
/// height past the viewport's.
fn floor(line: &TraceLine, top: f32) -> Option<f32> {
    Some(top + pair(line, "strip", 'x')?.1 - pair(line, "vp", 'x')?.1)
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let mut glides = [0.0; 2];
    for (glide, prefs) in glides.iter_mut().zip(["", "flick_glide_percent = 50"]) {
        super::planted::plant(ctx, prefs)?;
        match swipe(ctx, report)? {
            Ok(run) => *glide = run,
            Err(failure) => return Ok(Some(failure)),
        }
    }
    let [usual, half] = glides;
    report.note(format!("glided {usual} pt as shipped and {half} pt at 50%"));
    Ok((half > usual * 0.75)
        .then(|| format!("★★★ a flick at 50% glided {half} pt against {usual} pt as shipped.")))
}

/// One launch and one swipe: how far the pages glid, or what was wrong.
fn swipe(ctx: &CheckContext, report: &mut CheckReport) -> Result<std::result::Result<f32, String>> {
    let (session, pointer) = launch_with(ctx, report, &FIXTURE, "mode.read", "touch_fling", &[])?;
    let trace = session.trace()?;
    let Some(canvas) = declared(&trace, ui_rect_event(ctx)?, VIEWPORT) else {
        return Err(Error::new(format!("no `{VIEWPORT}` region. SKIPPED.")));
    };
    let Some((x0, y0)) = trace.events(PLACE).filter_map(want).last() else {
        return Ok(Err(format!(
            "★★★ no `{PLACE}` line placed the view at open."
        )));
    };
    let at = WindowPoint::centre_of(canvas);
    let from = point(at.x(), at.y() + 40.0);
    let to = point(at.x() + 4.0, at.y() - 40.0);
    let mark = trace.mark();
    pointer.swipe(&session, from, to, 8)?;
    session.settle(90);
    let trace = session.trace()?;
    let _ = pointer.gone(&session);
    let after: Vec<&TraceLine> = trace.events(PLACE).filter(|l| l.lineno > mark).collect();
    Ok(judge(report, (x0, y0), &after))
}

/// The verdict on the `canvas-place` lines after the swipe: how far the fling ran.
fn judge(
    report: &mut CheckReport,
    (x0, y0): (f32, f32),
    after: &[&TraceLine],
) -> std::result::Result<f32, String> {
    let wants = |s: &str| -> Vec<(f32, f32)> {
        after
            .iter()
            .filter(|l| l.get("src") == Some(s))
            .filter_map(|l| want(l))
            .collect()
    };
    let (pans, flings) = (wants("pan"), wants("fling"));
    report.note(format!(
        "opened x={x0}; {} pan and {} fling line(s); last pan {:?}; flings {:?}",
        pans.len(),
        flings.len(),
        pans.last(),
        flings
    ));
    let (Some(pan), Some(fling)) = (pans.last(), flings.last()) else {
        return Err("★★★ the swipe left no `src=pan` or no `src=fling` line: the view stopped when the finger lifted.".to_owned());
    };
    if flings.len() < 2 || fling.1 <= pan.1 {
        return Err(format!(
            "★★★ the fling did not carry the view on: last pan y={}, last fling y={} over {} line(s).",
            pan.1,
            fling.1,
            flings.len()
        ));
    }
    let end = after.iter().find_map(|l| floor(l, y0));
    if end.is_none_or(|end| fling.1 >= end - 0.5) {
        return Err(format!(
            "★★★ the fling ran to the document's end (y={}, end {end:?}) instead of slowing to rest.",
            fling.1
        ));
    }
    if let Some(drift) = pans.iter().chain(&flings).find(|p| (p.0 - x0).abs() > 0.5) {
        return Err(format!(
            "★★★ the pages drifted sideways: x={} against {x0} at open.",
            drift.0
        ));
    }
    match after.last().and_then(|l| l.get("src")) {
        Some("none") => Ok(fling.1 - pan.1),
        last => Err(format!(
            "★★★ the fling never came to rest: the last `{PLACE}` was src={last:?}."
        )),
    }
}
