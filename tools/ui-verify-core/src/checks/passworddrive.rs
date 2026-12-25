//! Answering the password prompt and waiting on its trace, behind a scripted
//! pointer: the steps every encrypted-file check repeats.

use crate::checks::driving::declared_in;
use crate::coords::WindowPoint;
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::trace::TraceLine;

pub const UI_RECT: &str = "ui-rect";
pub const PROMPT: &str = "dialog:password"; // ui-text-exempt: a trace region name, never displayed
pub const FIELD: &str = "password.field"; // ui-text-exempt: a trace region name, never displayed
pub const OPEN: &str = "password.open"; // ui-text-exempt: a trace region name, never displayed

/// The `name` line after the first `after` of them, waiting up to 30 settles.
pub fn await_new(session: &Session, name: &str, after: usize) -> Result<Option<TraceLine>> {
    for _ in 0..30 {
        if let Some(line) = session.trace()?.events(name).nth(after) {
            return Ok(Some(line.clone()));
        }
        session.settle(10);
    }
    Ok(None)
}

/// Click a declared region, waiting up to 30 settles for it.
pub fn press(session: &Session, pointer: &ScriptedPointer, region: &str) -> Result<bool> {
    for _ in 0..30 {
        if let Some((rect, vp)) = declared_in(&session.trace()?, UI_RECT, region) {
            pointer.click_in(session, vp.as_deref(), WindowPoint::centre_of(rect))?;
            session.settle(20);
            return Ok(true);
        }
        session.settle(10);
    }
    Ok(false)
}

/// Answer the password prompt with `password`.
pub fn answer(
    session: &Session,
    pointer: &ScriptedPointer,
    password: &str,
) -> Result<Option<String>> {
    if !press(session, pointer, FIELD)? {
        return Ok(Some(format!(
            "no `{PROMPT}` prompt with a `{FIELD}` was declared."
        )));
    }
    let vp = declared_in(&session.trace()?, UI_RECT, FIELD).and_then(|(_, vp)| vp);
    pointer.type_text(session, vp.as_deref(), password)?;
    session.settle(10);
    if !press(session, pointer, OPEN)? {
        return Ok(Some(format!("the prompt declared no `{OPEN}` button.")));
    }
    session.settle(40);
    Ok(None)
}
