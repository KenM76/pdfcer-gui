//! `a_line_end_takes_any_of_the_standards_shapes` — on a drawn line with an
//! arrowhead, Properties' *Line end* chooser offers the standard's other
//! shapes, and picking *Circle* is saved as `/LE [/None /Circle]`. See
//! `docs/modules/ui-verify-annots/checks/line_end_shape.md`.

use super::dimdrive::{press, reveal, ui_rect_event};
use super::freehand_arrowheads::{FIXTURE, INVOKE, draw_arrowed_line, select_apex};
use super::multiselect::{Saves, run_saving, save};
use super::savedannots::{listed_annots, read};
use crate::checks::driving::declared_in;
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const PROPERTIES_TAB: &str = "dock.tab.file.properties"; // ui-text-exempt: a trace region name
/// Mirrors `pdfcer_gui_properties::markup::rows::LINE_END_REGION`.
const LINE_END: &str = "properties.markup.line-end"; // ui-text-exempt: a trace region name
/// The *Circle* entry: the region, a dot, and the `/LE` name.
const CIRCLE: &str = "properties.markup.line-end.Circle"; // ui-text-exempt: a trace region name
/// The saved pair, whitespace removed: the start untouched, the end a circle.
const WANT_LE: &str = "/LE[/None/Circle]";

/// See the module documentation.
pub struct ALineEndTakesAnyOfTheStandardsShapes;

impl Check for ALineEndTakesAnyOfTheStandardsShapes {
    fn name(&self) -> &'static str {
        "a_line_end_takes_any_of_the_standards_shapes"
    }

    fn defect(&self) -> &'static str {
        "Properties' Line end chooser offers only the arrows, or picking Circle is not saved \
         as the line's /LE"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run_saving(self, ctx, &FIXTURE, INVOKE, "line-end-shape", steps)
    }
}

/// Open *Line end* and pick *Circle*; the failure sentence when either did not draw.
fn choose_circle(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    path: &str,
) -> Result<Option<String>> {
    reveal(ctx, session, pointer, LINE_END, PROPERTIES_TAB)?;
    if declared_in(&session.trace()?, ui_rect_event(ctx)?, LINE_END).is_none() {
        return Ok(Some(format!(
            "Properties drew no Line end chooser (`{LINE_END}`) for a selected polyline. \
             Trace: {path}."
        )));
    }
    press(ctx, session, pointer, LINE_END)?;
    session.settle(15);
    if declared_in(&session.trace()?, ui_rect_event(ctx)?, CIRCLE).is_none() {
        return Ok(Some(format!(
            "the Line end list offered no Circle (`{CIRCLE}`). Trace: {path}."
        )));
    }
    press(ctx, session, pointer, CIRCLE)?;
    session.settle(20);
    Ok(None)
}

fn steps(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    saves: &Saves,
) -> Result<Option<String>> {
    let path = session.trace_path().display().to_string();
    for step in [draw_arrowed_line, select_apex] {
        if let Some(why) = step(ctx, session, pointer, &path)? {
            return Ok(Some(why));
        }
    }
    if let Some(why) = choose_circle(ctx, session, pointer, &path)? {
        return Ok(Some(why));
    }
    if let Some(why) = save(ctx, session, pointer)? {
        return Ok(Some(why));
    }
    let ends: Vec<String> = listed_annots(&read(&saves.moved)?)
        .iter()
        .filter(|a| a.subtype == "PolyLine")
        .map(|a| a.body.split_whitespace().collect::<String>())
        .collect();
    report.note(format!("saved PolyLines: {}", ends.len()));
    Ok((!ends.iter().any(|b| b.contains(WANT_LE))).then(|| {
        format!(
            "{} lists {} /PolyLine, none with `{WANT_LE}`: the circle end did not reach the \
             file.",
            saves.moved.display(),
            ends.len()
        )
    }))
}
