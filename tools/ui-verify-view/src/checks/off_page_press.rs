//! `a_band_that_starts_in_the_margin_reaches_an_object_off_the_page` — **the
//! half of O23 that had nothing to enable.**
//!
//! Design and rationale: `docs/modules/ui-verify-view/checks/off_page_press.md`.

use crate::checks::driving::{
    SHELL_DIAG_ENV, arm_select_from_ribbon, click_mode_segment, declared, declared_names, list,
};
use crate::checks::scripteddrive::{offscreen, shot};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::fixture::workspace_root;
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;
use crate::trace::{Trace, TraceLine};
use std::path::Path;

/// Content selection needs Edit.
const RIBBON_MODE: &str = "edit";

/// Single-page display, then **100%** — not fit-page.
const INVOKE: &str = "mode.edit,view.page_single,view.zoom_actual";

/// The band's mode and kind breakdown.
const MODE: &str = "marquee-mode"; // ui-text-exempt: a trace event name, never displayed

/// **Which of the canvas's two interactive rectangles owned the frame** —
/// the direct evidence that the mechanism under test ran, as opposed to the
/// band having arrived by some other route.
const SURFACE: &str = "canvas-surface"; // ui-text-exempt: a trace event name, never displayed

/// The word that means the press landed on the pasteboard.
const PASTEBOARD: &str = "pasteboard"; // ui-text-exempt: a trace field value, never displayed

/// The page region, so a failure can say whether a sheet was drawn at all.
const PAGE_REGION: &str = "page"; // ui-text-exempt: a trace region name, never displayed

/// **The scroll area the page is drawn inside**, whose grey margin is the
/// subject. Not the page's own rect: every point this check aims at is outside
/// that by construction.
const VIEWPORT_REGION: &str = "canvas-viewport"; // ui-text-exempt: a trace region name

/// The fixture, relative to the workspace root. Shared with `off_page_marquee`.
const FIXTURE: &str = "fixtures/off-page-object.pdf";

/// Its page.
const FIXTURE_PAGE: PageGeometry = PageGeometry {
    width_pt: 200.0,
    height_pt: 200.0,
};

/// **The band's origin — in the grey, and this is the whole subject.**
const BAND_FROM: (f64, f64) = (-20.0, 190.0);

/// Further into the grey and down, so the drag is right-to-left and the band is
/// a crossing window. x = −100 rather than −200 for the same reason as in
/// `off_page_marquee`: it must touch the square without being able to enclose
/// it.
const BAND_TO: (f64, f64) = (-100.0, 120.0);

/// The fixture's off-page square `(left, bottom, right, top)`, transcribed from
/// its own content stream — the oracle the unit tests below measure the band
/// against.
#[cfg(test)]
const SQUARE_B: (f64, f64, f64, f64) = (-160.0, 100.0, -40.0, 140.0);

/// The fixture's on-page square, likewise.
#[cfg(test)]
const SQUARE_A: (f64, f64, f64, f64) = (40.0, 40.0, 100.0, 100.0);

/// See the module documentation.
pub struct ABandThatStartsInTheMarginReachesAnObjectOffThePage;

impl Check for ABandThatStartsInTheMarginReachesAnObjectOffThePage {
    fn name(&self) -> &'static str {
        "a_band_that_starts_in_the_margin_reaches_an_object_off_the_page"
    }

    fn defect(&self) -> &'static str {
        "a press that begins in the grey beside the sheet is not a gesture at all, so the space \
         O23 added to scroll into cannot be used to reach anything — the operator scrolls out \
         to where a dropped object is and finds the canvas inert"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event, so this check cannot reach the \
             mode selector or the Select tool.",
            ctx.profile.name
        ))
    })?;
    let pdf = workspace_root().join(FIXTURE);
    if !pdf.is_file() {
        return Err(Error::new(format!(
            "the off-page fixture is not at {}. It is 485 bytes of hand-written PDF syntax, \
             shared with `off_page_marquee`; the generator is in its commit message.",
            pdf.display()
        )));
    }

    let (session, pointer) = launch(ctx, report, &exe, &pdf)?;
    prepare(&session, &pointer, ui_rect, report)?;

    // --- aim -----------------------------------------------------------------
    //
    // BOTH corners go through the off-page conversion here, where
    // `off_page_marquee` sends only its destination that way. That asymmetry is
    // the difference between the two checks stated in arithmetic: this gesture
    // has no point on the paper at all.
    press_in_margin(ctx, &session, &pointer, ui_rect, report)?;

    // --- read ----------------------------------------------------------------
    let trace = session.trace()?;
    let surfaces = match grasped_surfaces(&trace, &session) {
        Ok(surfaces) => surfaces,
        Err(failure) => return Ok(Some(failure)),
    };
    if let Some(failure) = band_failure(&trace, &session, report) {
        return Ok(Some(failure));
    }

    report.note(
        "★★★ a press that began in the grey beside the sheet became a rubber band, and that \
         band took exactly one object — which on this fixture can only be the square lying \
         ENTIRELY off the left edge. That is O23's second half at the input surface: the space \
         part A gave the operator to scroll into is now a space they can reach into",
    );
    report.note(format!(
        "★ surfaces decided this run, in order: {}, and at least one of them carried \
         `pastegesture=true` — the field a hover-only rectangle cannot produce. The trace is \
         de-duplicated per slot, so this is the sequence of CHANGES and not one entry per frame",
        list(&surfaces)
    ));

    let png = ctx.out("off-page-press.png");
    if shot(&session, &pointer, &png).is_ok() {
        report.artifact(png);
    }
    pointer.gone(&session)?;
    Ok(None)
}

/// Launch the fixture off-screen with the diagnostic switches and wait for the trace to start.
fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    exe: &Path,
    pdf: &Path,
) -> Result<(Session, ScriptedPointer)> {
    let mut spec = LaunchSpec::new(exe, ctx.out("off-page-press.trace.txt"));
    spec.pdf = Some(pdf.to_path_buf());
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.env
        .push(("PDFCER_DIAG_INVOKE".to_owned(), INVOKE.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = offscreen(ctx, &mut spec, "off-page-press")?;

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.note(format!(
        "launched {} as pid {} on {}",
        exe.display(),
        session.pid(),
        pdf.display()
    ));
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(40);

    let trace = session.trace()?;
    if !trace.started(ctx.profile.vocab.start_event) {
        return Err(Error::new(format!(
            "the trace has no `{}` line, so the diagnostic switch did not reach the process. \
             Captured stderr is at {}.",
            ctx.profile.vocab.start_event,
            session.trace_path().display()
        )));
    }
    Ok((session, pointer))
}

/// Enter the edit mode, confirm a sheet is on screen and arm the select tool.
fn prepare(
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<()> {
    click_mode_segment(session, pointer, ui_rect, RIBBON_MODE)?;
    session.settle(12);

    if declared(&session.trace()?, ui_rect, PAGE_REGION).is_none() {
        return Err(Error::new(format!(
            "no `{PAGE_REGION}` region, so no sheet is on screen. Regions beginning `page`: {}.",
            list(&declared_names(&session.trace()?, ui_rect, "page"))
        )));
    }
    if !arm_select_from_ribbon(session, pointer, ui_rect, report)? {
        return Err(Error::new(
            "the select tool could not be armed from the ribbon, so no rubber band could be \
             started. Nothing about pressing in the margin was measured.",
        ));
    }
    Ok(())
}

/// Convert both off-page corners to window points and drag the band between them.
fn press_in_margin(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<()> {
    let trace = session.trace()?;
    let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, FIXTURE_PAGE, 0)?;
    let viewport = declared(&trace, ui_rect, VIEWPORT_REGION).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{VIEWPORT_REGION}` region, so this check has no bound \
             to convert an off-page point against. It cannot fall back to the page's own rect: \
             every point this check aims at is outside that by construction."
        ))
    })?;
    let from =
        mapping.doc_to_window_off_page(DocPoint::new(0, BAND_FROM.0, BAND_FROM.1), viewport)?;
    let to = mapping.doc_to_window_off_page(DocPoint::new(0, BAND_TO.0, BAND_TO.1), viewport)?;
    report.note(format!(
        "band ({:.0}, {:.0}) → ({:.0}, {:.0}) in page points — NEITHER corner is on the sheet, \
         and the press begins {:.0} pt left of its edge",
        BAND_FROM.0, BAND_FROM.1, BAND_TO.0, BAND_TO.1, -BAND_FROM.0
    ));

    pointer.drag(session, from, to, 8)?;
    session.settle(40);
    Ok(())
}

/// The surfaces decided this run, or the failure when the pasteboard never held the gesture.
fn grasped_surfaces(trace: &Trace, session: &Session) -> std::result::Result<Vec<String>, String> {
    // First: **did the pasteboard ever hold a GESTURE?** — not merely
    // "was the pasteboard chosen".
    //
    // ⚠ MEASURED, 2026-09-10, and this check got it wrong on its first draft.
    // `canvas::trace::surface` is emitted every frame from the pointer's
    // POSITION, so `surface=pasteboard` appears whenever the pointer is off the
    // sheet — **including on a build whose scroll content senses nothing but
    // hover.** Asserting on that value alone produced, against a deliberately
    // falsified build, a failure message reading *"the `Sense` is right"* when
    // the `Sense` was the one thing that had been broken. A confident wrong
    // attribution sends the next reader to the wrong file, which is worse than
    // reporting nothing.
    //
    // `pastegesture=true` is the field a hover-only rectangle cannot produce,
    // because `Response::dragged()` is false forever without a drag sense. It
    // is therefore the field that separates the two repairs, and it is the one
    // asserted on.
    let surfaces: Vec<String> = trace
        .events(SURFACE)
        .filter_map(|l| l.get("surface").map(str::to_owned))
        .collect();
    let grasped = trace
        .events(SURFACE)
        .any(|l| l.get("surface") == Some(PASTEBOARD) && l.get("pastegesture") == Some("true"));
    if !grasped {
        return Err(format!(
            "★★★ THE GREY NEVER HELD THE GESTURE: no `{SURFACE}` line reports \
             `surface={PASTEBOARD} … pastegesture=true`. Surfaces decided this run: {}.\n\n\
             ★★ Suspect the `Sense` on the scroll content FIRST — and note what this check is \
             NOT saying. `surface={PASTEBOARD}` on its own means only that the pointer was off \
             the sheet, and it is emitted on a hover-only build too; that is why it is not the \
             assertion. `canvas::present::show` allocates that rectangle once, before any page, \
             and it read `Sense::hover()` from the day O23's pasteboard shipped until \
             2026-09-10. With hover, `Response::dragged()` is false forever and this field can \
             never be true.\n\n\
             ★ If it already reads `click_and_drag`, the next suspect is allocation ORDER: the \
             content must be allocated BEFORE the pages, because egui gives an overlap to the \
             widget registered later. Reversed, the pages would swallow every press — including \
             the ones out here. Trace: {}.",
            list(&surfaces),
            session.trace_path().display()
        ));
    }
    Ok(surfaces)
}

/// The failure, if the band never began, was not a crossing window, or took the wrong count.
fn band_failure(trace: &Trace, session: &Session, report: &mut CheckReport) -> Option<String> {
    let Some(mode) = trace.events(MODE).last() else {
        return Some(format!(
            "★★★ THE GREY HELD THE GESTURE AND NO BAND EVER BEGAN: `{SURFACE}` reported \
             `surface={PASTEBOARD} … pastegesture=true`, so the scroll content DID sense the \
             drag, and no `{MODE}` line followed it.\n\n\
             The `Sense` is therefore right — this is the one branch of this check entitled to \
             say so — and the gesture is being lost after it. Two candidates, in order: the \
             response handed to `canvas::interact` is still the acting PAGE's, since a frame \
             that decides `Pasteboard` and then passes `&image_response` produces exactly this \
             trace; or `canvas::presspick` read the press as landing on ink and started a move \
             instead of a band. Look for `selection-set … via=press` in the trace to tell those \
             apart. Trace: {}.",
            session.trace_path().display()
        ));
    };
    report.note(format!("the band ran: `{}`", mode.raw));

    if mode.get("crossing") != Some("true") {
        return Some(format!(
            "A RIGHT-TO-LEFT DRAG WAS NOT READ AS A CROSSING WINDOW: `{}`. The band went from \
             x={:.0} to x={:.0}, which is leftward. See `Drag::outcome`. This matters here \
             rather than being cosmetic: an enclosing band over this rect surrounds nothing, so \
             the hit count below would be zero for a reason that has nothing to do with the \
             pasteboard.",
            mode.raw, BAND_FROM.0, BAND_TO.0
        ));
    }
    hits_failure(mode, session)
}

/// The failure when the band found nothing or more than the off-page square.
fn hits_failure(mode: &TraceLine, session: &Session) -> Option<String> {
    let hits = mode.get_usize("hits").unwrap_or_default();
    if hits == 0 {
        return Some(format!(
            "★★ A BAND BEGAN IN THE GREY AND FOUND NOTHING: `{}`.\n\n\
             The pasteboard took the press and the band ran, so O23's part B is live at the \
             input surface and the failure is in the hit test. The band covers x −100…−20, \
             y 120…190 and the fixture's off-page square occupies x −160…−40, y 100…140, so \
             they overlap by 60 × 20 pt.\n\n\
             ★ Check the marquee's canvas→PDF conversion first, and check whether the rect is \
             being clamped to the media box on the way: every coordinate in this band is \
             NEGATIVE in x, and a clamp to zero collapses it to a zero-width rect that \
             intersects nothing while still looking like a rect. Trace: {}.",
            mode.raw,
            session.trace_path().display()
        ));
    }
    if hits > 1 {
        return Some(format!(
            "★★ THE BAND TOOK MORE THAN THE OFF-PAGE SQUARE: {hits} hits from `{}`.\n\n\
             This fixture has exactly two objects and the band is aimed to miss the on-page one \
             on BOTH axes — it ends at x=−20 where that square starts at x=40, and its lower \
             edge is y=120 where that square's top is y=100. More than one hit means the band \
             covered more than it was aimed at, so the count no longer proves anything about \
             reaching off the page and this check's whole argument is void. Re-derive the \
             geometry before touching the feature.",
            mode.raw
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{BAND_FROM, BAND_TO, FIXTURE_PAGE, SQUARE_A, SQUARE_B};

    /// The band's rect, normalised.
    fn band() -> (f64, f64, f64, f64) {
        (
            BAND_FROM.0.min(BAND_TO.0),
            BAND_FROM.1.min(BAND_TO.1),
            BAND_FROM.0.max(BAND_TO.0),
            BAND_FROM.1.max(BAND_TO.1),
        )
    }

    /// **The whole subject in one assertion: the press is not on the
    /// sheet.**
    #[test]
    fn the_press_does_not_begin_on_the_page() {
        assert!(
            BAND_FROM.0 < 0.0,
            "the band's ORIGIN must be outside the media box — a band that starts on paper is \
             carried by the page's own response no matter where it goes, which is the sibling \
             check and not this one"
        );
        assert!(
            BAND_TO.0 < 0.0,
            "and so must its destination: this gesture has no point on the sheet at all"
        );
        let _ = FIXTURE_PAGE;
    }

    /// **The band must touch the off-page square without enclosing it**, or
    /// the check stops discriminating between the two marquee modes and would
    /// be green under the pre-O88 behaviour it is written to exclude.
    #[test]
    fn the_band_touches_the_off_page_square_but_cannot_enclose_it() {
        let (bl, bb, br, bt) = band();
        let (sl, sb, sr, st) = SQUARE_B;
        assert!(bl < sr && br > sl, "the band must overlap the square in x");
        assert!(bb < st && bt > sb, "the band must overlap the square in y");
        assert!(
            bl > sl,
            "the band must NOT reach the square's left edge, or an ENCLOSING band would satisfy \
             this check too"
        );
    }

    /// **The band must miss the on-page square**, or `hits == 1` proves
    /// nothing about where the objects are.
    #[test]
    fn the_band_misses_the_on_page_square_on_both_axes() {
        let (_, bb, br, _) = band();
        let (al, _, _, at) = SQUARE_A;
        assert!(
            br < al,
            "the band's right edge ({br}) must sit left of the on-page square's left ({al})"
        );
        assert!(
            bb > at,
            "and its lower edge ({bb}) must sit above that square's top ({at})"
        );
    }

    /// The drag is right-to-left, so it is a crossing window.
    #[test]
    fn the_drag_is_right_to_left() {
        assert!(BAND_TO.0 < BAND_FROM.0);
    }

    /// **The origin must clear the off-page square by more than the pick
    /// tolerance**, or the press selects that square directly, no band runs,
    /// and the check reports a marquee defect that does not exist.
    #[test]
    fn the_origin_clears_the_off_page_square() {
        let (sl, sb, sr, st) = SQUARE_B;
        let dx = if BAND_FROM.0 < sl {
            sl - BAND_FROM.0
        } else if BAND_FROM.0 > sr {
            BAND_FROM.0 - sr
        } else {
            0.0
        };
        let dy = if BAND_FROM.1 < sb {
            sb - BAND_FROM.1
        } else if BAND_FROM.1 > st {
            BAND_FROM.1 - st
        } else {
            0.0
        };
        let gap = dx.hypot(dy);
        assert!(
            gap >= 20.0,
            "the press origin is {gap:.1} pt from the off-page square, which is inside the \
             range `canvas::presspick`'s tolerance can reach at a low zoom — the press would \
             select it instead of starting a band"
        );
    }
}
