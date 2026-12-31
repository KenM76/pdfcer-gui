//! `a_file_can_be_attached_and_taken_back_out` — **the whole round trip, through
//! the real binary, with no native dialog answered by hand.**
//!
//! Design and rationale: `docs/modules/ui-verify-navigation/checks/attachments.md`.

use crate::checks::driving::{SHELL_DIAG_ENV, declared, declared_names, list};
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::input::Driver;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;
use std::path::{Path, PathBuf};

/// Supplied at launch: **Edit mode, and nothing else.**
const INVOKE: &str = "mode.edit,edit.attachments";
/// The ribbon control that toggles the panel, for the case where Edit's saved
/// arrangement does not have it showing.
const PANEL_ITEM: &str = "ribbon.item.edit.attachments";
/// The panel's per-frame census.
const CENSUS: &str = "attachments-panel";
/// The line the panel writes when the picker has answered and the file is read.
const ATTACH_READ: &str = "attach-file-read";
/// The funnel's line for the attach verb.
const ATTACHED: &str = "attach-file";
/// The line the save path writes on success.
const SAVED: &str = "attachment-saved";
/// The funnel's line for the detach verb.
const DETACHED: &str = "detach-file";
/// The region the Attach control publishes.
const ATTACH_REGION: &str = "attachments.attach";
/// The region the first row's Save publishes.
const SAVE_REGION: &str = "attachments.save";
/// The region the first row's Remove publishes.
const REMOVE_REGION: &str = "attachments.remove";
/// The seam that answers the attach picker.
const ATTACH_ENV: &str = "PDFCER_DIAG_ATTACH_PATH";
/// The seam that answers the save-a-copy picker.
const SAVE_ENV: &str = "PDFCER_DIAG_ATTACHMENT_SAVE_PATH";

/// See the module documentation.
pub struct AFileCanBeAttachedAndTakenBackOut;

impl Check for AFileCanBeAttachedAndTakenBackOut {
    fn name(&self) -> &'static str {
        "a_file_can_be_attached_and_taken_back_out"
    }

    fn defect(&self) -> &'static str {
        "a file can be attached to a document and cannot be got back out of it, or is reported as \
         attached and is not in the file at all — a failure with no visible symptom, because an \
         embedded file changes no pixel on any page"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

/// The `attachments-panel` line's count, or `None` if the panel did not draw.
fn census(session: &Session) -> Result<Option<usize>> {
    Ok(session
        .trace()?
        .last(CENSUS)
        .and_then(|line| line.get_usize("count")))
}

/// Run the sequence. `Err` is SKIP, `Ok(Some(_))` is FAIL, `Ok(None)` is a pass.
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (driver, session, ui_rect, saved_to, source) = launch(ctx, report)?;
    if let Some(fail) = attach(report, &session, &driver, ui_rect)? {
        return Ok(Some(fail));
    }
    if let Some(fail) = read_back_and_save(report, &session, &driver, ui_rect, &saved_to, &source)?
    {
        return Ok(Some(fail));
    }
    remove(report, &session, &driver, ui_rect)
}

/// Launches on a scratch copy with the pickers answered.
fn launch<'a>(
    ctx: &'a CheckContext,
    report: &mut CheckReport,
) -> Result<(Driver, Session, &'a str, PathBuf, PathBuf)> {
    if !ctx.allow_input {
        return Err(Error::new(
            "input is disabled (--no-input). This check clicks three panel controls. Reported as \
             SKIPPED rather than passed: a check that did not run has learned nothing.",
        ));
    }
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let pdf = ctx
        .pdf
        .clone()
        .ok_or_else(|| Error::new("no fixture document. Pass --pdf."))?;
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))?;

    // The file attached is the FIXTURE ITSELF.
    //
    // Deliberate, and not laziness: it is a real file of a known size that is
    // certain to exist wherever this check runs, and attaching a PDF to a PDF is
    // the commonest real case — a revision, a spec sheet, a source drawing. It
    // also makes phase E's comparison meaningful at a size where a truncation
    // bug shows up, which a three-byte scratch file would not.
    let source = pdf.clone();
    let saved_to = ctx.out("attachment-roundtrip.bin");
    let _ = std::fs::remove_file(&saved_to);

    let mut spec = LaunchSpec::new(&exe, ctx.out("attachments.trace.txt"));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.env
        .push(("PDFCER_DIAG_INVOKE".to_owned(), INVOKE.to_owned()));
    spec.env
        .push((ATTACH_ENV.to_owned(), source.to_string_lossy().into_owned()));
    spec.env
        .push((SAVE_ENV.to_owned(), saved_to.to_string_lossy().into_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.note(format!(
        "launched {} as pid {} with {ATTACH_ENV}={} and {SAVE_ENV}={}",
        exe.display(),
        session.pid(),
        source.display(),
        saved_to.display()
    ));
    session.settle(40);
    let driver = Driver::new(session.window());
    Ok((driver, session, ui_rect, saved_to, source))
}

/// The panel opens empty, and attaching reaches the engine.
fn attach(
    report: &mut CheckReport,
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
) -> Result<Option<String>> {
    // --- A: the panel, and nothing in it -----------------------------------
    //
    if census(session)?.is_none() {
        let trace = session.trace()?;
        if let Some(item) = declared(&trace, ui_rect, PANEL_ITEM) {
            driver.click_at(session.frame()?.declared_center(item))?;
            session.settle(20);
        }
    }
    let trace = session.trace()?;
    let Some(before) = census(session)? else {
        return Err(Error::new(format!(
            "the panel traced no `{CENSUS}` line after `{INVOKE}` and after pressing \
             `{PANEL_ITEM}`, so it is not on screen and every control below is absent for that \
             reason rather than the one under test. ★ If the trace carries \
             `panel-closed id=edit.attachments`, this check pressed a toggle over an already-open \
             panel and shut its own subject — the defect this INVOKE was corrected for. Regions \
             beginning `attachments`: {}.",
            list(&declared_names(&trace, ui_rect, "attachments"))
        )));
    };
    if before != 0 {
        return Err(Error::new(format!(
            "the fixture already carries {before} attachment(s), so `count` cannot be the oracle \
             for what this check attaches. Use a document with none."
        )));
    }

    // --- B: attach ----------------------------------------------------------
    let attach = declared(&trace, ui_rect, ATTACH_REGION).ok_or_else(|| {
        Error::new(format!(
            "no `{ATTACH_REGION}` region. Regions beginning `attachments`: {}.",
            list(&declared_names(&trace, ui_rect, "attachments"))
        ))
    })?;
    driver.click_at(session.frame()?.declared_center(attach))?;
    session.settle(30);

    let trace = session.trace()?;
    let Some(read) = trace.events(ATTACH_READ).last() else {
        return Ok(Some(format!(
            "clicking Attach produced no `{ATTACH_READ}` line, so the picker did not answer or the \
             file was not read. ★ Suspect the seam first: `{ATTACH_ENV}` is how a native modal is \
             answered in this harness, and a build that stopped consulting it would open a real \
             dialog this check cannot reach and would then look like a hang. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("the file was read: `{}`", read.raw));
    if trace.events(ATTACHED).count() == 0 {
        return Ok(Some(format!(
            "the file was read and no `{ATTACHED}` line followed, so the engine never wrote it. A \
             refused `vector_edit` traces `{ATTACHED}-refused` — look for that first; the engine \
             refuses an encrypted document, a certified one, and a name tree it cannot extend."
        )));
    }
    Ok(None)
}

/// The panel reads the file back, and a saved copy is byte-identical.
fn read_back_and_save(
    report: &mut CheckReport,
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    saved_to: &Path,
    source: &Path,
) -> Result<Option<String>> {
    // --- C: the panel reads it back ----------------------------------------
    let after = census(session)?.unwrap_or(0);
    if after != 1 {
        return Ok(Some(format!(
            "the engine attached the file and the panel lists {after}. The panel reads the \
             SESSION, so a zero here means it is reading the file on disk instead — an operator \
             would attach a file and see nothing until they saved."
        )));
    }
    report.note("★ the panel read the attachment back out of the session");

    // --- D & E: save a copy, and compare the bytes -------------------------
    let trace = session.trace()?;
    let save = declared(&trace, ui_rect, SAVE_REGION).ok_or_else(|| {
        Error::new(format!(
            "no `{SAVE_REGION}` region on the first row. Regions: {}.",
            list(&declared_names(&trace, ui_rect, "attachments"))
        ))
    })?;
    driver.click_at(session.frame()?.declared_center(save))?;
    session.settle(30);

    let trace = session.trace()?;
    let Some(saved) = trace.events(SAVED).last() else {
        return Ok(Some(format!(
            "clicking Save a copy produced no `{SAVED}` line. A decline traces \
             `attachment-save-declined`, a cancelled picker traces `attachment-save-cancelled`, \
             and a failed write traces `attachment-save-failed` — one of those three will say \
             which. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("the save reported: `{}`", saved.raw));

    // THE ASSERTION THAT CANNOT BE FAKED.
    //
    // Everything above is the program's own account of itself. This is the
    // bytes. A build that stored the path rather than the stream, truncated the
    // write, or saved the wrong row passes every line above and fails here.
    let written = std::fs::read(saved_to).map_err(|err| {
        Error::new(format!(
            "the save reported success and {} cannot be read: {err}. That is a harness or \
             filesystem fault rather than a verdict on the program, so it is a SKIP.",
            saved_to.display()
        ))
    })?;
    let original = std::fs::read(source).map_err(|err| {
        Error::new(format!(
            "cannot re-read the source fixture {}: {err}.",
            source.display()
        ))
    })?;
    if written != original {
        return Ok(Some(format!(
            "THE BYTES DID NOT SURVIVE THE ROUND TRIP. Attached {} ({} bytes); got back {} bytes. \
             Every line the program wrote reported success, which is the whole reason this check \
             compares the file rather than the trace: an embedded file changes no pixel, so a \
             truncated or substituted stream has no visible symptom at all.",
            source.display(),
            original.len(),
            written.len()
        )));
    }
    report.note(format!(
        "★★★ {} bytes came back identical to what went in",
        written.len()
    ));
    Ok(None)
}

/// Removing the attachment empties the panel.
fn remove(
    report: &mut CheckReport,
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
) -> Result<Option<String>> {
    // --- F: remove ----------------------------------------------------------
    let trace = session.trace()?;
    let remove = declared(&trace, ui_rect, REMOVE_REGION).ok_or_else(|| {
        Error::new(format!(
            "no `{REMOVE_REGION}` region on the first row. ★ A **page-level** attachment
             deliberately has no Remove — it is removed as a comment — so if the row under test \
             is one of those this is the panel behaving correctly and the check aiming wrongly. \
             Regions: {}.",
            list(&declared_names(&trace, ui_rect, "attachments"))
        ))
    })?;
    driver.click_at(session.frame()?.declared_center(remove))?;
    session.settle(24);

    let trace = session.trace()?;
    if trace.events(DETACHED).count() == 0 {
        return Ok(Some(format!(
            "clicking Remove produced no `{DETACHED}` line. Trace: {}.",
            session.trace_path().display()
        )));
    }
    let removed = census(session)?.unwrap_or(usize::MAX);
    if removed != 0 {
        return Ok(Some(format!(
            "the attachment was removed and the panel still lists {removed}. The count must be \
             exactly 0 — one was attached and one was removed — and 'fewer than before' would \
             pass on a build that removed the wrong one from a longer list."
        )));
    }
    report.note("★★ the attachment is gone from the session's own listing");
    Ok(None)
}
