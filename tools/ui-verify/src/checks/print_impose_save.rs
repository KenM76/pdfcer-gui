//! `imposition_saves_a_booklet_pdf` — File ▸ Print ▸ Imposition… opens the
//! Print window on Booklet, and its Save as PDF button writes the laid-out
//! sheets to a new file without printing.
//!
//! Driven off the desktop on `print-impose.pdf`, five Letter pages, with
//! `file.imposition` rung and the save dialog answered by
//! `PDFCER_DIAG_SAVE_PATH`. Oracle: the plan after opening says
//! `impose=booklet` (the command chose Booklet; Print opens on one page per
//! sheet), the trace has `print-save-pdf sides=4` (eight booklet pages on two
//! sheets, both sides), and the file exists and starts `%PDF`. The open
//! document is not the file written.

use crate::checks::print_impose::{expect, launch_with};
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::report::CheckReport;

const SAVE: &str = "print.save-pdf";

/// See the module documentation.
pub struct ImpositionSavesABookletPdf;

impl Check for ImpositionSavesABookletPdf {
    fn name(&self) -> &'static str {
        "imposition_saves_a_booklet_pdf"
    }

    fn defect(&self) -> &'static str {
        "Imposition… does not open on a booklet layout, or Save as PDF writes no laid-out file"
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
    let out = ctx.out("imposition-saved.pdf");
    let _ = std::fs::remove_file(&out);
    let out_s = out.to_string_lossy().into_owned();
    let (session, pointer) = launch_with(
        ctx,
        report,
        "print_impose_save",
        &[
            ("PDFCER_DIAG_INVOKE", "file.imposition"),
            ("PDFCER_DIAG_SAVE_PATH", out_s.as_str()),
        ],
    )?;
    let plan = session
        .trace()?
        .last("print-plan")
        .map(|l| l.raw.clone())
        .ok_or_else(|| Error::new("Imposition… opened no Print window: no `print-plan` line."))?;
    report.note(plan.clone());
    if let Some(failure) = expect("Imposition…", &plan, &["impose=booklet"]) {
        return Ok(Some(failure));
    }
    pointer.click_region(&session, "ui-rect", SAVE)?;
    session.settle(60);
    let saved = session
        .trace()?
        .last("print-save-pdf")
        .map(|l| l.raw.clone());
    report.note(format!("{saved:?}"));
    let Some(saved) = saved else {
        return Ok(Some(format!(
            "★★★ Save as PDF wrote nothing: no `print-save-pdf` line. Refusal: {:?}",
            session
                .trace()?
                .last("print-save-pdf-refused")
                .map(|l| l.raw.clone())
        )));
    };
    if !saved.split_whitespace().any(|w| w == "sides=4") {
        return Ok(Some(format!(
            "★★★ the saved booklet is not 4 sides: `{saved}`."
        )));
    }
    let bytes = std::fs::read(&out).unwrap_or_default();
    if !bytes.starts_with(b"%PDF") {
        return Ok(Some(format!(
            "★★★ the trace says saved but `{out_s}` is not a PDF ({} bytes).",
            bytes.len()
        )));
    }
    report.artifact(out);
    pointer.gone(&session)?;
    Ok(None)
}
