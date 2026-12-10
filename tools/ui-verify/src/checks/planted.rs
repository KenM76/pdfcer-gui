//! Checks that plant preferences before a launch, and leave none behind.

use super::scripteddrive::userdata;
use crate::checks::{Check, CheckContext, CheckReport};
use crate::error::{Error, Result};

/// Write `prefs` as the sandbox's preferences file.
pub(super) fn plant(ctx: &CheckContext, prefs: &str) -> Result<()> {
    crate::sandbox::write_prefs(&userdata(ctx)?, prefs)
        .map_err(|e| Error::new(format!("could not plant the preferences: {e}")))
}

/// Run `drive`, reset the sandbox's preferences whatever it found, and report:
/// `Some` is the failure.
pub(super) fn run(
    check: &dyn Check,
    ctx: &CheckContext,
    drive: impl FnOnce(&CheckContext, &mut CheckReport) -> Result<Option<String>>,
) -> CheckReport {
    let mut report = CheckReport::new(check.name(), check.defect());
    let driven = drive(ctx, &mut report);
    if let Ok(dir) = userdata(ctx) {
        let _ = crate::sandbox::reset_prefs(&dir);
    }
    match driven {
        Ok(Some(failure)) => report.fail(failure),
        Ok(None) => report.pass(),
        Err(why) => report.from_error(&why),
    }
}
