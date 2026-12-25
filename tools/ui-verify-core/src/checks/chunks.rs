//! What the canvas painter last said about a text block's chunk boxes, and the
//! names a chunk check aims and waits on, and pressing the switch that shows
//! the boxes. Read by the text, objects and security families alike.

use crate::checks::driving::{
    INVOKE_EVENT, TAB_EVENT, VIEW_TAB, declared, declared_names, declared_or_in_overflow, list,
    shell_trace,
};
use crate::checks::scriptedmarks::{SWITCH_EVENT, TOGGLE_ID, TOGGLE_REGION, toggle_invokes};
use crate::error::Result;
use crate::input::Click;
use crate::launch::Session;
use crate::report::CheckReport;
use crate::trace::Trace;

/// The mode whose canvas selects page content. Read refuses the click by
/// design, and a check that skipped this step would report the mode gate as a
/// selection defect.
pub const MODE: &str = "edit";

/// The page region, so a failure can say whether a sheet was drawn at all.
pub const PAGE_REGION: &str = "page"; // ui-text-exempt: a trace region name, never displayed

/// `canvas-chunks page=N drawn=N` — written when boxes were painted.
pub const DRAWN_EVENT: &str = "canvas-chunks"; // ui-text-exempt: a trace event name, never displayed

/// `canvas-chunks-declined reason=…` — written when none were.
pub const DECLINED_EVENT: &str = "canvas-chunks-declined"; // ui-text-exempt: a trace event name, never displayed

/// `canvas-selection … first=` — read only to tell *the click missed* from
/// *the boxes are broken* when the painter says nothing.
pub const SELECTION_EVENT: &str = "canvas-selection"; // ui-text-exempt: a trace event name, never displayed

/// How many chunks `fixtures/paragraph.pdf`'s one text object holds.
///
/// Six `Tm`-led `Tj` operators on six baselines 16 pt apart. An equality rather
/// than a floor, for the reason in the header.
pub const EXPECTED_CHUNKS: usize = 6;

/// What the painter last said about the chunk boxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// `canvas-chunks page=N drawn=N`.
    Drawn {
        /// The page it painted on.
        page: usize,
        /// How many boxes.
        count: usize,
    },
    /// `canvas-chunks-declined reason=…`, carrying a `canvas::chunks::Declined`.
    Declined(String),
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Drawn { page, count } => write!(f, "{DRAWN_EVENT} page={page} drawn={count}"),
            Self::Declined(reason) => write!(f, "{DECLINED_EVENT} reason={reason}"),
        }
    }
}

/// The newest of the two lines after `after`, or `None` if neither was written.
pub fn verdict(trace: &Trace, after: usize) -> Option<Verdict> {
    let drawn = trace.last_after(DRAWN_EVENT, after);
    let declined = trace.last_after(DECLINED_EVENT, after);
    let newest = match (drawn, declined) {
        (Some(d), Some(x)) if x.lineno > d.lineno => x,
        (Some(d), _) => d,
        (None, Some(x)) => x,
        (None, None) => return None,
    };
    if newest.event == DRAWN_EVENT {
        return Some(Verdict::Drawn {
            page: newest.get_usize("page").unwrap_or(usize::MAX),
            count: newest.get_usize("drawn").unwrap_or(0),
        });
    }
    Some(Verdict::Declined(
        newest.get("reason").unwrap_or("unstated").to_owned(),
    ))
}

/// Press the ribbon toggle once, and answer whether two of the three
/// subsystems agree it was pressed. `Ok(Some(_))` is a failure message.
pub fn press_the_toggle(
    session: &Session,
    driver: &impl Click,
    ui_rect: &str,
    want: bool,
    report: &mut CheckReport,
) -> Result<Option<String>> {
    // The tab first, and only if the item is not already on the band: a tab
    // click is cheap but it is not free.
    if declared(&session.trace()?, ui_rect, TOGGLE_REGION).is_none() {
        let trace = session.trace()?;
        let Some(tab) = declared(&trace, ui_rect, VIEW_TAB.0) else {
            return Ok(Some(format!(
                "no `{}` region, so the tab carrying the toggle is not on screen and the pointer \
                 route to it cannot be measured. Tabs declared: {}.",
                VIEW_TAB.0,
                list(&declared_names(&trace, ui_rect, "ribbon.tab."))
            )));
        };
        driver.click_rect(session, tab)?;
        session.settle(14);
        if !shell_trace(session)?
            .events(TAB_EVENT)
            .any(|l| l.get("tab") == Some(VIEW_TAB.1))
        {
            return Ok(Some(format!(
                "the click on `{}` produced no `{TAB_EVENT} tab={}` line, so the View tab did \
                 not open.",
                VIEW_TAB.0, VIEW_TAB.1
            )));
        }
    }

    let Some(item) = declared_or_in_overflow(session, driver, ui_rect, TOGGLE_REGION)? else {
        return Ok(Some(format!(
            "★★★ THE SWITCH IS REGISTERED AND UNREACHABLE: the View tab declares no \
             `{TOGGLE_REGION}`, on the band, in a collapsed group or in the overflow. The \
             command exists — `shell::commands::catalog::view` registers it and the ledger \
             counts it — so this is a manifest that never names it, which is the one shape \
             **R8** cannot catch by itself: registering a command is how the GUI learns a \
             capability exists, and an item nobody wrote is a capability nobody can use. Items \
             declared: {}.",
            list(&declared_names(
                &session.trace()?,
                ui_rect,
                "ribbon.item.view."
            ))
        )));
    };

    // Before/after rather than "did it ever happen": this check presses the
    // same control up to three times in one run.
    let invokes_before = toggle_invokes(session)?;
    let mark = session.trace()?.mark();
    driver.click_rect(session, item)?;
    session.settle(22);

    if toggle_invokes(session)? <= invokes_before {
        return Ok(Some(format!(
            "★★ THE CONTROL DID NOT TAKE THE CLICK: no new `{INVOKE_EVENT} id={TOGGLE_ID}` line \
             after a click on `{TOGGLE_REGION}`. The item is drawn and the pointer landed on it, \
             so either the item names a command the registry does not hold — in which case the \
             shell drops it and the rect belongs to something else — or its enablement condition \
             is false and it is greyed. Trace: {}.",
            session.trace_path().display()
        )));
    }
    let trace = session.trace()?;
    let Some(switched) = trace.last_after(SWITCH_EVENT, mark) else {
        return Ok(Some(format!(
            "★★★ THE COMMAND ARRIVED AND CHANGED NOTHING: `{INVOKE_EVENT} id={TOGGLE_ID}` was \
             traced and no `{SWITCH_EVENT} enabled=…` line followed it. The dispatch is the only \
             caller of `canvas::chunks::set_enabled`, so the id reached the shell and no arm \
             took it — `app::dispatch::navigate::handles` claiming an id its `match` does not \
             answer is exactly this shape. Trace: {}.",
            session.trace_path().display()
        )));
    };
    let wanted = if want { "true" } else { "false" };
    if switched.get("enabled") != Some(wanted) {
        return Ok(Some(format!(
            "★★ THE SWITCH WENT THE WRONG WAY: expected `{SWITCH_EVENT} enabled={wanted}` and \
             got `{}`. The arm toggles the LIVE answer, so a build reading the persisted one \
             here flips against a value the once-a-frame mirror is about to overwrite. Trace: \
             {}.",
            switched.raw,
            session.trace_path().display()
        )));
    }
    report.note(format!("★ the toggle was pressed: `{}`", switched.raw));
    Ok(None)
}
