//! Dropping a file on the canvas and answering the question it asks: open,
//! insert its pages, or place it.

use std::path::Path;

use crate::checks::CheckContext;
use crate::checks::clipdrive as osp;
use crate::checks::driving::{declared_in, declared_names, list};
use crate::coords::WindowPoint;
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;

/// `drop-pdf-asked`: the question was put.
pub const ASKED: &str = "drop-pdf-asked";
pub const UI_RECT: &str = "ui-rect";
/// The question's Insert button.
pub const INSERT: &str = "drop-pdf.insert";

/// Drop the file at the first point and wait for the question.
pub fn ask(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    file: &Path,
) -> Result<Option<String>> {
    let asked = osp::count(session, ASKED)?;
    pointer.drop_files(session, osp::at(ctx, session, osp::FIRST)?, None, &[file])?;
    session.settle(30);
    let trace = session.trace()?;
    let Some(line) = trace.events(ASKED).nth(asked) else {
        return Ok(Some(format!(
            "the dropped PDF traced no `{ASKED}` line; it was not asked about."
        )));
    };
    if line.get("insert") != Some("true") || line.get("place") != Some("true") {
        return Ok(Some(format!(
            "in Edit the question offered insert={} place={}, not both.",
            line.get("insert").unwrap_or("-"),
            line.get("place").unwrap_or("-")
        )));
    }
    Ok(None)
}

/// Click the window's `region`.
pub fn press(session: &Session, pointer: &ScriptedPointer, region: &str) -> Result<()> {
    let trace = session.trace()?;
    let (rect, viewport) = declared_in(&trace, UI_RECT, region).ok_or_else(|| {
        Error::new(format!(
            "no `{region}` region. Declared under `drop-pdf`: {}.",
            list(&declared_names(&trace, UI_RECT, "drop-pdf"))
        ))
    })?;
    pointer.click_in(session, viewport.as_deref(), WindowPoint::centre_of(rect))?;
    session.settle(30);
    Ok(())
}
