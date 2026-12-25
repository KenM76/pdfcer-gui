//! `a_dimensions_override_box_takes_lines_and_symbols` — the override box
//! starts at `<DIM>`, a palette symbol lands at the caret, and Enter starts a
//! second caption line.
//!
//! Design and rationale: `docs/modules/ui-verify-measure/checks/dimension_override_box.md`.

use super::dimdrive::{press, reveal, run};
use crate::checks::dimdrive::into_view;
use crate::checks::dimdrive::select_by_line;
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const PROPERTIES_TAB: &str = "dock.tab.file.properties"; // ui-text-exempt: trace region name
const BOX: &str = "properties.dimension.label"; // ui-text-exempt: trace region name
const DIAMETER: &str = "properties.dimension.symbol.2300"; // ui-text-exempt: trace region name
const REQUESTED: &str = "dimension-label-requested"; // ui-text-exempt: a trace event name
const APPLIED: &str = "dimension-label-applied"; // ui-text-exempt: a trace event name
/// What the palette press must send: typed text, the symbol, then the
/// placeholder the box started with.
const FIRST: &str = "2X\u{2300}<DIM>";
/// What Tab must send after End, Enter and a second line.
const SECOND: &str = "2X\u{2300}<DIM>\\nTHRU";

/// See the module documentation.
pub struct ADimensionsOverrideBoxTakesLinesAndSymbols;

impl Check for ADimensionsOverrideBoxTakesLinesAndSymbols {
    fn name(&self) -> &'static str {
        "a_dimensions_override_box_takes_lines_and_symbols"
    }

    fn defect(&self) -> &'static str {
        "the ce dimension override box does not start at <DIM>, has no symbol palette, or \
         cannot hold a second line"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run(self, ctx, "mode.review", "dim-override-box", drive)
    }
}

/// The last `REQUESTED` after `mark`, as `(source, text)`.
fn requested_after(session: &Session, mark: usize) -> Result<Option<(String, String)>> {
    Ok(session.trace()?.last_after(REQUESTED, mark).map(|l| {
        let get = |k: &str| l.get(k).unwrap_or("").to_owned();
        (get("source"), get("text"))
    }))
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let path = session.trace_path().display().to_string();
    select_by_line(ctx, session, pointer)?;
    reveal(ctx, session, pointer, BOX, PROPERTIES_TAB)?;
    into_view(ctx, session, pointer, BOX)?;
    press(ctx, session, pointer, BOX)?;
    pointer.key(session, None, "Home", None)?;
    pointer.type_text(session, None, "2X")?;
    session.settle(10);
    let mark = session.trace()?.mark();
    into_view(ctx, session, pointer, DIAMETER)?;
    press(ctx, session, pointer, DIAMETER)?;
    let first = requested_after(session, mark)?;
    report.note(format!("palette press sent {first:?}"));
    if first != Some(("palette".to_owned(), FIRST.to_owned())) {
        return Ok(Some(format!(
            "pressing the diameter symbol after typing 2X at the start sent {first:?}; \
             `source=palette text={FIRST}` was wanted, so the box did not start at <DIM> or \
             the symbol missed the caret. Trace: {path}."
        )));
    }
    let mark = session.trace()?.mark();
    pointer.key(session, None, "End", None)?;
    pointer.key(session, None, "Enter", None)?;
    pointer.type_text(session, None, "THRU")?;
    pointer.key(session, None, "Tab", None)?;
    session.settle(30);
    let second = requested_after(session, mark)?;
    let applied = session.trace()?.last_after(APPLIED, mark).map(|l| {
        (
            l.get("changed").map(str::to_owned),
            l.get("lines").map(str::to_owned),
        )
    });
    report.note(format!("Tab sent {second:?}; applied {applied:?}"));
    if second != Some(("box".to_owned(), SECOND.to_owned())) {
        return Ok(Some(format!(
            "End, Enter, THRU and Tab sent {second:?}; `source=box text={SECOND}` was \
             wanted, so Enter did not start a line or Tab did not finish. Trace: {path}."
        )));
    }
    if applied != Some((Some("true".to_owned()), Some("2".to_owned()))) {
        return Ok(Some(format!(
            "the engine answered {applied:?} to a two-line caption; `changed=true lines=2` \
             was wanted. Trace: {path}."
        )));
    }
    escape_sends(ctx, report, session, pointer)
}

/// Escape leaves the box and sends what was typed; it never discards it.
fn escape_sends(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    press(ctx, session, pointer, BOX)?;
    let mark = session.trace()?.mark();
    pointer.key(session, None, "End", None)?;
    pointer.type_text(session, None, " X")?;
    pointer.key(session, None, "Escape", None)?;
    session.settle(30);
    let sent = requested_after(session, mark)?;
    report.note(format!("Escape sent {sent:?}"));
    // End stays on the caret's line, the first.
    let want = format!("{FIRST} X\\nTHRU");
    Ok((sent != Some(("box".to_owned(), want.clone()))).then(|| {
        format!(
            "typing \" X\" and pressing Escape sent {sent:?}; `source=box text={want}` was \
             wanted, so Escape threw the typing away. Trace: {}.",
            session.trace_path().display()
        )
    }))
}
