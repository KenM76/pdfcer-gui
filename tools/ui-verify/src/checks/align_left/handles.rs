//! The Align check's on-canvas handles phase: with all three boxes selected
//! at their fixture positions, press the panel's handles switch,
//! then click the handle on the selection's left edge. It must move exactly
//! as the panel's Align left does — boxes 1 and 2 to box 0's left edge, one
//! step — and the handles must be absent before the switch is on.

use crate::checks::driving::declared;
use crate::error::Result;
use crate::input::Driver;
use crate::launch::Session;
use crate::report::CheckReport;
use crate::sys::vk;

const TOGGLE: &str = "handles";
const LEFT_HANDLE: &str = "handle.left";
const MOVED_EVENT: &str = "move-each-applied"; // ui-text-exempt: a trace event name, never displayed
/// Align left, as the panel's own press moved them: box 0's left edge is
/// x 100; box 1 starts at 250, box 2 at 180.
const EXPECTED: &str = "1:-150.0,0.0;2:-80.0,0.0";

pub(super) fn drive(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<Option<String>> {
    let trace_path = session.trace_path().display().to_string();
    if declared(&session.trace()?, ui_rect, LEFT_HANDLE).is_some() {
        return Ok(Some(format!(
            "★ `{LEFT_HANDLE}` IS DRAWN BEFORE THE SWITCH IS ON. Trace: {trace_path}."
        )));
    }
    if !super::arrange::press(session, driver, ui_rect, TOGGLE)? {
        return Ok(Some(format!(
            "★ THE PANEL PUBLISHED NO `{TOGGLE}`. Trace: {trace_path}."
        )));
    }
    let trace = session.trace()?;
    let Some(handle) = declared(&trace, ui_rect, LEFT_HANDLE) else {
        return Ok(Some(format!(
            "★ THE HANDLES SWITCH WAS PRESSED WITH THREE OBJECTS SELECTED AND NO \
             `{LEFT_HANDLE}` WAS DRAWN. Trace: {trace_path}."
        )));
    };
    let shot = session.trace_path().with_file_name("align-handles.png");
    if crate::capture::window_to_png(session, &shot).is_ok() {
        report.artifact(shot);
    }
    let mark = trace.mark();
    driver.click_at(session.frame()?.declared_center(handle))?;
    session.settle(24);
    let trace = session.trace()?;
    let Some(applied) = trace.last_after(MOVED_EVENT, mark) else {
        return Ok(Some(format!(
            "★ The left-edge handle was clicked and no `{MOVED_EVENT}` followed: the press \
             reached the canvas, or planned nothing. Trace: {trace_path}."
        )));
    };
    report.note(format!("★ `{}`", applied.raw));
    let moved = applied.get("moves").unwrap_or("");
    if applied.get("gesture") != Some("align") || moved != EXPECTED {
        return Ok(Some(format!(
            "★★ THE LEFT HANDLE MOVED `moves={moved}`, expected `{EXPECTED}` — Align left \
             relative to the selection area. `{}`",
            applied.raw
        )));
    }
    report.note("★★ the on-canvas left handle aligned the three boxes' left edges");
    driver.press_chord(&[vk::CONTROL], vk::Z)?;
    session.settle(24);
    Ok(None)
}
