//! `a_selection_copied_in_one_window_pastes_as_objects_in_another` — two
//! pdfcer-gui windows run at once; a selection copied in the first is pasted
//! into the second as page objects, not as a picture. Both windows are placed
//! off the desktop and driven by the scripted pointer, and the clipboard goes
//! to a capture folder, so the operator's own clipboard is never touched.
//!
//! Design and rationale: `docs/modules/ui-verify-clipboard/checks/cross_window_paste.md`.

use crate::checks::crosswindow::{CLIP_FILE, click, clip_file_len, launch, to_edit_tab};
use crate::checks::shared::await_line;
use crate::checks::{Check, CheckContext, CheckReport};
use crate::error::{Error, Result};
use crate::launch::Session;

const SELECT_ALL: &str = "rail.select.edit.select_all"; // ui-text-exempt: a trace region name
const COPY: &str = "ribbon.item.edit.copy"; // ui-text-exempt: a trace region name
const PASTE: &str = "ribbon.item.edit.paste"; // ui-text-exempt: a trace region name
const COPIED: &str = "clipboard-copy"; // ui-text-exempt: a trace event name
const PUBLISHED: &str = "clipboard-objectclip"; // ui-text-exempt: a trace event name
const ADOPTED: &str = "clip-adopted"; // ui-text-exempt: a trace event name
const PASTED: &str = "clipboard-paste"; // ui-text-exempt: a trace event name
const APPLIED: &str = "paste-objects-applied"; // ui-text-exempt: a trace event name

/// See the module documentation.
pub struct ASelectionCopiedInOneWindowPastesInAnother;

impl Check for ASelectionCopiedInOneWindowPastesInAnother {
    fn name(&self) -> &'static str {
        "a_selection_copied_in_one_window_pastes_as_objects_in_another"
    }

    fn defect(&self) -> &'static str {
        "A selection copied in one pdfcer-gui window does not paste into another, or pastes as \
         a picture rather than as the objects that were copied"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| assess(ctx, report))
    }
}

fn assess(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let dir = ctx.out("cross-window-capture");
    let _ = std::fs::remove_dir_all(&dir);
    if dir.exists() {
        return Err(Error::new(format!("cannot clear {}.", dir.display())));
    }
    let ui_rect = ctx.profile.vocab.ui_rect_event.unwrap_or("ui-rect");

    let (source, source_pointer) = launch(ctx, report, &dir, "pure-k-square.pdf", "source")?;
    let (target, target_pointer) = launch(ctx, report, &dir, "four-pages.pdf", "target")?;

    to_edit_tab(&source, &source_pointer, ui_rect)?;
    click(&source, &source_pointer, ui_rect, SELECT_ALL)?;
    click(&source, &source_pointer, ui_rect, COPY)?;
    let Some(copied) = await_line(&source, COPIED)? else {
        return Ok(Some(format!(
            "the first window was told to copy its selection and traced no `{COPIED}` line. \
             Trace: {}.",
            source.trace_path().display()
        )));
    };
    report.note(format!("first window: `{}`", copied.raw));
    let Some(published) = source.trace()?.last(PUBLISHED).cloned() else {
        return Ok(Some(format!(
            "the copy traced `{}` and placed no clip for another window: no `{PUBLISHED}` line.",
            copied.raw
        )));
    };
    let on_disk = clip_file_len(&dir);
    if published.get("bytes").and_then(|b| b.parse::<u64>().ok()) != on_disk {
        return Ok(Some(format!(
            "the copy traced `{}` and the capture folder holds {on_disk:?} bytes under \
             `*{CLIP_FILE}`.",
            published.raw
        )));
    }

    to_edit_tab(&target, &target_pointer, ui_rect)?;
    click(&target, &target_pointer, ui_rect, PASTE)?;
    let judged = judge(report, &target, &copied);
    source_pointer.gone(&source)?;
    target_pointer.gone(&target)?;
    judged
}

/// The second window adopted the first's clip, pasted it as a selection of
/// the same number of objects, and the engine wrote them.
fn judge(
    report: &mut CheckReport,
    target: &Session,
    copied: &crate::trace::TraceLine,
) -> Result<Option<String>> {
    let Some(adopted) = await_line(target, ADOPTED)? else {
        return Ok(Some(format!(
            "the second window pasted without adopting the first window's clip: no `{ADOPTED}` \
             line. Trace: {}.",
            target.trace_path().display()
        )));
    };
    report.note(format!("second window: `{}`", adopted.raw));
    let Some(applied) = await_line(target, APPLIED)? else {
        return Ok(Some(format!(
            "the clip was adopted and no `{APPLIED}` line followed. Trace: {}.",
            target.trace_path().display()
        )));
    };
    let trace = target.trace()?;
    let pasted = trace
        .events(PASTED)
        .filter(|l| l.get("kind") == Some("selection"))
        .last()
        .map(|l| l.raw.clone());
    report.note(format!("paste: {pasted:?}; applied: `{}`", applied.raw));
    let objects = copied.get("objects");
    if adopted.get("objects") != objects || applied.get("pasted") != objects {
        return Ok(Some(format!(
            "the first window copied `{}`; the second adopted `{}` and wrote `{}`. The object \
             counts must agree, and a picture paste writes none.",
            copied.raw, adopted.raw, applied.raw
        )));
    }
    Ok(None)
}
