//! `added_invisible_text_is_saved_invisible` — Edit ▸ Add text with the text
//! pen's Invisible switch ticked in Properties, a click on blank paper, typed
//! letters, a click away and Ctrl+S write a run in rendering mode 3, inside an
//! OCR-layer section recorded as `/Engine (manual)`, into the saved file. Run with the scripted pointer in a window placed off the
//! desktop, on a copy of `fixtures/layer-assign.pdf`.
//!
//! Design and rationale: `docs/modules/ui-verify-ocr/checks/invisible_text_scripted.md`.

use crate::checks::addtextdrive::{launch, press};
use crate::checks::driving::{declared, declared_names, list, repo_fixture};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint};
use crate::error::{Error, Result};
use crate::fixture::streams;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const FIXTURE: &str = "layer-assign.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/layer-assign.PROVENANCE.py`.";
const SWITCH: &str = "properties.tool.text_pen_invisible"; // ui-text-exempt: a trace region name
const PROPERTIES_BODY: &str = "dock.body.file.properties"; // ui-text-exempt: a trace region name
const PROPERTIES_TAB: &str = "dock.tab.file.properties"; // ui-text-exempt: a trace region name

/// Letters no other content of the fixture spells, shown by one literal `Tj`.
const WORD: &str = "QZXW";
/// Blank paper on the fixture's 800 x 600 page, clear of its boxes and annotation.
const SPOT: (f64, f64) = (150.0, 450.0);
/// Blank paper above everything, where the committing click lands.
const AWAY: (f64, f64) = (350.0, 570.0);

/// See the module documentation.
pub struct AddedInvisibleTextIsSavedInvisible;

impl Check for AddedInvisibleTextIsSavedInvisible {
    fn name(&self) -> &'static str {
        "added_invisible_text_is_saved_invisible"
    }

    fn defect(&self) -> &'static str {
        "the text pen's Invisible switch is not on screen, does not reach the pen, or the added \
         run is written in a visible rendering mode — a word added to a scan's recognised text \
         is then drawn on the page"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        let copy = ctx.out("invisible-text.pdf");
        let driven = repo_fixture(FIXTURE, METHOD)
            .and_then(|fixture| {
                std::fs::copy(&fixture, &copy)
                    .map_err(|e| Error::new(format!("copying the fixture: {e}")))
            })
            .and_then(|_| launch(ctx, &mut report, &copy, "invisible_text"))
            .and_then(|(session, pointer)| {
                let outcome = drive(ctx, &mut report, &session, &pointer, &copy);
                let parked = pointer.gone(&session);
                match outcome? {
                    Some(failure) => Ok(Some(failure)),
                    None => parked.map(|_| None),
                }
            })
            .and_then(|failure| match failure {
                Some(f) => Ok(Some(f)),
                None => judge(&copy, &mut report),
            });
        match driven {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    pdf: &std::path::Path,
) -> Result<Option<String>> {
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile names no ui-rect trace event."))?;
    let trace = session.trace()?;
    if declared(&trace, ui_rect, PROPERTIES_BODY).is_none() {
        press(session, pointer, ui_rect, PROPERTIES_TAB)?;
    }
    let trace = session.trace()?;
    if declared(&trace, ui_rect, SWITCH).is_none() {
        return Ok(Some(format!(
            "★★★ with Add text armed, Properties publishes no `{SWITCH}`: the switch is not on \
             screen. Declared under `properties.tool`: {}. Trace: {}.",
            list(&declared_names(&trace, ui_rect, "properties.tool")),
            session.trace_path().display()
        )));
    }
    press(session, pointer, ui_rect, SWITCH)?;
    let trace = session.trace()?;
    match trace.last("text-pen") {
        Some(line) if line.get("invisible") == Some("1") => {
            report.note(line.raw.clone());
        }
        other => {
            return Ok(Some(format!(
                "★★★ clicking the switch did not put `invisible=1` on the pen: last `text-pen` \
                 line {:?}.",
                other.map(|l| l.raw.clone())
            )));
        }
    }
    let page = crate::fixture::page_geometry(pdf)
        .ok_or_else(|| Error::new("could not read a page size from the fixture."))?;
    let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, page, 0)?;
    pointer.click(
        session,
        mapping.doc_to_window(DocPoint::new(0, SPOT.0, SPOT.1))?,
    )?;
    session.settle(20);
    if !session
        .trace()?
        .events("text-edit-caret")
        .any(|l| l.get("kind") == Some("Add"))
    {
        return Ok(Some(format!(
            "the click on blank paper traced no `text-edit-caret kind=Add`. Trace: {}.",
            session.trace_path().display()
        )));
    }
    pointer.type_text(session, None, WORD)?;
    session.settle(20);
    pointer.click(
        session,
        mapping.doc_to_window(DocPoint::new(0, AWAY.0, AWAY.1))?,
    )?;
    session.settle(30);
    let trace = session.trace()?;
    let Some(added) = trace.events("add-text").next() else {
        return Ok(Some(format!(
            "the click away traced no `add-text`: the draft never reached the engine. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(added.raw.clone());
    pointer.key(session, None, "S", Some("ctrl"))?;
    session.settle(40);
    let trace = session.trace()?;
    if !trace
        .events("save-in-place")
        .any(|l| l.get("outcome") == Some("ok"))
    {
        return Ok(Some(format!(
            "Ctrl+S traced no `save-in-place outcome=ok`. Trace: {}.",
            session.trace_path().display()
        )));
    }
    Ok(None)
}

/// The saved file must hold a content stream that shows `WORD` in mode 3.
fn judge(pdf: &std::path::Path, report: &mut CheckReport) -> Result<Option<String>> {
    let shown = format!("({WORD}) Tj");
    let modes = modes_showing(pdf, WORD)?;
    report.note(format!("`{shown}` found under rendering modes {modes:?}"));
    if modes.is_empty() {
        return Ok(Some(format!(
            "★★★ the saved file shows `{shown}` in no content stream: the typed word was not \
             written."
        )));
    }
    if !modes.iter().all(|m| m == "3") {
        return Ok(Some(format!(
            "★★★ the added run is written in rendering mode {modes:?}, not 3: the Invisible \
             switch did not reach the engine, and the word is drawn on the page."
        )));
    }
    let engines = layer_engines_showing(pdf, WORD)?;
    report.note(format!(
        "`{shown}` found inside OCR-layer sections recorded as {engines:?}"
    ));
    Ok(
        (engines.len() != modes.len() || engines.iter().any(|e| e != "manual")).then(|| {
            format!(
                "★★★ the added run is not inside a `/pdfc_OCR` section recorded as `/Engine \
                 (manual)` (found {engines:?} for {} show(s)): the word is not part of the \
                 recognised-text layer, so Remove OCR text leaves it.",
                modes.len()
            )
        }),
    )
}

/// For each stream of `pdf` showing `(word)`, the `/Engine` of the
/// `/pdfc_OCR` section opened before the show, when there is one.
fn layer_engines_showing(pdf: &std::path::Path, word: &str) -> Result<Vec<String>> {
    let bytes = std::fs::read(pdf).map_err(|e| Error::new(format!("reading the save: {e}")))?;
    let shown = format!("({word})");
    let mut engines = Vec::new();
    for body in streams(&bytes) {
        let text = String::from_utf8_lossy(&body);
        let Some(at) = text.find(&shown) else {
            continue;
        };
        let head = &text[..at];
        let Some(open) = head.rfind("/pdfc_OCR") else {
            continue;
        };
        let props = &head[open..];
        let engine = props
            .find("/Engine (")
            .map(|i| &props[i + "/Engine (".len()..])
            .and_then(|rest| rest.split_once(')'))
            .map_or("none", |(name, _)| name);
        engines.push(engine.to_owned());
    }
    Ok(engines)
}

/// The rendering mode in force where each stream of `pdf` shows the literal
/// string `(word)`, by `Tj` or inside a `TJ` array: the last `<n> Tr` between
/// the show's `BT` and the string, or `none`.
pub(crate) fn modes_showing(pdf: &std::path::Path, word: &str) -> Result<Vec<String>> {
    let bytes = std::fs::read(pdf).map_err(|e| Error::new(format!("reading the save: {e}")))?;
    let shown = format!("({word})");
    let mut modes = Vec::new();
    for body in streams(&bytes) {
        let text = String::from_utf8_lossy(&body);
        let Some(at) = text.find(&shown) else {
            continue;
        };
        // The engine writes `<mode> Tr` inside the run's own BT, before its show.
        let head = &text[..at];
        let bt = head.rfind("BT").unwrap_or(0);
        let mode = head[bt..]
            .rfind(" Tr")
            .and_then(|end| head[bt..bt + end].split_whitespace().last())
            .unwrap_or("none")
            .to_owned();
        modes.push(mode);
    }
    Ok(modes)
}
