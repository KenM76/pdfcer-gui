//! `chunk_boxes_show_what_a_text_block_is_made_of` — **the boxes O215 asks
//! for, driven: they appear on a click, the switch turns them off, and the
//! switch turns them back on.**
//!
//! Design and rationale: `docs/modules/ui-verify-text/checks/text_chunks.md`.

use crate::checks::chunks::press_the_toggle;
use crate::checks::chunks::{
    DECLINED_EVENT, DRAWN_EVENT, EXPECTED_CHUNKS, MODE, PAGE_REGION, SELECTION_EVENT, Verdict,
    verdict,
};
use crate::checks::driving::{SHELL_DIAG_ENV, click_mode_segment, declared, declared_names, list};
use crate::checks::scripteddrive::offscreen;
use crate::checks::scriptedmarks::SWITCH_EVENT;
use crate::checks::shared::aim_window;
use crate::checks::{Check, CheckContext};
use crate::coords::{DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;

pub struct TheChunkBoxesShowWhatATextBlockIsMadeOf;

impl Check for TheChunkBoxesShowWhatATextBlockIsMadeOf {
    fn name(&self) -> &'static str {
        "chunk_boxes_show_what_a_text_block_is_made_of"
    }

    fn defect(&self) -> &'static str {
        "clicking a block of text shows nothing about what it is made of, so the chunk a drag \
         will pick up is an invisible target and the same gesture takes the chunk one time and \
         the whole block the next — or the switch that governs the boxes is registered and \
         cannot be reached, or reaches the dispatch and changes nothing on the page"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

#[allow(clippy::too_many_lines)]
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    // PINNED: `--pdf` and `--doc-point` are read and IGNORED. The header says
    // why the document has to be this one.
    let (pdf, target) = crate::fixture::text_point_target();
    if !pdf.is_file() {
        return Ok(Some(format!(
            "the text fixture is not at {}. It is committed to this repository, so an absence is \
             a broken checkout rather than an unavailable precondition, and is reported as a \
             failure for that reason — a SKIP would say the opposite.",
            pdf.display()
        )));
    }
    report.note(format!(
        "--pdf and --doc-point are IGNORED: this check pins {} at page 0, {:.0}, {:.0} — inside \
         the first of six lines in one text object",
        pdf.display(),
        target.x,
        target.y
    ));
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))?;
    let page: PageGeometry = match ctx.page_size {
        Some((w, h)) => PageGeometry {
            width_pt: w,
            height_pt: h,
        },
        None => crate::fixture::page_geometry(&pdf).ok_or_else(|| {
            Error::new("could not read a page size from the fixture. Pass --page-size.")
        })?,
    };

    let mut spec = LaunchSpec::new(&exe, ctx.out("text-chunks.trace.txt"));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = offscreen(ctx, &mut spec, "text-chunks")?;

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!(
        "launched {} as pid {}",
        exe.display(),
        session.pid()
    ));
    session.settle(45);

    click_mode_segment(&session, &pointer, ui_rect, MODE)?;
    if declared(&session.trace()?, ui_rect, PAGE_REGION).is_none() {
        return Err(Error::new(format!(
            "no `{PAGE_REGION}` region, so no sheet is on screen. Regions beginning `page`: {}.",
            list(&declared_names(&session.trace()?, ui_rect, "page"))
        )));
    }

    // --- A: what state did this run START in? -------------------------------
    //
    // Unanchored, and the header argues it: the painter runs every frame from
    // launch, so the newest of the two lines IS the current state. The switch
    // is persisted beside the exe, so a previous run that ended with the boxes
    // off is a fact about the machine and not about the build.
    let start = verdict(&session.trace()?, 0).ok_or_else(|| {
        Error::new(format!(
            "the painter has said nothing about the chunk boxes since launch — neither \
             `{DRAWN_EVENT}` nor `{DECLINED_EVENT}`. `canvas::painting::draw` calls \
             `draw_chunks` unconditionally, so a silent channel means the canvas is not being \
             painted at all, which is a precondition failure rather than a verdict on this \
             feature. Trace: {}.",
            session.trace_path().display()
        ))
    })?;
    if start == Verdict::Declined("switched-off".to_owned()) {
        report.note(
            "the boxes were OFF at launch — a previous run of this check, or the operator, left \
             the preference that way. Turning them on before measuring; they are left ON however \
             this check ends.",
        );
        if let Some(failure) = press_the_toggle(&session, &pointer, ui_rect, true, report)? {
            return Ok(Some(failure));
        }
    }

    // --- B: a click on the text must draw one box per chunk ------------------
    let at = aim_window(
        ctx,
        &session,
        page,
        DocPoint::new(target.page, target.x, target.y),
    )?;
    let mark = session.trace()?.mark();
    pointer.click(&session, at)?;
    session.settle(28);

    let trace = session.trace()?;
    let Some(after_click) = verdict(&trace, mark) else {
        let selected = trace
            .last(SELECTION_EVENT)
            .map_or_else(|| "nothing at all".to_owned(), |l| l.raw.clone());
        return Ok(Some(format!(
            "★★★ THE CLICK CHANGED NOTHING ABOUT THE BOXES: neither `{DRAWN_EVENT}` nor \
             `{DECLINED_EVENT}` was written after the click, so the painter's answer is still \
             the one it gave before the gesture, with nothing selected. The selection line says: \
             `{selected}`. If that reports a selection, the painter is not asking \
             `canvas::chunks::outlines`; if it reports none, the click did not select the text. \
             Trace: {}.",
            session.trace_path().display()
        )));
    };
    match &after_click {
        Verdict::Drawn { page: on, count } if *count == EXPECTED_CHUNKS && *on == target.page => {
            report.note(format!(
                "★★ the click drew one box per chunk: `{after_click}` — the six lines this \
                 fixture's single text object is written in"
            ));
        }
        Verdict::Drawn { page: on, .. } => {
            return Ok(Some(format!(
                "★★ THE BOXES ARE WRONG, NOT ABSENT: `{after_click}`, and this fixture's one \
                 text object holds {EXPECTED_CHUNKS} chunks on page {}.
\
                 `drawn=0` specifically means `overlay::draw_chunk_boxes` was reached and its \
                 loop never ran — the count comes back out of that loop — so the boxes were \
                 computed and none reached the canvas. Any other count is a box walk that \
                 stopped early, or an engine whose line granularity has moved: \
                 `ObjectModelProvider::text_line_count_of` is what `chunks::outlines` asks, and \
                 `text_line_bounds_canvas_of` is what may be answering `None` for some of them. \
                 Painted on page {on}. Trace: {}.",
                target.page,
                session.trace_path().display()
            )));
        }
        Verdict::Declined(reason) => {
            return Ok(Some(format!(
                "★★★ THE CLICK SELECTED AND NO BOXES APPEARED: `{after_click}`.\n\
                 `single-chunk` means the object under the pointer is one line, so this fixture \
                 has changed and the check is measuring nothing. `not-text` means the click \
                 landed on something that is not a text object. `nothing-selected` means the \
                 click did not select at all. `no-provider` means the page decomposition was not \
                 available on that frame, which is the program. Reason: `{reason}`. Trace: {}.",
                session.trace_path().display()
            )));
        }
    }

    // --- C: the switch must turn them off ------------------------------------
    let mark = session.trace()?.mark();
    if let Some(failure) = press_the_toggle(&session, &pointer, ui_rect, false, report)? {
        return Ok(Some(failure));
    }
    let off = verdict(&session.trace()?, mark);
    if off != Some(Verdict::Declined("switched-off".to_owned())) {
        // Restore before reporting. This check leaves the boxes on however it
        // ends, and a failure here is exactly the run that would otherwise
        // poison the next one.
        let _ = press_the_toggle(&session, &pointer, ui_rect, true, report);
        return Ok(Some(format!(
            "★★★ THE SWITCH DOES NOT GOVERN THE BOXES: the command was invoked, the application \
             wrote `{SWITCH_EVENT} enabled=false`, and the painter's answer is {}.\n\
             The two homes have come apart — `canvas::painting::draw_chunks` reads the LIVE \
             answer through `chunks::enabled`, and a build reading `Prefs::text_chunks` instead \
             is one restart behind its own switch, which looks to an operator like a control \
             that does nothing until tomorrow. Trace: {}.",
            off.map_or_else(
                || format!("silence — neither `{DRAWN_EVENT}` nor `{DECLINED_EVENT}` since"),
                |v| format!("`{v}`")
            ),
            session.trace_path().display()
        )));
    }
    report.note("★★★ the switch turned them off, and the painter honoured it on the next frame");

    // --- D: …and back on, which is also how this check cleans up -------------
    let mark = session.trace()?.mark();
    if let Some(failure) = press_the_toggle(&session, &pointer, ui_rect, true, report)? {
        return Ok(Some(failure));
    }
    let back = verdict(&session.trace()?, mark);
    if back
        != Some(Verdict::Drawn {
            page: target.page,
            count: EXPECTED_CHUNKS,
        })
    {
        return Ok(Some(format!(
            "★★ THE BOXES DID NOT COME BACK: the switch was pressed a second time and the \
             painter's answer is {}. A toggle that only turns something off is a control an \
             operator presses once and then restarts the program to undo — and the selection has \
             not changed, so there is nothing else for the difference to be about. Trace: {}.",
            back.map_or_else(|| "silence".to_owned(), |v| format!("`{v}`")),
            session.trace_path().display()
        )));
    }
    report.note("★ …and a second press brought them back, leaving the switch as it was found");
    pointer.gone(&session)?;
    Ok(None)
}
