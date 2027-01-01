//! `a_paste_review_may_not_do_says_so` — **the other side of the driven
//! sweep's finding A1: the chord gets through, and the refusal is a sentence.**
//!
//! Design and rationale: `docs/modules/ui-verify-clipboard/checks/clipboard_mode.md`.

use crate::checks::driving::{self, SHELL_DIAG_ENV, click_mode_segment, declared, list};
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Phase, Result};
use crate::input::Driver;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;
use crate::sys::vk;
use crate::trace::Trace;

/// Where the operand is prepared: the only mode that may select page content.
const COPY_MODE: &str = "edit";
/// Where the paste is attempted: the mode the defect was reported in.
const PASTE_MODE: &str = "review";
/// The fixture, pinned. Any `--pdf` is ignored and the check says so.
const FIXTURE: &str = "fixtures/a1-titleblock.pdf";

/// `clipboard-copy kind=selection page=… objects=… annots=… thin=… bytes=…`.
const COPY_EVENT: &str = "clipboard-copy";
/// `chord-not-offered id=… mode=…` — the gate this defect lived in.
const CHORD_NOT_OFFERED: &str = "chord-not-offered";
/// `command-declined id=… reason=…` — the dispatcher's own refusal line.
const COMMAND_DECLINED: &str = "command-declined";
/// The command `Ctrl+V` resolves to.
const PASTE_COMMAND: &str = "edit.paste";
/// The `reason=` the paste's mode gate publishes.
const PASTE_REFUSED_REASON: &str = "mode-cannot-paste-here";
/// The status bar's worded-decline region.
///
/// Matched literally, and `pdfcer_gui_decline`'s own constant says so on the
/// other side: renaming it silently un-aims this assertion.
const DECLINE_REGION: &str = "status-group:decline";

/// See the module documentation.
pub struct APasteReviewMayNotDoSaysSo;

impl Check for APasteReviewMayNotDoSaysSo {
    fn name(&self) -> &'static str {
        "a_paste_review_may_not_do_says_so"
    }

    fn defect(&self) -> &'static str {
        "Ctrl+V in Review is refused by the mode gate before it reaches the clipboard at all — \
         so a reviewer who copied a comment has nowhere to put it — or the gate was opened and \
         the refusal that remains for page content is a silent return, which is a keystroke \
         that does nothing and says nothing"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, ui_rect) = launch(ctx, report)?;
    let (trace, objects) = match paste_in_review(report, &session, ui_rect)? {
        Ok(value) => value,
        Err(fail) => return Ok(Some(fail)),
    };
    refused_and_told(report, &session, ui_rect, &trace, objects)
}

/// Launches in Edit over page content.
fn launch<'a>(ctx: &'a CheckContext, report: &mut CheckReport) -> Result<(Session, &'a str)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    if !ctx.allow_input {
        return Err(Error::new(
            "input is disabled (--no-input). This check clicks two mode segments and presses \
             Ctrl+A, Ctrl+C and Ctrl+V. Reported as SKIPPED rather than passed.",
        ));
    }
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;

    let pdf = ctx.source_root.clone().unwrap_or_default().join(FIXTURE);
    let pdf = if pdf.exists() {
        pdf
    } else {
        std::path::PathBuf::from(FIXTURE)
    };
    if !pdf.exists() {
        return Err(Error::new(format!(
            "the fixture {FIXTURE} is not on disk. This check cannot use an arbitrary \
             document: it needs a page with page CONTENT on it, or Ctrl+A copies nothing and \
             the paste takes the markup branch — the opposite of the case under test."
        )));
    }
    // A sweep that supplied `--pdf` and had it thrown away must be told so: a
    // run that silently ignored a flag is indistinguishable from one that
    // honoured it.
    if ctx.pdf.is_some() {
        report.note(
            "★ this check IGNORES --pdf and pins fixtures/a1-titleblock.pdf: it needs a page \
             carrying page content, because a clip of NO content would exercise the markup \
             branch of the paste gate, which Review permits",
        );
    }

    let mut spec = LaunchSpec::new(&exe, ctx.out("clipboard-mode.trace.txt"));
    spec.pdf = Some(pdf.clone());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    Ok((session, ui_rect))
}

/// Copies page content in Edit and presses Ctrl+V in Review.
fn paste_in_review(
    report: &mut CheckReport,
    session: &Session,
    ui_rect: &str,
) -> Phase<(Trace, usize)> {
    report.artifact(session.trace_path().to_path_buf());
    report.note(format!("launched as pid {} on {FIXTURE}", session.pid()));
    session.settle(40);
    let driver = Driver::new(session.window());

    // --- 1: in Edit, put page CONTENT on the clipboard -----------------------
    click_mode_segment(session, &driver, ui_rect, COPY_MODE)?;
    session.settle(20);
    driver.press_chord(&[vk::CONTROL], vk::A)?;
    session.settle(12);
    driver.press_chord(&[vk::CONTROL], vk::C)?;
    session.settle(20);

    let trace = session.trace()?;
    let copy = trace.events(COPY_EVENT).last();
    let objects: usize = copy
        .as_ref()
        .and_then(|l| l.get("objects"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if objects == 0 {
        // SKIP, not FAIL. This check's subject is what Review does with a
        // content clip; a check that could not get one is not judging its own
        // subject, and saying "the paste was refused" about an empty clipboard
        // would be a pass for the wrong reason.
        return Err(Error::new(format!(
            "Ctrl+A then Ctrl+C in {COPY_MODE} put no page content on the clipboard, so there \
             is no content clip for {PASTE_MODE} to refuse. Last `{COPY_EVENT}` line: {}. \
             Either `edit.select_all` selected nothing on this fixture, or a focused widget \
             owned Ctrl+A. SKIPPED rather than failed. Trace: {}.",
            copy.map_or_else(|| "none".to_owned(), |l| l.raw.clone()),
            session.trace_path().display()
        )));
    }
    report.note(format!(
        "{objects} page object(s) copied in {COPY_MODE}: {}",
        copy.map_or_else(String::new, |l| l.raw.clone())
    ));

    // --- 2: switch to Review and press Ctrl+V --------------------------------
    click_mode_segment(session, &driver, ui_rect, PASTE_MODE)?;
    session.settle(20);
    driver.press_chord(&[vk::CONTROL], vk::V)?;
    session.settle(24);

    let trace = session.trace()?;

    // --- 3: the chord REACHED the dispatcher --------------------------------
    //
    // The A1 assertion, and the one that fails on the build that shipped.
    if let Some(refused) = trace
        .events(CHORD_NOT_OFFERED)
        .find(|l| l.get("id") == Some(PASTE_COMMAND))
    {
        return Ok(Err(format!(
            "★★★ CTRL+V NEVER REACHED THE CLIPBOARD IN {}: `{}`.\n\
             `{PASTE_COMMAND}` is refused by the MODE GATE, and `edit.copy` is not — so an \
             operator in the mode whose entire purpose is marking up somebody else's drawing \
             can copy a comment and has nowhere to put it. This is the state the driven sweep \
             of 2026-09-05 recorded as finding A1. Look at \
             `app::modes::capability::offers_command` and its escape list, NOT at \
             `objectclip::clipboard`: the dispatcher already gates the effect correctly on what is \
             on the clipboard and is never reached. Trace: {}.",
            PASTE_MODE.to_uppercase(),
            refused.raw,
            session.trace_path().display()
        )));
    }
    Ok(Ok((trace, objects)))
}

/// The paste was refused on what the clipboard holds, and the operator was told.
fn refused_and_told(
    report: &mut CheckReport,
    session: &Session,
    ui_rect: &str,
    trace: &Trace,
    objects: usize,
) -> Result<Option<String>> {
    // --- 4: …and was refused THERE, on what the clipboard holds --------------
    //
    // Without this, assertion 3 alone passes on a build where the paste
    // SUCCEEDED — a successful paste also emits no `chord-not-offered` — which
    // would be Review quietly adding a drawing's geometry to somebody else's
    // sheet. The gate opened in the wrong direction is a worse defect than the
    // one it was opened to fix.
    let declined = trace.events(COMMAND_DECLINED).find(|l| {
        l.get("id") == Some(PASTE_COMMAND) && l.get("reason") == Some(PASTE_REFUSED_REASON)
    });
    let Some(declined) = declined else {
        return Ok(Some(format!(
            "★★★ {} PASTED PAGE CONTENT, OR SAID NOTHING AT ALL. The chord reached the shell \
             (no `{CHORD_NOT_OFFERED}` line) and no `{COMMAND_DECLINED} id={PASTE_COMMAND} \
             reason={PASTE_REFUSED_REASON}` followed. {PASTE_MODE} authors MARKUP and does not \
             author page content — `MODES_AND_PANELS.md` Part 1 — so a clip of {objects} page \
             object(s) must be refused there. `{COMMAND_DECLINED}` lines in the trace: {}. \
             Trace: {}.",
            PASTE_MODE.to_uppercase(),
            list(
                &trace
                    .events(COMMAND_DECLINED)
                    .map(|l| l.raw.clone())
                    .collect::<Vec<_>>()
            ),
            session.trace_path().display()
        )));
    };
    report.note(format!("the dispatcher refused it: {}", declined.raw));

    // --- 5: …and the operator was TOLD ---------------------------------------
    //
    // The half that makes opening the gate safe. See the header's table: a
    // dispatcher that refuses silently is worse than the gate that refused
    // loudly, because `command-declined` is a diagnostic channel and an
    // operator cannot read it.
    if declared(trace, ui_rect, DECLINE_REGION).is_none() {
        return Ok(Some(format!(
            "★★★ THE REFUSAL IS SILENT. {PASTE_MODE} correctly refused the paste — `{}` — and \
             `{DECLINE_REGION}` was never published, so nothing on screen says so. From the \
             operator's chair that is a keystroke that does nothing, which is this project's \
             founding defect class, and the trace line above is not a surface. \
             `pdfcer_gui_clipverbs::clipboard`'s paste gate must call \
             `pdfcer_gui_decline::record_mode_refusal`. ⚠ It must NOT call \
             `app::actions::record_note`, which draws under `⚑ About your last edit:` for a \
             press where nothing happened. Status regions that did publish: {}. Trace: {}.",
            declined.raw,
            list(&driving::declared_names(trace, ui_rect, "status-group:")),
            session.trace_path().display()
        )));
    }

    report.note(
        "★★ Ctrl+V reached the dispatcher in Review, the dispatcher refused a CONTENT clip \
         there, and the refusal is on the status bar's worded-decline row",
    );
    Ok(None)
}
