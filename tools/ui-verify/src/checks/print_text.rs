//! `print_sends_text_as_text` — the Print dialog's Text as text switch sends
//! a vector page's text as characters in the document's own fonts, sends it
//! as shapes when clicked off, and is remembered.
//!
//! Driven like `print_route` (dry run, off the desktop, scripted pointer) on
//! `a1-titleblock.pdf`, one plain page whose text is in embedded TrueType
//! fonts. Three launches on one preferences file:
//!
//! 1. untouched: the spool says `vector=1` and `text_runs=` above 0.
//! 2. the switch clicked off: still `vector=1`, and `text_runs=0`.
//! 3. relaunch, clicked again: `text_runs=` above 0. An unremembered switch
//!    opens on, the click turns it off, and the count is 0. It also leaves
//!    the preference on for the checks that follow.
//!
//! Every spool must say `printed=false`.

use crate::checks::print_route::{count, round};
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::report::CheckReport;

const FIXTURE: &str = "a1-titleblock.pdf";
const SWITCH: &str = "print.text-as-text";

/// See the module documentation.
pub struct PrintSendsTextAsText;

impl Check for PrintSendsTextAsText {
    fn name(&self) -> &'static str {
        "print_sends_text_as_text"
    }

    fn defect(&self) -> &'static str {
        "the Print dialog sends text as shapes with Text as text on, or as characters with it \
         off, or does not remember the switch"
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
    let rounds: [(usize, &[&str], bool, &str); 3] = [
        (10, &[], true, "with the switch on by default"),
        (11, &[SWITCH], false, "with the switch clicked off"),
        (
            12,
            &[SWITCH],
            true,
            "relaunched with the switch clicked back on (0 means it was not remembered)",
        ),
    ];
    for (n, clicks, as_text, when) in rounds {
        let spool = round(ctx, report, n, FIXTURE, clicks)?;
        if !spool.contains("printed=false") {
            return Ok(Some(format!("★★★ a spool started a real job: `{spool}`.")));
        }
        if !spool.contains(" vector=1 ") {
            return Ok(Some(format!(
                "★★★ {FIXTURE} did not go as vector graphics {when}: `{spool}`."
            )));
        }
        if (count(&spool, "text_runs") > 0) != as_text {
            return Ok(Some(format!(
                "★★★ {FIXTURE} {when} sent its text {}: `{spool}`.",
                if as_text {
                    "as shapes"
                } else {
                    "as characters"
                }
            )));
        }
    }
    Ok(None)
}
