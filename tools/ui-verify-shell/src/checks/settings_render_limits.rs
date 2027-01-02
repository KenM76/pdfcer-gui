//! `a_low_page_limit_empties_the_page` — **a page-work limit typed into
//! Settings ▸ Slow or incomplete pages redraws the open page under it.**
//! Driven off the desktop with the scripted pointer.
//!
//! Design and rationale: `docs/modules/ui-verify-shell/checks/settings_render_limits.md`.

use super::dimdrive::{Fixture, into_view_of, launch_with, press, type_into, ui_rect_event};
use crate::checks::driving::{declared, declared_in, declared_names, list};
use crate::checks::scripteddrive::{setting_written, userdata};
use crate::checks::{Check, CheckContext};
use crate::coords::PageGeometry;
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;
use crate::trace::{Trace, TraceLine};

pub(super) const PLAIN: Fixture = Fixture {
    file: "checker-image.pdf",
    method: "Rebuild it with `python fixtures/checker-image.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 400.0,
        height_pt: 400.0,
    },
};
const KEY: &str = "max_page_content"; // ui-text-exempt: a settings-file key
pub(super) const OPEN_SETTINGS: &str = "file.settings";
pub(super) const DIALOG: &str = "dialog:settings";
const HEADING: &str = "settings.heading.limits";
pub(super) const PAGE_BODY: &str = "settings.page"; // ui-text-exempt: a trace region name
const OWN: &str = "settings.limits.max_page_content.own";
const FIELD: &str = "settings.limits.max_page_content.field";
pub(super) const SAVE: &str = "dialog:settings.save";
pub(super) const SAVED: &str = "settings-saved"; // ui-text-exempt: a trace event name
/// A finished render, on the worker or fast enough to finish within a frame.
const RENDERED: [&str; 2] = ["render-async-done", "render-inline"]; // ui-text-exempt: trace event names
/// Distinct tones in a render of a page with nothing drawn on it.
const BLANK_TONES: usize = 1;
/// Waits of [`WAIT_FRAMES`] for the redraw.
const WAITS: usize = 20;
const WAIT_FRAMES: u32 = 15;

/// See the module documentation.
pub struct ALowPageLimitEmptiesThePage;

impl Check for ALowPageLimitEmptiesThePage {
    fn name(&self) -> &'static str {
        "a_low_page_limit_empties_the_page"
    }

    fn defect(&self) -> &'static str {
        "Settings ▸ Slow or incomplete pages does not offer a limit, does not save it, or \
         leaves the open page drawn as it was"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

/// The page draws, the limit is set to nothing, the page is drawn empty.
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, pointer) = launch_with(ctx, report, &PLAIN, OPEN_SETTINGS, "limits", &[])?;
    let before = tones_after(&session, 0)?;
    report.note(format!("tones drawn before: {before:?}"));
    if before.is_none_or(|n| n <= BLANK_TONES) {
        return Err(Error::new(format!(
            "the page has nothing to lose: its renders read ink={before:?}. Is a low \
             limit already saved in this sandbox?"
        )));
    }
    if let Some(failure) = set_limit(ctx, &session, &pointer)? {
        return Ok(Some(failure));
    }
    let saved = session.trace()?.mark();
    press(ctx, &session, &pointer, SAVE)?;
    if session.trace()?.last_after(SAVED, saved).is_none() {
        return Ok(Some(format!(
            "Save was pressed and no `{SAVED}` line followed."
        )));
    }
    let after = tones_after(&session, saved)?;
    let _ = pointer.gone(&session);
    drop(session);
    let written = setting_written(&userdata(ctx)?, KEY);
    report.note(format!("tones drawn after: {after:?}; {KEY} = {written:?}"));
    Ok(verdict(after, written.as_deref()))
}

/// Open the page and give the limit the operator's own value, `0`.
fn set_limit(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let ui_rect = ui_rect_event(ctx)?;
    let trace = session.trace()?;
    if declared_in(&trace, ui_rect, DIALOG).is_none() {
        return Err(Error::new(format!(
            "`{OPEN_SETTINGS}` was invoked and no `{DIALOG}` appeared."
        )));
    }
    if declared_in(&trace, ui_rect, HEADING).is_none() {
        return Ok(Some(format!(
            "the Settings window declares no `{HEADING}`. Headings: {}.",
            list(&declared_names(&trace, ui_rect, "settings.heading."))
        )));
    }
    press(ctx, session, pointer, HEADING)?;
    into_view_of(ctx, session, pointer, OWN, PAGE_BODY)?;
    let trace = session.trace()?;
    if declared_in(&trace, ui_rect, OWN).is_none() {
        return Ok(Some(format!(
            "the page declares no `{OWN}`. Declared: {}.",
            list(&declared_names(&trace, ui_rect, "settings.limits."))
        )));
    }
    press(ctx, session, pointer, OWN)?;
    type_into(ctx, session, pointer, FIELD, "0")?;
    if declared(&session.trace()?, ui_rect, SAVE).is_none() {
        return Ok(Some(format!("the Settings window declares no `{SAVE}`.")));
    }
    Ok(None)
}

/// Tones in the newest completed render after trace line `mark`, waiting for
/// one to finish and for no newer one to replace it.
pub(super) fn tones_after(session: &Session, mark: usize) -> Result<Option<usize>> {
    let mut last = None;
    for _ in 0..WAITS {
        session.settle(WAIT_FRAMES);
        let now = newest_render(&session.trace()?, mark);
        if now.is_some() && now == last {
            break;
        }
        last = now;
    }
    Ok(last.map(|(_, tones)| tones))
}

/// The newest completed render after `mark`: its trace line and its tones.
fn newest_render(trace: &Trace, mark: usize) -> Option<(usize, usize)> {
    let tones = |l: &TraceLine| {
        let rendered = l.lineno > mark && RENDERED.contains(&l.event.as_str());
        // A cancelled render reads `ink=-1`, which is no count.
        rendered.then(|| l.get_usize("ink")).flatten()
    };
    trace
        .lines
        .iter()
        .rev()
        .find_map(|l| Some((l.lineno, tones(l)?)))
}

/// What the render and the settings file say, or nothing when both agree.
fn verdict(after: Option<usize>, written: Option<&str>) -> Option<String> {
    if written.is_none_or(|v| !v.starts_with('0')) {
        return Some(format!(
            "`{FIELD}` was given 0 and saved, and the settings file says {KEY} = {written:?}."
        ));
    }
    match after {
        None => Some(
            "the limit was saved and no render followed: the open page still shows the picture \
             drawn without it."
                .to_owned(),
        ),
        Some(n) if n > BLANK_TONES => Some(format!(
            "the page was redrawn with {n} tones although its limit allows no content: the \
             limit did not reach the renderer."
        )),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{newest_render, verdict};
    use crate::trace::Trace;

    #[test]
    fn only_an_empty_redraw_with_the_value_saved_passes() {
        assert!(verdict(Some(1), Some("0")).is_none());
        assert!(verdict(Some(9), Some("0")).is_some());
        assert!(verdict(None, Some("0")).is_some());
        assert!(verdict(Some(1), None).is_some());
        assert!(verdict(Some(1), Some("default")).is_some());
    }

    #[test]
    fn a_cancelled_render_and_one_before_the_mark_are_not_read() {
        let text = "pdfcer-diag render-async-done outcome=done ink=9\n\
                    pdfcer-diag settings-saved\n\
                    pdfcer-diag render-inline async=0 ink=1\n\
                    pdfcer-diag render-async-done outcome=cancelled ink=-1\n";
        let trace = Trace::parse(text, "pdfcer-diag");
        let saved = trace.last("settings-saved").expect("it parses").lineno;
        assert_eq!(newest_render(&trace, saved).map(|r| r.1), Some(1));
        assert_eq!(newest_render(&trace, trace.mark()), None);
    }
}
