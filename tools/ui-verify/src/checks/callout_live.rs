//! # `a_callout_points_at_what_it_annotates`
//!
//! Dragging Markup ▸ Callout from a point opens a text box where the drag
//! ends; the words are typed in place and the saved annotation is a
//! `/FreeTextCallout` whose leader starts at the point. See
//! `docs/modules/ui-verify/checks/callout_live.md`.

use super::annot_multiselect::FIXTURE;
use super::dimdrive::run_on;
use super::invisible_text_scripted::streams;
use super::multiselect::{after, step};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const BEGUN: &str = "text-box-draft-begun"; // ui-text-exempt: a trace event name
const PREVIEW: &str = "text-box-preview"; // ui-text-exempt: a trace event name
const AUTHORED: &str = "add-text-annot"; // ui-text-exempt: a trace event name
const WORD: &str = "QKCALL";
/// The point annotated and the release, page points, on blank paper.
const TARGET: (f64, f64) = (240.0, 120.0);
const RELEASE: (f64, f64) = (300.0, 200.0);

/// See the module header.
pub struct ACalloutPointsAtWhatItAnnotates;

impl Check for ACalloutPointsAtWhatItAnnotates {
    fn name(&self) -> &'static str {
        "a_callout_points_at_what_it_annotates"
    }
    fn defect(&self) -> &'static str {
        "the Callout tool opens no box where the drag ends, its words are not typed in place, \
         or the saved annotation is a plain text box with no leader to the point"
    }
    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run_on(
            self,
            ctx,
            &FIXTURE,
            "mode.review,markup.callout",
            "callout-live",
            drive,
        )
    }
}

/// How far, page points, the traced target may sit from [`TARGET`]: the
/// drag starts at a whole window pixel.
const SLACK: f64 = 1.5;

/// Whether a traced `x,y` lies within [`SLACK`] of [`TARGET`].
fn near_target(traced: Option<&str>) -> bool {
    let Some((x, y)) = traced.and_then(|t| t.split_once(',')) else {
        return false;
    };
    match (x.parse::<f64>(), y.parse::<f64>()) {
        (Ok(x), Ok(y)) => (x - TARGET.0).abs() <= SLACK && (y - TARGET.1).abs() <= SLACK,
        _ => false,
    }
}

/// `bytes` and its decoded streams, whitespace removed.
fn flattened(bytes: &[u8]) -> String {
    std::iter::once(bytes.to_vec())
        .chain(streams(bytes))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let doc = ctx.out("callout-live.pdf");
    let mapping =
        CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, FIXTURE.page, 0)?;
    let at = |p: (f64, f64)| mapping.doc_to_window(DocPoint::new(0, p.0, p.1));
    let mark = session.trace()?.mark();
    pointer.drag(session, at(TARGET)?, at(RELEASE)?, 8)?;
    session.settle(20);
    let begun = step!(after(session, BEGUN, mark, "a callout was dragged"));
    report.note(format!("drag: `{}`", begun.raw));
    if !near_target(begun.get("callout")) {
        return Ok(Some(format!(
            "the drag traced `{}`: a draft pointing within {SLACK} pt of {TARGET:?} was wanted.",
            begun.raw
        )));
    }
    pointer.type_text(session, None, WORD)?;
    session.settle(20);
    let typed = step!(after(session, PREVIEW, mark, "a word was typed"));
    report.note(format!("typed: `{}`", typed.raw));
    if typed.get("callout") != Some("true") || typed.get("px").is_none_or(|px| px == "0x0") {
        return Ok(Some(format!(
            "after typing the box traced `{}`: a drawn callout preview was wanted.",
            typed.raw
        )));
    }
    pointer.screenshot(session, &ctx.out("callout-live.png"))?;
    let mark = session.trace()?.mark();
    pointer.key(session, None, "Enter", Some("ctrl"))?;
    session.settle(30);
    let authored = step!(after(session, AUTHORED, mark, "Ctrl+Enter was pressed"));
    report.note(format!("commit: `{}`", authored.raw));
    pointer.key(session, None, "S", Some("ctrl"))?;
    session.settle(40);
    let bytes =
        std::fs::read(&doc).map_err(|e| Error::new(format!("reading the saved file: {e}")))?;
    let text = flattened(&bytes);
    let wanted = ["/IT/FreeTextCallout", "/CL[", "/LE/OpenArrow", "/RD[", WORD];
    let missing: Vec<&str> = wanted.into_iter().filter(|w| !text.contains(w)).collect();
    Ok((!missing.is_empty()).then(|| {
        format!("the saved file lacks {missing:?}: a callout with a leader and an open arrow was wanted.")
    }))
}
