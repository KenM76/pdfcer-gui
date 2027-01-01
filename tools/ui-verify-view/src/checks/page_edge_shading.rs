//! `the_page_is_not_shaded_at_the_views_edges` — **white paper stays white
//! right up to the edge of the view** (O491).
//!
//! Design and rationale: `docs/modules/ui-verify-view/checks/page_edge_shading.md`.

use crate::checks::driving::{declared, repo_fixture};
use crate::checks::scripteddrive::{aim, launch_with, shot, zoom_to};
use crate::checks::{Check, CheckContext};
use crate::coords::{DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::image::Image;
use crate::report::CheckReport;

const FIXTURE: &str = "closed-square.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/closed-square.PROVENANCE.py`.";
const PAGE: PageGeometry = PageGeometry {
    width_pt: 400.0,
    height_pt: 300.0,
};
/// The square's top-left corner in PDF user space. Paper lies above and to
/// the left of it, past the view's top and left edges once zoomed in.
const CORNER: (f64, f64) = (100.0, 200.0);
/// The same corner in canvas points, y down.
const CORNER_CANVAS: (f32, f32) = (100.0, 100.0);
/// Deep enough that the page runs past all four edges of the view.
const ZOOM: f32 = 45.0;
/// How far in from an edge the paper is read, in points: inside the 20-point
/// band a scrolled area's fade covers.
const NEAR: [f32; 4] = [2.0, 4.0, 8.0, 14.0];
const VIEWPORT: &str = "canvas-viewport"; // ui-text-exempt: a trace region name

/// See the module documentation.
pub struct ThePageIsNotShadedAtTheViewsEdges;

impl Check for ThePageIsNotShadedAtTheViewsEdges {
    fn name(&self) -> &'static str {
        "the_page_is_not_shaded_at_the_views_edges"
    }

    fn defect(&self) -> &'static str {
        "a soft shadow is painted over the page along the edges of the view"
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
    let (session, pointer) = launch_with(ctx, report, &pdf, "page_edge_shading.trace.txt", &[])?;
    let view = declared(&session.trace()?, ui_rect, VIEWPORT)
        .ok_or_else(|| Error::new(format!("no `{VIEWPORT}` region.")))?;
    let mut at = aim(ctx, &session, PAGE, DocPoint::new(0, CORNER.0, CORNER.1))?;
    zoom_to(&session, &pointer, &mut at, CORNER_CANVAS, ZOOM, Some(view))?;
    pointer.gone(&session)?;
    let image = shot(&session, &pointer, &ctx.out("page_edge_shading.png"))?;
    let scale = session.frame()?.scale;
    // A tenth of the way along each edge: paper, clear of the square.
    let (across, down) = (
        view.min.x + view.width() * 0.1,
        view.min.y + view.height() * 0.1,
    );
    let at_px = |x: f32, y: f32| lightness(&image, x * scale, y * scale);
    let paper = at_px(across, down)?;
    if paper != 255 {
        return Err(Error::new(format!(
            "the page reads {paper} of 255 well inside the view, so this is not white paper."
        )));
    }
    let mut darkest = 255;
    for inset in NEAR {
        let (left, top) = (
            at_px(view.min.x + inset, down)?,
            at_px(across, view.min.y + inset)?,
        );
        report.note(format!(
            "{inset} pt in from the edge: left {left}, top {top}"
        ));
        darkest = darkest.min(left).min(top);
    }
    Ok(judge(darkest))
}

/// What is wrong with the `darkest` paper read near an edge, if anything.
fn judge(darkest: u8) -> Option<String> {
    (darkest < 255).then(|| {
        format!(
            "white paper reads {darkest} of 255 beside the edge of the view and 255 inside it, \
             so something is shading the page there."
        )
    })
}

/// The darkest channel of the pixel at a window position, in device pixels.
fn lightness(image: &Image, x: f32, y: f32) -> Result<u8> {
    image
        .pixel(x as u32, y as u32)
        .map(|p| p.r.min(p.g).min(p.b))
        .ok_or_else(|| Error::new("the view's edge is outside the picture of the window."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_white_passes() {
        assert_eq!(judge(255), None);
        assert!(judge(252).is_some());
    }
}
