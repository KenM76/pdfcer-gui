//! `a_comment_copied_in_one_window_pastes_as_a_comment_in_another` — a sticky
//! note selected and copied in one pdfcer-gui window pastes into a second as
//! a comment, not as a picture of one.
//!
//! Design and rationale: `docs/modules/ui-verify/checks/cross_window_comment.md`.

use super::cross_window_paste::{click, clip_file_len, launch, to_edit_tab};
use crate::checks::security_notes::await_line;
use crate::checks::{Check, CheckContext, CheckReport};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};

const FIXTURE: &str = "annots-with-everything.pdf";
const PAGE: PageGeometry = PageGeometry {
    width_pt: 595.0,
    height_pt: 842.0,
};
/// The centre of the fixture's `/Text` note, page space.
const ON_NOTE: (f64, f64) = (370.0, 670.0);
const COPY: &str = "ribbon.item.edit.copy"; // ui-text-exempt: a trace region name
const PASTE: &str = "ribbon.item.edit.paste"; // ui-text-exempt: a trace region name
const PICKED: &str = "annot-select"; // ui-text-exempt: a trace event name
const COPIED: &str = "clipboard-copy"; // ui-text-exempt: a trace event name
const ADOPTED: &str = "clip-adopted"; // ui-text-exempt: a trace event name
const APPLIED: &str = "paste-objects-applied"; // ui-text-exempt: a trace event name

/// See the module documentation.
pub struct ACommentCopiedPastesAsAComment;

impl Check for ACommentCopiedPastesAsAComment {
    fn name(&self) -> &'static str {
        "a_comment_copied_in_one_window_pastes_as_a_comment_in_another"
    }

    fn defect(&self) -> &'static str {
        "a comment copied in one pdfcer-gui window leaves the comment out of the clip a second \
         window adopts, so the paste lands a picture of it or nothing"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        match assess(ctx, &mut report) {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

fn assess(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let dir = ctx.out("cross-comment-capture");
    let _ = std::fs::remove_dir_all(&dir);
    if dir.exists() {
        return Err(Error::new(format!("cannot clear {}.", dir.display())));
    }
    let ui_rect = ctx.profile.vocab.ui_rect_event.unwrap_or("ui-rect");
    let (source, sp) = launch(ctx, report, &dir, FIXTURE, "comment-source")?;
    let (target, tp) = launch(ctx, report, &dir, "four-pages.pdf", "comment-target")?;

    to_edit_tab(&source, &sp, ui_rect)?;
    let mapping = CanvasMapping::from_trace(&source.trace()?, &ctx.profile.vocab, PAGE, 0)?;
    let note = mapping.doc_to_window(DocPoint::new(0, ON_NOTE.0, ON_NOTE.1))?;
    sp.hover(&source, note)?;
    source.settle(10);
    sp.click(&source, note)?;
    source.settle(20);
    let path = source.trace_path().display().to_string();
    if await_line(&source, PICKED)?.is_none() {
        return Ok(Some(format!(
            "a click on the sticky note selected no comment: no `{PICKED}`. Trace: {path}."
        )));
    }
    click(&source, &sp, ui_rect, COPY)?;
    let Some(copied) = await_line(&source, COPIED)? else {
        return Ok(Some(format!(
            "Copy traced no `{COPIED}` line. Trace: {path}."
        )));
    };
    report.note(format!("first window: `{}`", copied.raw));
    if copied.get_usize("annots").unwrap_or(0) == 0 {
        return Ok(Some(format!(
            "with the sticky note selected, Copy traced `{}`: the clip must carry the comment \
             (`annots=` above 0). Capture: {:?} bytes. Trace: {path}.",
            copied.raw,
            clip_file_len(&dir),
        )));
    }

    to_edit_tab(&target, &tp, ui_rect)?;
    click(&target, &tp, ui_rect, PASTE)?;
    let judged = judge(report, &target, &copied);
    sp.gone(&source)?;
    tp.gone(&target)?;
    judged
}

/// The second window adopted a clip holding the comment and wrote it.
fn judge(
    report: &mut CheckReport,
    target: &crate::launch::Session,
    copied: &crate::trace::TraceLine,
) -> Result<Option<String>> {
    let path = target.trace_path().display().to_string();
    let Some(adopted) = await_line(target, ADOPTED)? else {
        return Ok(Some(format!(
            "the second window pasted without adopting the clip: no `{ADOPTED}`. Trace: {path}."
        )));
    };
    let Some(applied) = await_line(target, APPLIED)? else {
        return Ok(Some(format!(
            "the clip was adopted (`{}`) and no `{APPLIED}` followed. Trace: {path}.",
            adopted.raw
        )));
    };
    report.note(format!(
        "second window: `{}`; `{}`",
        adopted.raw, applied.raw
    ));
    Ok((adopted.get("annots") != copied.get("annots")).then(|| {
        format!(
            "the first window copied `{}`; the second adopted `{}`. The comment counts must \
             agree. Trace: {path}.",
            copied.raw, adopted.raw
        )
    }))
}
