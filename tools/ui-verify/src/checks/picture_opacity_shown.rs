//! `a_faded_picture_draws_faded` — a picture under a fill opacity draws faded
//! on the canvas, the same colour as a shape under the same opacity.
//!
//! Driven off the desktop on `fixtures/image-alpha.pdf`: a red shape and a red
//! picture side by side, both under `/ca 0.5`. The shape is the control: the
//! renderer fades a path, so its colour is what a faded picture must draw. A
//! renderer that ignores the opacity for pictures draws the picture solid red.

use super::dimdrive::launch_path;
use crate::checks::driving;
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::geom::{LRect, PixRect, Pt};
use crate::image::Image;
use crate::launch::Session;
use crate::report::CheckReport;

const INVOKE: &str = "mode.review"; // ui-text-exempt: a command id
const FIXTURE: &str = "image-alpha.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/image-alpha.PROVENANCE.py`.";
/// Centres, in PDF points, of the shape (control) and the picture.
const SHAPE: (f64, f64) = (100.0, 100.0);
const PICTURE: (f64, f64) = (300.0, 100.0);
/// Largest per-channel gap between the two averages that still reads as one
/// colour. Solid red against a faded red differs by about 127 in green.
const SAME: u32 = 24;

/// See the module documentation.
pub struct AFadedPictureDrawsFaded;

impl Check for AFadedPictureDrawsFaded {
    fn name(&self) -> &'static str {
        "a_faded_picture_draws_faded"
    }

    fn defect(&self) -> &'static str {
        "a picture given a transparency draws solid on the canvas, though the saved file and \
         Acrobat draw it faded"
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

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let doc = ctx.out("image_alpha.pdf");
    let source = driving::repo_fixture(FIXTURE, METHOD)?;
    std::fs::copy(&source, &doc)
        .map_err(|e| Error::new(format!("copying {}: {e}", source.display())))?;
    let page = crate::fixture::page_geometry(&doc)
        .ok_or_else(|| Error::new(format!("no page size in {}.", source.display())))?;
    let (session, pointer) = launch_path(ctx, report, doc, INVOKE, "image_alpha", &[])?;
    report.artifact(session.trace_path().to_path_buf());
    session.settle(60);
    let png = ctx.out("image-alpha.png");
    pointer.screenshot(&session, &png)?;
    report.artifact(&png);
    let shot = Image::load_png(&png)?;
    let shape = mean(&shot, region(ctx, &session, page, SHAPE)?);
    let picture = mean(&shot, region(ctx, &session, page, PICTURE)?);
    pointer.gone(&session)?;
    report.note(format!("shape {shape:?}, picture {picture:?}"));
    let (Some(shape), Some(picture)) = (shape, picture) else {
        return Ok(Some(
            "a sampled region fell outside the capture; nothing was measured.".to_owned(),
        ));
    };
    if shape.1 < 60 || shape.0 < 200 {
        return Ok(Some(format!(
            "the control shape draws {shape:?}, not a faded red: the page was not drawn where \
             the check looked, so the picture cannot be judged."
        )));
    }
    let gap = |a: u32, b: u32| a.abs_diff(b);
    if gap(shape.0, picture.0) > SAME
        || gap(shape.1, picture.1) > SAME
        || gap(shape.2, picture.2) > SAME
    {
        return Ok(Some(format!(
            "★★★ the picture draws {picture:?} where the shape under the same opacity draws \
             {shape:?}: the picture's transparency is not shown."
        )));
    }
    Ok(None)
}

/// The capture pixels of a 40-point square centred on `centre` on page 0.
fn region(
    ctx: &CheckContext,
    session: &Session,
    page: PageGeometry,
    (cx, cy): (f64, f64),
) -> Result<PixRect> {
    let mapping = CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, page, 0)?;
    let a = mapping.doc_to_window(DocPoint::new(0, cx - 20.0, cy - 20.0))?;
    let z = mapping.doc_to_window(DocPoint::new(0, cx + 20.0, cy + 20.0))?;
    let rect = LRect::new(
        Pt::new(a.x().min(z.x()), a.y().min(z.y())),
        Pt::new(a.x().max(z.x()), a.y().max(z.y())),
    );
    Ok(session.frame()?.logical_to_capture_pixels(rect))
}

/// The mean colour in `px`, or `None` when it holds no pixel.
fn mean(image: &Image, px: PixRect) -> Option<(u32, u32, u32)> {
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for p in image.pixels_in(px) {
        r += u32::from(p.r);
        g += u32::from(p.g);
        b += u32::from(p.b);
        n += 1;
    }
    (n > 0).then(|| (r / n, g / n, b / n))
}
