//! `print_booklets_several_per_sheet` — the Print dialog's booklet band
//! controls reach the plan sent to the printer and the preview.
//!
//! Driven like `print_several_pages_per_sheet_and_booklets` (dry run, off the
//! desktop, scripted pointer) on `print-impose.pdf`, five Letter pages:
//! Booklet, then Booklets per sheet typed as 2, then each control in turn.
//! Oracle, on the `print-plan` line after each step:
//!
//! - per sheet 2: `booklet_per_sheet=2`, and `booklet_fed=1`: the two booklet
//!   sheets share one printed sheet, where one per sheet feeds two.
//! - Cut marks ticked: `cut_lines=` above 0. Off by default, so 0 before.
//! - One-sided, pasted: `band_sides=pasted` and `impose_duplex=simplex`;
//!   two-sided booklets go short-edge.
//! - Assembly steps on an extra page: `instruction_lines=` above 0.
//!
//! And in the preview's pixels: a row across the middle third of the first
//! sheet is mostly dark with cut marks ticked and not before (the cut between
//! the two booklets); the last sheet, the steps page, carries ink.

use crate::checks::driving::declared_in;
use crate::checks::print_impose::{choose, expect, launch};
use crate::checks::print_route::count;
use crate::checks::{Check, CheckContext};
use crate::coords::WindowPoint;
use crate::error::{Error, Result};
use crate::image::Image;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::pixels::relative_luminance;
use crate::report::CheckReport;

const UI_RECT: &str = "ui-rect";
const PER_SHEET: &str = "print.impose.per-sheet";
const PAGE: &str = "print.preview.sheet";
const NEXT: &str = "print.preview.next";
/// Below this a pixel is not bare paper. A 0.5 pt line at the fitted
/// preview size is a fraction of a pixel, so it shows as a light grey row.
const PAPER: f64 = 0.98;

/// See the module documentation.
pub struct PrintBookletsSeveralPerSheet;

impl Check for PrintBookletsSeveralPerSheet {
    fn name(&self) -> &'static str {
        "print_booklets_several_per_sheet"
    }

    fn defect(&self) -> &'static str {
        "the Print dialog's booklets-per-sheet, cut marks, printed sides or assembly steps do \
         not change what is sent to the printer or what the preview shows"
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

struct Run<'a> {
    ctx: &'a CheckContext,
    session: Session,
    pointer: ScriptedPointer,
}

impl Run<'_> {
    /// The preview sheet's luminance, row by row, from a screenshot to `stem`.
    fn preview(&self, report: &mut CheckReport, stem: &str) -> Result<Vec<Vec<f64>>> {
        // The sheet's region is retired while a changed sheet renders.
        let mut found = None;
        for _ in 0..40 {
            found = declared_in(&self.session.trace()?, UI_RECT, PAGE);
            if found.is_some() {
                break;
            }
            self.session.settle(15);
        }
        let (rect, _) = found
            .ok_or_else(|| Error::new(format!("no `{PAGE}` region: the preview drew no sheet.")))?;
        let band = self.session.frame()?.logical_to_capture_pixels(rect);
        let png = self.ctx.out(&format!("{stem}.png"));
        self.pointer.screenshot(&self.session, &png)?;
        let img = Image::load_png(&png)?;
        report.artifact(png);
        let (x0, x1) = (band.x + band.w / 10, band.x + band.w * 9 / 10);
        Ok((band.y + 2..band.y + band.h.saturating_sub(2))
            .map(|y| {
                (x0..x1)
                    .filter_map(|x| img.pixel(x, y))
                    .map(relative_luminance)
                    .collect()
            })
            .collect())
    }

    /// Type `2` into Booklets per sheet; the plan line after it.
    fn two_per_sheet(&self) -> Result<String> {
        let trace = self.session.trace()?;
        let (rect, vp) = declared_in(&trace, UI_RECT, PER_SHEET).ok_or_else(|| {
            Error::new(format!("no `{PER_SHEET}` region after choosing Booklet."))
        })?;
        let (s, p) = (&self.session, &self.pointer);
        p.click_in(s, vp.as_deref(), WindowPoint::centre_of(rect))?;
        s.settle(12);
        p.key(s, vp.as_deref(), "A", Some("ctrl"))?;
        p.type_text(s, vp.as_deref(), "2")?;
        p.key(s, vp.as_deref(), "Enter", None)?;
        s.settle(40);
        Ok(s.trace()?
            .last("print-plan")
            .map(|l| l.raw.clone())
            .unwrap_or_default())
    }
}

/// Whether some row in the middle third is off-white across most of its width.
fn has_cut_across(rows: &[Vec<f64>]) -> bool {
    let third = rows.len() / 3;
    rows[third..rows.len() - third].iter().any(|row| {
        let dark = row.iter().filter(|l| **l < PAPER).count();
        !row.is_empty() && dark * 10 > row.len() * 8
    })
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, pointer) = launch(ctx, report, "print_impose_bands")?;
    let run = Run {
        ctx,
        session,
        pointer,
    };
    let booklet = choose(&run.session, &run.pointer, "booklet")?;
    if let Some(failure) = expect("Booklet", &booklet, &["impose=booklet", "booklet_fed=2"]) {
        return Ok(Some(failure));
    }
    let two = run.two_per_sheet()?;
    report.note(two.clone());
    if let Some(failure) = expect(
        "Booklets per sheet typed as 2",
        &two,
        &["booklet_per_sheet=2", "booklet_fed=1", "cut_lines=0"],
    ) {
        return Ok(Some(failure));
    }
    if has_cut_across(&run.preview(report, "print_impose_bands.uncut")?) {
        return Ok(Some(
            "★★★ the preview shows a line across the sheet before Cut marks is ticked: the \
             cut-line oracle sees something else."
                .to_owned(),
        ));
    }
    let cut = choose(&run.session, &run.pointer, "cut-marks")?;
    report.note(cut.clone());
    if count(&cut, "cut_lines") == 0 {
        return Ok(Some(format!(
            "★★★ Cut marks ticked sent no cut lines: `{cut}`."
        )));
    }
    run.session.settle(30);
    if !has_cut_across(&run.preview(report, "print_impose_bands.cut")?) {
        return Ok(Some(
            "★★★ Cut marks ticked: the plan has cut lines and the preview shows none.".to_owned(),
        ));
    }
    sides_and_steps(&run, report)
}

/// One-sided pasted bands, then the steps page: plan and preview.
fn sides_and_steps(run: &Run, report: &mut CheckReport) -> Result<Option<String>> {
    let (s, p) = (&run.session, &run.pointer);
    choose(s, p, "band-sides")?;
    let pasted = choose(s, p, "band-sides.1")?;
    report.note(pasted.clone());
    if let Some(failure) = expect(
        "One-sided, pasted",
        &pasted,
        &["band_sides=pasted", "impose_duplex=simplex"],
    ) {
        return Ok(Some(failure));
    }
    choose(s, p, "instructions")?;
    let steps = choose(s, p, "instructions.1")?;
    report.note(steps.clone());
    if count(&steps, "instruction_lines") == 0 {
        return Ok(Some(format!(
            "★★★ Assembly steps on an extra page sent no printed steps: `{steps}`."
        )));
    }
    for _ in 0..2 {
        p.click_region(s, UI_RECT, NEXT)?;
        s.settle(30);
    }
    let page = run.preview(report, "print_impose_bands.steps")?;
    if !page.iter().flatten().any(|l| *l < 0.7) {
        return Ok(Some(
            "★★★ the last sheet, the assembly steps page, previews blank.".to_owned(),
        ));
    }
    p.gone(s)?;
    Ok(None)
}
