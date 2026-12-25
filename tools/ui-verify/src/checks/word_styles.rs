//! Two checks of the word-processor character and paragraph controls inside
//! a text edit (`OPERATOR_REQUESTS.md` O271, O273), driven off the desktop
//! through the scripted pointer:
//!
//! - `ctrl_b_bolds_the_word_at_the_caret` — a caret inside a word, Ctrl+B, and
//!   exactly that word is restyled and stays selected, with the ribbon's Bold
//!   drawn pressed.
//! - `the_ribbon_aligns_the_paragraph_at_the_caret` — a caret in a paragraph,
//!   the Format tab's Align Right, and that paragraph is reflowed right-aligned.
//!
//! Both on `fixtures/paragraph.pdf`: six lines of Helvetica 12 pt from
//! (72, 700), 16 pt apart.

use crate::checks::driving::{declared, shell_trace};
use crate::checks::worddrive::{IN_WORD, launch};
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::report::CheckReport;

/// Inside the third line.
const IN_PARAGRAPH: (f64, f64) = (120.0, 671.0);
const SPAN_APPLIED: &str = "text-span-style-applied"; // ui-text-exempt: a trace event name, never displayed
const DECLINED: &str = "text-style-declined"; // ui-text-exempt: a trace event name, never displayed
const SELECTED: &str = "ribbon-item-selected"; // ui-text-exempt: a trace event name, never displayed
const ALIGNED: &str = "text-align-applied"; // ui-text-exempt: a trace event name, never displayed
const REFLOWED: &str = "reflow-block-applied"; // ui-text-exempt: a trace event name, never displayed
const FORMAT_TAB: &str = "ribbon.tab.format"; // ui-text-exempt: a trace region name, never displayed
const ALIGN_RIGHT: &str = "ribbon.item.format.align_right"; // ui-text-exempt: a trace region name, never displayed
const FONT_COLLAPSED: &str = "ribbon.group.format.font.collapsed"; // ui-text-exempt: a trace region name, never displayed

/// See the module documentation.
pub struct CtrlBBoldsTheWordAtTheCaret;

impl Check for CtrlBBoldsTheWordAtTheCaret {
    fn name(&self) -> &'static str {
        "ctrl_b_bolds_the_word_at_the_caret"
    }

    fn defect(&self) -> &'static str {
        "Ctrl+B inside a text edit did nothing, or restyled the whole line rather than the \
         word the caret was in"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        finish(self.name(), self.defect(), ctx, drive_bold)
    }
}

/// See the module documentation.
pub struct TheRibbonAlignsTheParagraphAtTheCaret;

impl Check for TheRibbonAlignsTheParagraphAtTheCaret {
    fn name(&self) -> &'static str {
        "the_ribbon_aligns_the_paragraph_at_the_caret"
    }

    fn defect(&self) -> &'static str {
        "paragraph alignment was reachable only by reflowing, and the ribbon had no control \
         for it"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        finish(self.name(), self.defect(), ctx, drive_align)
    }
}

type Drive = fn(&CheckContext, &mut CheckReport) -> Result<std::result::Result<String, String>>;

fn finish(
    name: &'static str,
    defect: &'static str,
    ctx: &CheckContext,
    drive: Drive,
) -> CheckReport {
    let mut report = CheckReport::new(name, defect);
    match drive(ctx, &mut report) {
        Ok(Ok(note)) => {
            report.note(&note);
            report.pass()
        }
        Ok(Err(failure)) => report.fail(failure),
        Err(why) => report.from_error(&why),
    }
}

/// Caret inside `drawing`, Ctrl+B; the word alone is restyled and Bold is
/// drawn pressed.
fn drive_bold(
    ctx: &CheckContext,
    report: &mut CheckReport,
) -> Result<std::result::Result<String, String>> {
    let d = launch(ctx, report, "word-styles-bold")?;
    if let Err(why) = d.caret_at(IN_WORD)? {
        return Ok(Err(why));
    }
    // The contextual tab is shown, not raised: raise it so Bold is drawn and
    // can report its pressed state.
    d.click(FORMAT_TAB)?;
    d.pointer.key(&d.session, None, "B", Some("ctrl"))?;
    d.session.settle(40);
    let trace = d.session.trace()?;
    if let Some(line) = trace.events(DECLINED).last() {
        return Ok(Err(format!(
            "★★★★ Ctrl+B in `drawing` was declined: `{}`. Trace: {}.",
            line.raw,
            d.path()
        )));
    }
    let Some(applied) = trace.events(SPAN_APPLIED).last() else {
        return Ok(Err(format!(
            "★★★★ Ctrl+B in `drawing` restyled nothing and declined nothing: no `{SPAN_APPLIED}` \
             line. Trace: {}.",
            d.path()
        )));
    };
    report.note(&applied.raw);
    let pieces_ok = applied.get("applied").is_some_and(|n| n != "0");
    let kept = applied.get("reselected") == Some("true");
    // The pressed state is the shell's event, under the shell's prefix.
    let pressed = shell_trace(&d.session)?
        .events(SELECTED)
        .filter(|l| l.get("id") == Some("format.bold"))
        .last()
        .is_some_and(|l| l.get("selected") == Some("1"));
    d.pointer.gone(&d.session)?;
    if !pieces_ok || !kept {
        return Ok(Err(format!(
            "★★★ the restyle `{}` applied nothing or lost the word's selection. Trace: {}.",
            applied.raw,
            d.path()
        )));
    }
    if !pressed {
        return Ok(Err(format!(
            "★★ the word was made bold but the ribbon's Bold is not drawn pressed: no \
             `{SELECTED} id=format.bold selected=1`. Trace: {}.",
            d.path()
        )));
    }
    Ok(Ok(
        "Ctrl+B made the word at the caret bold, kept it selected, and pressed Bold".to_owned(),
    ))
}

/// Caret in the paragraph, Format ▸ Align Right; one paragraph is reflowed.
fn drive_align(
    ctx: &CheckContext,
    report: &mut CheckReport,
) -> Result<std::result::Result<String, String>> {
    let d = launch(ctx, report, "word-styles-align")?;
    if let Err(why) = d.caret_at(IN_PARAGRAPH)? {
        return Ok(Err(why));
    }
    d.click(FORMAT_TAB)?;
    let trace = d.session.trace()?;
    if declared(&trace, d.ui_rect, ALIGN_RIGHT).is_none()
        && declared(&trace, d.ui_rect, FONT_COLLAPSED).is_some()
    {
        d.click(FONT_COLLAPSED)?;
    }
    d.click(ALIGN_RIGHT)?;
    d.session.settle(40);
    let trace = d.session.trace()?;
    d.pointer.gone(&d.session)?;
    let Some(aligned) = trace.events(ALIGNED).last() else {
        let declined = trace
            .events("reflow-declined")
            .last()
            .map(|l| l.raw.clone());
        return Ok(Err(format!(
            "★★★★ Align Right with the caret in the paragraph aligned nothing: no `{ALIGNED}` \
             line (last reflow decline: {declined:?}). Trace: {}.",
            d.path()
        )));
    };
    report.note(&aligned.raw);
    let reflowed = trace
        .events(REFLOWED)
        .last()
        .is_some_and(|l| l.raw.contains("alignment=Some(Right)"));
    if aligned.get("blocks") != Some("1/1") || !reflowed {
        return Ok(Err(format!(
            "★★★ `{}` did not reflow exactly the caret's paragraph right-aligned. Trace: {}.",
            aligned.raw,
            d.path()
        )));
    }
    Ok(Ok(
        "Align Right on the ribbon reflowed the caret's paragraph right-aligned".to_owned(),
    ))
}
