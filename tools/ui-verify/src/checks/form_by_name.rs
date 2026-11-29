//! `a_form_bound_by_name_shows_its_values` — a dynamic XFA form whose fields
//! bind their data by name, as LiveCycle saves most forms, opens Form preview
//! with the data's values filled in.
//!
//! Driven off the desktop on `fixtures/xfa-by-name.pdf`: no field carries a
//! `<bind>`, so `tenant` and `rent` match the data groups `form1/body` by
//! name. Oracle: the window opens by itself and its `form-preview` line
//! carries `values=2 merge_warnings=0`. A merge that binds only by data
//! reference reads `values=0`, which is how this check fails.

use crate::checks::driving::declared;
use crate::checks::form_preview::launch;
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::report::CheckReport;

const FIXTURE: &str = "xfa-by-name.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/xfa-by-name.PROVENANCE.py`.";
const DRAWN: &str = "form-preview";
const REGION: &str = "dialog:form-preview";

/// See the module documentation.
pub struct AFormBoundByNameShowsItsValues;

impl Check for AFormBoundByNameShowsItsValues {
    fn name(&self) -> &'static str {
        "a_form_bound_by_name_shows_its_values"
    }

    fn defect(&self) -> &'static str {
        "a form whose fields bind their data by name opens Form preview with every field empty"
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
    let l = launch(ctx, report, FIXTURE, METHOD, "form_by_name", false)?;
    let trace = l.session.trace()?;
    let Some(line) = trace.last(DRAWN) else {
        return Ok(Some(format!(
            "★★★ no `{DRAWN}` line followed the open: the form was never drawn. Trace: {}.",
            l.session.trace_path().display()
        )));
    };
    report.note(line.raw.clone());
    let expect = [("pages", "1"), ("values", "2"), ("merge_warnings", "0")];
    if let Some((k, v)) = expect.iter().find(|(k, v)| line.get(k) != Some(*v)) {
        return Ok(Some(format!(
            "★★★ `{}` must carry {k}={v}: tenant and rent match the data group form1/body by name.",
            line.raw
        )));
    }
    if declared(&trace, l.ui_rect, REGION).is_none() {
        return Ok(Some(format!(
            "★★★ the form was drawn but no `{REGION}` region was declared: the window never showed."
        )));
    }
    Ok(None)
}
