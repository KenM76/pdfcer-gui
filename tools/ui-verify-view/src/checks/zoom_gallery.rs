//! `the_page_still_renders_at_every_decade_of_zoom` — pixels on the screen,
//! not numbers in a trace.
//!
//! Design and rationale: `docs/modules/ui-verify-view/checks/zoom_gallery.md`.

use crate::checks::driving;
use crate::checks::raster_wall::panic_was_converted;
use crate::checks::scripteddrive::{at_fraction, offscreen, shot};
use crate::checks::{Check, CheckContext, CheckReport};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry, WindowPoint};
use crate::error::{Error, Result};
use crate::geom::LRect;
use crate::image::{Image, Rgb};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

/// The canvas viewport, whose declared rect aims the pointer.
const CANVAS_REGION: &str = "canvas-viewport";

/// The canvas's own state line.
const CANVAS_EVENT: &str = "canvas";

/// The worker's completion line.
const RENDER_EVENT: &str = "render-async-done";

/// The completion line of a raster cheap enough to draw on the frame.
const RENDER_INLINE_EVENT: &str = "render-inline";

/// A document with detail at every decade of zoom. Ordinary drawings are
/// blank paper or one solid fill over most of the range.
const FIXTURE: &str = "banana-at-scale.pdf";
const METHOD: &str = "This check photographs page content at every decade of zoom, so it needs \
                      a document drawn to carry some at each one.";

/// A mitochondrion in [`FIXTURE`]'s pulp cell, in page points.
const TARGET: (f64, f64) = (539.9717, 560.3515);

/// From this zoom up the climb follows an edge it can see instead of
/// [`TARGET`], whose four decimals no longer name a place on screen.
const FOLLOW_EDGE_FROM: f32 = 3_000_000.0;

/// The summed channel difference between neighbours that counts as an edge.
const EDGE_STEP: i32 = 40;

/// The `f64` position line — the only one that can aim a pointer at the top of
/// the range. See [`on_screen_now`].
const POS_EVENT: &str = "canvas-pos";

/// The zooms to photograph, as multipliers.
const TIERS: &[f32] = &[
    1.0,
    20.0,
    120.0,
    450.0,
    4_000.0,
    26_000.0,
    350_000.0,
    // The decade between the fixture tiers and the ceiling. Added when the
    // gallery was pointed at a molecule drawn at true scale: a benzene ring is
    // 1.4e-6 pt across, so it frames a window at about 1.4e8x, and jumping
    // 350,000x -> 1e10x skipped straight past the zoom at which the subject is
    // actually the size of the screen. The intermediate rungs cost seconds and
    // are where the interesting pictures are.
    3_500_000.0,
    35_000_000.0,
    350_000_000.0,
    3_500_000_000.0,
    10_000_000_000.0,
];

/// How many notches to roll before re-checking against the target.
const BATCH: usize = 2;

/// The most batches to roll toward any one tier before giving up.
///
/// A backstop against a build whose zoom does not climb; reaching it is a SKIP,
/// never a pass.
const MAX_BATCHES: usize = 400;

/// See the module documentation.
pub struct ThePageStillRendersAtEveryDecadeOfZoom;

impl Check for ThePageStillRendersAtEveryDecadeOfZoom {
    fn name(&self) -> &'static str {
        "the_page_still_renders_at_every_decade_of_zoom"
    }

    fn defect(&self) -> &'static str {
        "the canvas stops actually drawing the page at high zoom — the position arithmetic and \
         the rasterizer both report success while the operator is looking at blank paper"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

/// The zoom the canvas last reported, as a multiplier.
fn zoom_now(session: &Session) -> Result<f32> {
    Ok(session
        .trace()?
        .events(CANVAS_EVENT)
        .last()
        .and_then(|l| l.get_f32("zoom"))
        .unwrap_or(0.0))
}

/// Where a page point is on screen **right now**, from the `f64` position line.
///
/// # Why the climb has to re-aim, and why `CanvasMapping` cannot do it
///
/// Zoom-to-cursor holds the point under the pointer, and it holds it to about
/// half a per-notch tolerance — which is excellent per notch and still
/// accumulates over the hundred-odd notches it takes to reach the ceiling. Left
/// alone, the climb wanders off a 3 µm mitochondrion long before it gets there
/// and photographs blank cytoplasm. That is not a rendering defect; it is what
/// zooming a hundred times without looking does, in any application.
///
/// So the pointer is re-aimed at the target between tiers, which is what a
/// person does — magnify, see it drifting, nudge.
///
/// `CanvasMapping` cannot be used for it. That converts through the `canvas`
/// line's `rect=`, an `f32` whose magnitude at a trillion percent is 5 × 10¹²
/// where the representable spacing is half a million pixels — so it would aim
/// the pointer anywhere within half a million points of the target. The
/// `canvas-pos` line carries the same geometry in `f64`:
///
/// ```text
/// screen.x = viewport.min.x + (page.x × zoom − at.x)
/// ```
///
/// with `at` the pan distance from the page's corner. Both terms are around
/// 5 × 10¹⁴ at the ceiling and their difference is a few hundred, which `f64`
/// resolves to a hundredth of a point. The subtraction is done in `f64` and
/// only the small result is narrowed — the same technique, and the same reason,
/// as `canvasmapping::region::region_on_screen`.
fn on_screen_now(
    session: &Session,
    canvas: crate::geom::LRect,
    target: crate::coords::DocPoint,
) -> Result<Option<(f64, f64)>> {
    let trace = session.trace()?;
    let Some(zoom) = trace
        .events(CANVAS_EVENT)
        .last()
        .and_then(|l| l.get_f32("zoom"))
    else {
        return Ok(None);
    };
    let Some(line) = trace.events(POS_EVENT).last() else {
        return Ok(None);
    };
    let pair = |k: &str| -> Option<(f64, f64)> {
        let (x, y) = line.get(k)?.split_once(',')?;
        Some((x.parse().ok()?, y.parse().ok()?))
    };
    let (Some(at), Some(ext)) = (pair("at"), pair("ext")) else {
        return Ok(None);
    };
    let z = f64::from(zoom);
    // Page space is y-up and the canvas is y-down, so the target's canvas y is
    // measured from the top of the sheet.
    let canvas_y = ext.1 - target.y;
    Ok(Some((
        f64::from(canvas.min.x) + (target.x * z - at.0),
        f64::from(canvas.min.y) + (canvas_y * z - at.1),
    )))
}

/// How many of the visible pages had a raster on the last reported frame.
fn drawn_now(session: &Session) -> Result<u32> {
    Ok(session
        .trace()?
        .events(CANVAS_EVENT)
        .last()
        .and_then(|l| l.get("drawn"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0))
}

/// **The tone count of the most recent completed raster, if the build says.**
fn last_ink(session: &Session) -> Result<Option<i64>> {
    Ok(session
        .trace()?
        .lines
        .iter()
        .filter(|l| {
            l.event == RENDER_INLINE_EVENT
                || (l.event == RENDER_EVENT && l.get("outcome").is_some_and(|o| o == "done"))
        })
        .filter_map(|l| l.get("ink").and_then(|v| v.trim().parse::<i64>().ok()))
        .rfind(|n| *n >= 0))
}

/// Capture the window and assert it shows a drawn page.
///
/// Returns `Ok(Some(verdict))` when it does not — the three ways of being wrong
/// in this module's header.
fn photograph(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    frame: &crate::coords::WindowFrame,
    canvas: crate::geom::LRect,
    report: &mut CheckReport,
    label: &str,
) -> Result<Option<String>> {
    let zoom = zoom_now(session)?;
    let path = ctx.out(&format!("zoom-gallery-{label}.png"));

    // The window's own rendered frame. A frame that cannot be written or read
    // back is reported as a FAILURE at this zoom rather than a SKIP: the
    // capture runs inside the application, so its refusal is about the canvas.
    let image = match shot(session, pointer, &path) {
        Ok(image) => image,
        Err(e) => {
            return Ok(Some(format!(
                "at {:.0}% the window's own frame could not be captured: {e}\n\nThe capture \
                 runs inside the application, so this is the answer to the question — the \
                 canvas is not drawing anything at this zoom.",
                zoom * 100.0
            )));
        }
    };
    report.artifact(path.clone());

    // UNIFORMITY IS ASKED OF THE CANVAS, NOT OF THE WINDOW.
    //
    // A window always contains a ribbon, a status bar and two panels, so it is
    // never uniform: an assertion aimed at the whole window reads as green over
    // blank paper. The region is the declared canvas viewport, converted to capture
    // pixels, so what is sampled is the page and only the page.
    let region = frame.logical_to_capture_pixels(canvas);
    let uniformity = crate::pixels::region_not_uniform(&image, region);
    if uniformity.is_uniform() {
        // A BLANK CANVAS HAS TWO CAUSES AND THIS IS WHERE THEY PART.
        //
        //
        //   1. the engine drew ink and the shell failed to show it — a defect,
        //      and the defect O174 actually was at 2,025 % on a rotated sheet;
        //   2. the engine drew blank paper, faithfully, because at this
        //      magnification the viewport is a fifth of a point across and
        //      there is nothing in it.
        //
        // World 2 is the COMMON one at depth on any real drawing. This check's
        // own zoom ladder was calibrated against `banana.pdf`, a fixture built
        // to carry detail at every decade; run it against the operator's
        // `A-591.pdf` and three rungs are legitimately empty. Reported as a
        // failure, those are three investigations into nothing — and settling
        // the first of them took a hand-written test that called the engine on
        // the rectangles scraped out of the trace.
        //
        // `ink=` on `render-async-done` is that hand-written test, made
        // permanent and free: `crates/pdfcer-gui-render/src/renderworker/ink.rs` counts
        // the raster's own distinct tones. So the shell can now be ASKED what it
        // was given, instead of inferred about.
        let ink = last_ink(session)?;
        if ink == Some(1) {
            // Deliberately an Error, which is a SKIP, which makes the run
            // INCOMPLETE (exit 3) rather than FAILED (exit 1) — and NOT a pass.
            //
            // A rung that photographed blank paper measured nothing, and
            // neither verdict is a true report of that. Calling it a pass is
            // how a check comes to look green while seeing nothing, which is a
            // failure mode this project has met more than once; calling it a
            // failure sends someone to read `pdfcer_gui_render::rasterregion` about a document
            // that is simply empty at this magnification.
            return Err(Error::new(format!(
                "at {:.0}% the CANVAS is near-uniform ({}) — AND SO IS THE RASTER: the renderer \
                 traced `ink=1`, meaning the rectangle it was asked for contains a single tone. \
                 The shell is drawing what the engine gave it, and what the engine gave it is \
                 blank paper. That is a statement about the DOCUMENT at this magnification, not \
                 about the canvas: a fifth of a point of a CAD drawing is usually empty. This \
                 rung needs a fixture carrying detail at this scale — `banana.pdf` has it by \
                 construction, a real sheet does not. Capture at {}.",
                zoom * 100.0,
                uniformity.summary(),
                path.display()
            )));
        }
        return Ok(Some(match ink {
            Some(n) => format!(
                "at {:.0}% the CANVAS is near-uniform ({}) while the renderer traced `ink={n}` — \
                 the engine produced a picture with {n} distinct tones and the operator is \
                 looking at blank paper. THIS IS THE DEFECT: the raster exists and the shell is \
                 not putting it on screen. Capture at {}.",
                zoom * 100.0,
                uniformity.summary(),
                path.display()
            ),
            None => format!(
                "at {:.0}% the CANVAS is near-uniform ({}) — the page is not being drawn, \
                 whatever the rest of the window shows. The capture is at {}. (This build traces \
                 no `ink=` on `{RENDER_EVENT}`, so the harness cannot say whether the raster \
                 itself was blank; see `render::ink` for what that field would settle.)",
                zoom * 100.0,
                uniformity.summary(),
                path.display()
            ),
        }));
    }

    let drawn = drawn_now(session)?;
    if drawn == 0 {
        return Ok(Some(format!(
            "at {:.0}% the canvas reported `drawn=0` — space was reserved for the page and no \
             raster was painted into it. The capture is at {}, and it will show the page's state \
             message rather than the page.",
            zoom * 100.0,
            path.display()
        )));
    }

    let failures = session
        .trace()?
        .events(RENDER_EVENT)
        .filter(|l| l.get("outcome").is_some_and(|o| o == "failed"))
        .count();
    if failures > 0 {
        return Ok(Some(format!(
            "at {:.0}% there have been {failures} failed render(s). A raster the renderer refused \
             is a part of the page the operator cannot see, whatever else is on screen.",
            zoom * 100.0
        )));
    }

    report.note(format!(
        "{label}: {:.0}% — drawn={drawn}, canvas shows {} distinct tone(s), capture at {}",
        zoom * 100.0,
        uniformity.distinct,
        path.display()
    ));
    Ok(None)
}

/// Where the pointer goes to stay on `target`, or `None` when the climb should
/// leave it: past [`FOLLOW_EDGE_FROM`], or with the target off the canvas,
/// where Ctrl+wheel is not a zoom.
///
/// Zoom-to-cursor holds a point to about half a per-notch tolerance, which
/// accumulates over a climb of a hundred notches.
fn on_target(session: &Session, canvas: LRect, target: DocPoint) -> Result<Option<WindowPoint>> {
    if zoom_now(session)? >= FOLLOW_EDGE_FROM {
        return Ok(None);
    }
    let Some((x, y)) = on_screen_now(session, canvas, target)? else {
        return Ok(None);
    };
    let fx = (x as f32 - canvas.min.x) / (canvas.max.x - canvas.min.x);
    let fy = (y as f32 - canvas.min.y) / (canvas.max.y - canvas.min.y);
    let inside = |f: f32| f > 0.01 && f < 0.99;
    Ok((inside(fx) && inside(fy)).then(|| at_fraction(canvas, fx, fy)))
}

/// The point of the photograph `label` nearest `at` where two neighbouring
/// pixels differ by [`EDGE_STEP`]: a drawn edge, which stays under the pointer
/// however far the climb goes on.
fn on_edge(
    ctx: &CheckContext,
    frame: &crate::coords::WindowFrame,
    canvas: LRect,
    at: WindowPoint,
    label: &str,
) -> Result<Option<WindowPoint>> {
    let image = Image::load_png(&ctx.out(&format!("zoom-gallery-{label}.png")))?;
    let shown = image.crop(frame.logical_to_capture_pixels(canvas));
    let (w, h) = (shown.width() as f32, shown.height() as f32);
    let fx = (at.x() - canvas.min.x) / (canvas.max.x - canvas.min.x);
    let fy = (at.y() - canvas.min.y) / (canvas.max.y - canvas.min.y);
    Ok(nearest_edge(&shown, fx * w, fy * h)
        .map(|(x, y)| at_fraction(canvas, (x as f32 + 0.5) / w, (y as f32 + 0.5) / h)))
}

/// The pixel nearest `(x, y)` that differs from its right or lower neighbour
/// by [`EDGE_STEP`], looking no closer than a tenth of `img` to its border.
fn nearest_edge(img: &Image, x: f32, y: f32) -> Option<(u32, u32)> {
    let step = |a: Rgb, b: Rgb| {
        let d = |p: u8, q: u8| (i32::from(p) - i32::from(q)).abs();
        d(a.r, b.r) + d(a.g, b.g) + d(a.b, b.b)
    };
    let far = |&(px, py): &(u32, u32)| (px as f32 - x).powi(2) + (py as f32 - y).powi(2);
    let (mx, my) = (img.width() / 10, img.height() / 10);
    (my..img.height() - my)
        .flat_map(|py| (mx..img.width() - mx).map(move |px| (px, py)))
        .filter(|&(px, py)| {
            let Some(here) = img.pixel(px, py) else {
                return false;
            };
            [img.pixel(px + 1, py), img.pixel(px, py + 1)]
                .into_iter()
                .flatten()
                .any(|next| step(here, next) >= EDGE_STEP)
        })
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let vocab = &ctx.profile.vocab;
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let pdf = driving::repo_fixture(FIXTURE, METHOD)?;
    let target = DocPoint::new(0, TARGET.0, TARGET.1);
    let ui_rect = vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;
    let page: PageGeometry = crate::fixture::page_geometry(&pdf)
        .ok_or_else(|| Error::new(format!("cannot read a page size from {}.", pdf.display())))?;

    let mut spec = LaunchSpec::new(&exe, ctx.out("zoom-gallery.trace.txt"));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();

    let pointer = offscreen(ctx, &mut spec, "zoom-gallery")?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    // This check climbs deliberately past the scale at which tiny-skia's pipeline
    // refuses a slice. `pdfcer-render` catches that panic and converts it into a
    // `RasterizerLimit`, which the canvas answers with a learned ceiling; the
    // caught panic still reaches stderr, so undeclared it fails a run whose every
    // assertion passed. `panic_was_converted` at the end requires the conversion,
    // so a worker that genuinely died is still caught.
    session.expect_thread_panic();
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(60);

    let trace = session.trace()?;
    let canvas = driving::declared(&trace, ui_rect, CANVAS_REGION)
        .ok_or_else(|| Error::new(format!("no `{CANVAS_REGION}`; is a document open?")))?;
    let frame = session.frame()?;

    // The pointer is aimed ONCE, in document coordinates, and then left
    // there. Ctrl+wheel is zoom-about-the-pointer, so the target stays under it
    // for the whole climb — which is both what makes the gallery show the same
    // structure at every magnification and what removes any need to re-aim as
    // the mapping changes underneath.
    let mapping = CanvasMapping::from_trace(&trace, vocab, page, target.page)?;
    let at = mapping.doc_to_window(DocPoint::new(target.page, target.x, target.y))?;
    pointer.hover(&session, at)?;
    report.note(format!(
        "aiming at page {} ({}, {})",
        target.page, target.x, target.y
    ));

    let mut at = at;
    for &tier in TIERS {
        // Roll until the application says it is at or past this tier. Asking it
        // rather than counting notches is what makes this survive a change to
        // the zoom ladder — and what lets the last rung mean "the ceiling,
        // wherever the operator has set it" rather than a number written here.
        let mut batches = 0;
        loop {
            let now = zoom_now(&session)?;
            if now >= tier || batches >= MAX_BATCHES {
                break;
            }
            let before = now;
            pointer.wheel(&session, at, BATCH as f32, true)?;
            session.settle(4);
            batches += 1;
            // Saturated below the tier: the operator's maximum-zoom setting is
            // lower than this rung. Not a defect — stop climbing and report.
            if batches > 2 && zoom_now(&session)? <= before {
                report.note(format!(
                    "stopped short of {:.0}%: the application saturated at {:.0}%, which is its \
                     configured maximum",
                    tier * 100.0,
                    before * 100.0
                ));
                break;
            }
        }
        if batches >= MAX_BATCHES {
            return Err(Error::new(format!(
                "after {MAX_BATCHES} batches the zoom was still below {:.0}% (it is {:.0}%). \
                 Either Ctrl+wheel lost its Ctrl and panned instead, or the ladder is refusing to \
                 step. SKIPPED rather than passed.",
                tier * 100.0,
                zoom_now(&session)? * 100.0
            )));
        }

        if let Some(p) = on_target(&session, canvas, target)? {
            at = p;
            pointer.hover(&session, at)?;
        }

        // Let the raster for this depth actually arrive. Generous, and the
        // reason is in `deep_zoom`'s own note: a settle that is too short does
        // not fail the check, it makes its evidence ambiguous — `drawn=0` from
        // a render still in flight is indistinguishable from a page that cannot
        // be drawn at all, and this check's whole product is the evidence.
        session.settle(200);

        let now = zoom_now(&session)?;
        let label = format!("{:013.0}", now * 100.0);
        if let Some(bad) = photograph(ctx, &session, &pointer, &frame, canvas, report, &label)? {
            return Ok(Some(bad));
        }
        if now >= FOLLOW_EDGE_FROM
            && let Some(p) = on_edge(ctx, &frame, canvas, at, &label)?
        {
            at = p;
            pointer.hover(&session, at)?;
        }
        if now < tier {
            // Saturated; every remaining tier is above the ceiling.
            break;
        }
    }

    pointer.gone(&session)?;
    if let Some(bad) = panic_was_converted(&session)? {
        return Ok(Some(bad));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::nearest_edge;
    use crate::image::Image;

    /// A 40-pixel square, dark from column `split` on.
    fn halves(split: u32) -> Image {
        let bgra = (0..40 * 40u32)
            .flat_map(|i| [if i % 40 < split { 220 } else { 90 }; 4])
            .collect();
        Image::from_bgra(40, 40, bgra).expect("a 40 x 40 image")
    }

    #[test]
    fn the_nearest_edge_is_on_the_row_asked_for() {
        assert_eq!(nearest_edge(&halves(30), 10.0, 20.0), Some((29, 20)));
    }

    #[test]
    fn one_tone_has_no_edge() {
        assert_eq!(nearest_edge(&halves(40), 10.0, 20.0), None);
    }
}
