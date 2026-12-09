//! `print_service_hands_a_booklet_pdf` — the print-service device (the only
//! printer on Android) is offered in the Print window, and a Booklet job on it
//! is handed over as one PDF of engine-composed sheets, not spooled.
//!
//! On the desktop the device is listed, first and selected, only under
//! `PDFCER_DIAG_PRINT_SERVICE`, which also names the file the PDF is written
//! to. Opens Print (dry run, off the desktop, scripted pointer) on
//! `labelled-pages.pdf`, chooses Booklet and presses Print. Oracle: a
//! `print-direct-compose` line with `shape=booklet sheets=2`, a
//! `print-service-pdf` line, no `print-spool-done`, and the file starts `%PDF`.

use crate::checks::driving::{SHELL_DIAG_ENV, repo_fixture};
use crate::checks::region_press::press_region;
use crate::checks::{Check, CheckContext, CheckReport};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

const OFFSCREEN: &str = "-4200,-4200,1400,900";
const FIXTURE: &str = "labelled-pages.pdf";
const METHOD: &str = "A four-page PDF of one page size and no /Rotate, so a booklet is one sheet, two sides. Rebuild it from its PROVENANCE file.";
const COMPOSE: &str = "print-direct-compose"; // ui-text-exempt: trace event name
const HANDED: &str = "print-service-pdf"; // ui-text-exempt: trace event name
const SPOOLED: &str = "print-spool-done";
const BOOKLET: &str = "print.impose.booklet";
const PRINT: &str = "dialog.buttons.accept";

pub struct PrintServiceHandsABookletPdf;

impl Check for PrintServiceHandsABookletPdf {
    fn name(&self) -> &'static str {
        "print_service_hands_a_booklet_pdf"
    }

    fn defect(&self) -> &'static str {
        "The print-service device is missing from Print, or a Booklet job on it is spooled or handed over as anything but composed sheets"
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

fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    out: &str,
) -> Result<(Session, ScriptedPointer)> {
    let exe = ctx
        .resolve_exe()
        .ok_or_else(|| Error::new("no binary to drive. Pass --exe, or build the default."))?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let doc = ctx.out(FIXTURE);
    std::fs::copy(repo_fixture(FIXTURE, METHOD)?, &doc)
        .map_err(|e| Error::new(format!("copying {FIXTURE}: {e}")))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out("print_service.trace.txt"));
    spec.pdf = Some(doc);
    for (k, v) in [
        (ctx.profile.diag_env.0, ctx.profile.diag_env.1),
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
        ("PDFCER_DIAG_INVOKE", "file.print"),
        ("PDFCER_DIAG_PRINT_DRY_RUN", "1"),
        ("PDFCER_DIAG_PRINT_SERVICE", out),
    ] {
        spec.env.push((k.to_owned(), v.to_owned()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out("print_service.pointer.txt"))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(60);
    Ok((session, pointer))
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let out = ctx.out("print-service.pdf");
    let _ = std::fs::remove_file(&out);
    let (session, pointer) = launch(ctx, report, &out.to_string_lossy())?;
    let features = session
        .trace()?
        .last("print-features")
        .map(|l| l.raw.clone());
    report.note(format!("{features:?}"));
    press_region(&session, &pointer, BOOKLET, "print.")?;
    session.settle(60);
    press_region(&session, &pointer, PRINT, "dialog.")?;
    session.settle(120);
    let trace = session.trace()?;
    let composed = trace.last(COMPOSE).map(|l| l.raw.clone());
    let handed = trace.last(HANDED).map(|l| l.raw.clone());
    let spooled = trace.last(SPOOLED).map(|l| l.raw.clone());
    pointer.gone(&session)?;
    report.note(format!("{composed:?} {handed:?}"));
    if let Some(spooled) = spooled {
        return Ok(Some(format!(
            "★★★ the job was spooled to a driver: `{spooled}`."
        )));
    }
    let Some(handed) = handed else {
        return Ok(Some(format!(
            "★★★ Print was pressed and no `{HANDED}` line followed: nothing was handed over."
        )));
    };
    let Some(composed) = composed.clone().filter(|c| {
        ["shape=booklet", "sheets=2"]
            .iter()
            .all(|f| c.split_whitespace().any(|w| w == *f))
    }) else {
        return Ok(Some(format!(
            "★★★ `{handed}` was not a booklet of 2 composed sides: compose line {composed:?}."
        )));
    };
    let bytes = std::fs::read(&out).unwrap_or_default();
    if !bytes.starts_with(b"%PDF") {
        return Ok(Some(format!(
            "★★★ `{composed}` traced but the handed file is not a PDF ({} bytes).",
            bytes.len()
        )));
    }
    report.artifact(out);
    Ok(None)
}
