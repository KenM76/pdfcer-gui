//! `several_form_fields_drag_as_one_undo_step` — three form fields selected
//! and dragged by a press on one that is not the primary; all three move by
//! the same distance, and one Undo puts them back, judged in saved copies.
//!
//! Design and rationale: `docs/modules/ui-verify-forms/checks/field_group_drag.md`.

use super::dimdrive::click_on;
use super::multiselect::{Saves, after, run_saving, save, step, tops, window_at};
use crate::checks::fielddrive::{CHECK, COMBO, FIXTURE, TEXT, select_three};
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

/// How far down the drag goes, in page points.
const DROP: f64 = 30.0;
const APPLIED: &str = "move-mixed-applied"; // ui-text-exempt: a trace event name
/// The single-box drag's line, which a group drag never writes.
const SINGLE: &str = "widget-drag"; // ui-text-exempt: a trace event name

/// See the module documentation.
pub struct SeveralFormFieldsDragAsOneUndoStep;

impl Check for SeveralFormFieldsDragAsOneUndoStep {
    fn name(&self) -> &'static str {
        "several_form_fields_drag_as_one_undo_step"
    }

    fn defect(&self) -> &'static str {
        "dragging one of several selected form fields moves only that one, or nothing, or \
         replaces the selection, or takes one Undo each to put back"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run_saving(self, ctx, &FIXTURE, "mode.edit", "field-group-drag", drive)
    }
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    saves: &Saves,
) -> Result<Option<String>> {
    let (dragged, undone) = (saves.moved.as_path(), saves.undone.as_path());
    if let Some(why) = select_three(ctx, session, pointer)? {
        return Ok(Some(why));
    }

    // --- one drag on CheckOne, which is not the primary: all three move ----
    let from = CHECK.1;
    let to = (from.0, from.1 - DROP);
    let (wf, wt) = (
        window_at(ctx, session, &FIXTURE, from)?,
        window_at(ctx, session, &FIXTURE, to)?,
    );
    let mark = session.trace()?.mark();
    pointer.drag(session, wf, wt, 8)?;
    session.settle(40);
    let applied = step!(after(session, APPLIED, mark, "CheckOne was dragged down"));
    report.note(format!("`{}`", applied.raw));
    if applied.get("gesture") != Some("drag")
        || applied.get("widgets") != Some("3/3")
        || applied.get("one_step") != Some("true")
    {
        return Ok(Some(format!(
            "a drag over three selected fields traced `{}`: gesture=drag, three moved and one \
             undo step was wanted.",
            applied.raw
        )));
    }
    if let Some(why) = save(ctx, session, pointer)? {
        return Ok(Some(why));
    }
    let moved = [TEXT, CHECK, COMBO].map(|(key, _, top)| (key, top - DROP));
    if let Some(why) = tops(dragged, &moved)? {
        return Ok(Some(format!("after the drag, {why}")));
    }

    // --- one Undo puts all three back ---------------------------------------
    pointer.key(session, None, "Z", Some("ctrl"))?;
    session.settle(40);
    if let Some(why) = save(ctx, session, pointer)? {
        return Ok(Some(why));
    }
    let restored = [TEXT, CHECK, COMBO].map(|(key, _, top)| (key, top));
    if let Some(why) = tops(undone, &restored)? {
        return Ok(Some(format!(
            "after ONE Undo of the drag, {why} The moves were not one undo step."
        )));
    }

    // --- one field selected alone still drags alone ------------------------
    pointer.key(session, None, "Escape", None)?;
    session.settle(20);
    click_on(ctx, session, pointer, &FIXTURE, 0, TEXT.1)?;
    session.settle(20);
    let from = TEXT.1;
    let (wf, wt) = (
        window_at(ctx, session, &FIXTURE, from)?,
        window_at(ctx, session, &FIXTURE, (from.0, from.1 - DROP))?,
    );
    let mark = session.trace()?.mark();
    pointer.drag(session, wf, wt, 8)?;
    session.settle(40);
    let single = step!(after(
        session,
        SINGLE,
        mark,
        "TextOne alone was dragged down"
    ));
    report.note(format!("`{}`", single.raw));
    if let Some(group) = session.trace()?.last_after(APPLIED, mark) {
        return Ok(Some(format!(
            "with only TextOne selected, its drag moved a group: `{}`.",
            group.raw
        )));
    }
    Ok(None)
}
