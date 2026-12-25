//! `read_mode_says_how_to_get_back_out` — while read mode is on, **the way out
//! is written on two surfaces, and it names the key the keymap actually
//! holds.**
//!
//! Design and rationale: `docs/modules/ui-verify-view/checks/read_mode_exit.md`.

use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

/// The command rung through `PDFCER_DIAG_INVOKE`.
const SUBJECT_ID: &str = "view.read_mode";

/// The trace event the dispatcher writes when read mode flips.
const TOGGLED: &str = "read-mode";

/// The trace event the status bar's exit line writes.
const EXIT_LINE: &str = "read-mode-exit";

/// The trace event the frame writes when the window title changes.
const TITLE: &str = "window-title";

/// The region the status bar publishes for the exit line.
const REGION: &str = "status-group:read-mode-exit";

/// The status bar's own content strip, for the containment note.
const REGION_BAR: &str = "status-bar";

/// The rect-publishing event every named region uses.
const UI_RECT: &str = "ui-rect";

/// See the module documentation.
pub struct ReadModeSaysHowToGetBackOut;

impl Check for ReadModeSaysHowToGetBackOut {
    fn name(&self) -> &'static str {
        "read_mode_says_how_to_get_back_out"
    }

    fn defect(&self) -> &'static str {
        "read mode hides the ribbon, and the only control that turns it off is on the ribbon — so \
         nothing on screen says how to get the application back, and the operator reported \
         exactly that: \"I didn't see a way to get back out of read mode\""
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        super::dimdrive::run_on_with(
            self,
            ctx,
            &crate::checks::fixtures::NON_NAVIGATION_LINKS,
            SUBJECT_ID,
            "read_mode_exit",
            &[],
            drive,
        )
    }
}

fn drive(
    _: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    _: &ScriptedPointer,
) -> Result<Option<String>> {
    let trace = session.trace()?;

    // --- the command has to have run at all --------------------------------
    let Some(toggled) = trace.last(TOGGLED) else {
        return Err(Error::new(format!(
            "`{SUBJECT_ID}` was never dispatched: no `{TOGGLED}` line"
        )));
    };
    if toggled.get("on") != Some("true") {
        return Err(Error::new(format!(
            "`{SUBJECT_ID}` left read mode off: `{}`",
            toggled.raw.trim()
        )));
    }

    // --- the two titles, before and after ----------------------------------
    let titles: Vec<String> = trace
        .events(TITLE)
        .map(|l| title_of(&l.raw))
        .filter(|t| !t.is_empty())
        .collect();
    let (Some(first), Some(last)) = (titles.first(), titles.last()) else {
        return Err(Error::new(format!("no `{TITLE}` line in the trace")));
    };
    if first == last {
        return Err(Error::new(format!(
            "the window title never changed: {first:?}"
        )));
    }
    report.note(format!("title before read mode: {first:?}"));
    report.note(format!("title in read mode:     {last:?}")); // string-gap-exempt: a value column in a report line, not a lost continuation

    // --- the status bar's line ---------------------------------------------
    let Some(exit) = trace.last(EXIT_LINE) else {
        return Ok(Some(format!(
            "no `{EXIT_LINE}` line: the status bar does not say how to leave"
        )));
    };
    let chord = exit.get("chord").unwrap_or_default().to_owned();
    let line = exit.get("line").unwrap_or_default().to_owned();
    report.note(format!("status line: {line:?}"));

    if chord.is_empty() {
        return Ok(Some(format!(
            "the keymap holds no chord for `{SUBJECT_ID}`: {line:?}"
        )));
    }
    report.note(format!("the keymap resolved the chord {chord:?}"));

    // --- the identity this check exists for ----------------------------
    if !line.contains(&chord) {
        return Ok(Some(format!(
            "the line does not name the bound chord {chord:?}: {line:?}"
        )));
    }

    let Some(prefix) = last.strip_suffix(first.as_str()) else {
        return Ok(Some(format!(
            "the read-mode title must END with the ordinary one, which a taskbar truncates last: {first:?}, {last:?}"
        )));
    };
    let prefix = prefix.trim();
    if prefix.is_empty() {
        return Ok(Some(format!(
            "the read-mode title added nothing to the ordinary one: {last:?}"
        )));
    }
    report.note(format!("the title gained the prefix {prefix:?}"));

    if !prefix.contains(&chord) {
        return Ok(Some(format!(
            "the title prefix does not name {chord:?}: {prefix:?}"
        )));
    }

    // --- the absence half, on a run that reached the state --------------
    if first.contains(prefix) {
        return Ok(Some(format!(
            "the exit statement is in the ordinary title too: {first:?}"
        )));
    }
    if first.contains(&chord) {
        return Ok(Some(format!(
            "the ordinary title already names {chord:?}: {first:?}"
        )));
    }

    // --- the line occupies pixels, not merely a trace ----------------------
    //
    // A sentence that was constructed and never laid out is indistinguishable
    // in a trace from one the operator can read. This is the cheap half of the
    // "on screen and legible" claim the other named regions on this bar make.
    let rect = trace
        .events(UI_RECT)
        .filter(|l| l.get("name") == Some(REGION))
        .last()
        .and_then(|l| l.get_rect("rect"));
    let Some(rect) = rect else {
        return Ok(Some(format!("the status bar published no `{REGION}` rect")));
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Ok(Some(format!("the read-mode line has no area: {rect:?}")));
    }
    report.note(format!("the line occupies {rect:?}"));

    if let Some(bar) = trace
        .events(UI_RECT)
        .filter(|l| l.get("name") == Some(REGION_BAR))
        .last()
        .and_then(|l| l.get_rect("rect"))
    {
        if bar.contains_rect(rect) {
            report.note(format!("…inside the status bar's strip {bar:?}"));
        } else {
            return Ok(Some(format!(
                "the line at {rect:?} is not inside the status bar {bar:?}"
            )));
        }
    }

    Ok(None)
}

/// The title out of a `window-title "…"` line.
fn title_of(raw: &str) -> String {
    raw.trim()
        .rsplit_once(TITLE)
        .map_or(String::new(), |(_, rest)| {
            rest.trim().trim_matches('"').to_owned()
        })
}
