//! `the_undo_button_names_the_step`: after an edit the Undo button's hover
//! text names it, and after Ctrl+Z the Redo button's does.
//!
//! Design and rationale: `docs/modules/ui-verify-objects/checks/undo_tips.md`.

use super::dimdrive::{click_on, run_on};
use crate::checks::fixtures::{
    CENTRE_LINE_INVOKE as INVOKE, TWO_LINES, TWO_LINES_LOWER as LOWER, TWO_LINES_UPPER as UPPER,
};
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

// ui-text-exempt: trace event names and the tooltips under test, never displayed.
const TIPS_EVENT: &str = "history-tips";
const ENGINE_EVENT: &str = "add-dimension";
const UNDO_NAMED: &str = "Undo add ce dimension (Ctrl+Z).";
const UNDO_PLAIN: &str = "Undo the last change (Ctrl+Z).";
const REDO_NAMED: &str = "Redo add ce dimension (Ctrl+Y or Ctrl+Shift+Z).";
const QAT_UNDO: &str = "ribbon.qat.edit.undo";

/// See the module documentation.
pub struct TheUndoButtonNamesTheStep;

impl Check for TheUndoButtonNamesTheStep {
    fn name(&self) -> &'static str {
        "the_undo_button_names_the_step"
    }

    fn defect(&self) -> &'static str {
        "the Undo and Redo buttons say only \"Undo the last change\", so the operator cannot \
         tell what a press will take back, or they name a step other than the one it takes"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run_on(self, ctx, &TWO_LINES, INVOKE, "undo-tips", drive)
    }
}

/// The last `history-tips` line after `mark`, as (undo, redo).
fn tips_after(session: &Session, mark: usize) -> Result<Option<(String, String)>> {
    let trace = session.trace()?;
    Ok(trace
        .events(TIPS_EVENT)
        .filter(|l| l.lineno > mark)
        .last()
        .map(|l| {
            let get = |k| l.get(k).unwrap_or_default().to_owned();
            (get("undo"), get("redo"))
        }))
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let path = session.trace_path().display().to_string();
    let mark = session.trace()?.mark();
    click_on(ctx, session, pointer, &TWO_LINES, 0, LOWER)?;
    click_on(ctx, session, pointer, &TWO_LINES, 0, UPPER)?;
    session.settle(20);
    if !session
        .trace()?
        .events(ENGINE_EVENT)
        .any(|l| l.lineno > mark)
    {
        return Err(crate::error::Error::new(format!(
            "the centre line this check edits with was never authored (no `{ENGINE_EVENT}`); \
             `a_centre_line_is_drawn_between_two_lines` owns that failure. Trace: {path}."
        )));
    }
    let Some((undo, _)) = tips_after(session, mark)? else {
        return Ok(Some(format!(
            "an edit was made and no `{TIPS_EVENT}` line followed: the buttons' hover text was \
             never set from the undo log. Trace: {path}."
        )));
    };
    report.note(format!("after the edit, Undo says: {undo}"));
    if undo != UNDO_NAMED {
        return Ok(Some(format!(
            "after adding a ce dimension the Undo button says \"{undo}\"; \"{UNDO_NAMED}\" was \
             wanted. Trace: {path}."
        )));
    }
    // A picture of the hover, for whoever reads a run: the trace is the oracle.
    if let Some(ui_rect) = ctx.profile.vocab.ui_rect_event {
        let trace = session.trace()?;
        if let Some((rect, None)) = crate::checks::driving::declared_in(&trace, ui_rect, QAT_UNDO) {
            pointer.hover(session, crate::coords::WindowPoint::centre_of(rect))?;
            session.settle(60);
            let png = ctx.out("undo-tips.hover.png");
            pointer.screenshot(session, &png)?;
            report.artifact(png);
        }
    }

    let mark = session.trace()?.mark();
    pointer.key(session, None, "Z", Some("ctrl"))?;
    session.settle(20);
    let Some((undo, redo)) = tips_after(session, mark)? else {
        return Ok(Some(format!(
            "Ctrl+Z traced no `{TIPS_EVENT}` line: the buttons kept naming a step that is no \
             longer the one they would act on. Trace: {path}."
        )));
    };
    report.note(format!(
        "after Ctrl+Z, Undo says: {undo}; Redo says: {redo}"
    ));
    Ok((undo != UNDO_PLAIN || redo != REDO_NAMED).then(|| {
        format!(
            "after undoing the only edit, Undo says \"{undo}\" (wanted \"{UNDO_PLAIN}\") and \
             Redo says \"{redo}\" (wanted \"{REDO_NAMED}\"). Trace: {path}."
        )
    }))
}
