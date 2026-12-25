//! `checks::os_image_paste` — **a picture another program copied pastes onto
//! the page at the pointer, and a paste takes the newer of two copies**
//!
//! Drives the window off the desktop through the scripted pointer, in Edit
//! mode on a copy of the engine corpus's `four-pages.pdf`. The harness writes
//! the clipboard itself, so it snapshots it first and restores it after, and
//! only if nobody but this check and the app under test wrote it since.
//!
//! Oracles are the app's `clip-pasted source=os` lines: a 64×32 bitmap stating
//! 3780 pixels per metre is 48×24 pt and must be centred within
//! [`TOLERANCE_PT`] of the pointer; a second paste elsewhere must land
//! elsewhere; Ctrl+Z must trace `undo-applied`; text alone must paste as text
//! and add no picture. Then pdfcer copies the
//! selection: a paste must be pdfcer's own (`clipboard-paste kind=selection`),
//! and after another program's 32×16 bitmap lands, the next paste must be that
//! bitmap at 24×12 pt.

use crate::checks::clipdrive::{
    ClipGuard, FIRST, PASTED, at, count, dib, lands, launch, rect, show, utf16,
};
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;
use crate::sys;

const OWN_PASTE: &str = "clipboard-paste";
const OWN_COPY: &str = "clipboard-copy";
const UNDONE: &str = "undo-applied";
const ADDED: &str = "add-image";
const SECOND: (f64, f64) = (400.0, 250.0);

/// See the module documentation.
pub struct AnOsPicturePastesAtThePointer;

impl Check for AnOsPicturePastesAtThePointer {
    fn name(&self) -> &'static str {
        "a_picture_copied_in_another_program_pastes_at_the_pointer"
    }

    fn defect(&self) -> &'static str {
        "a picture copied in another program pastes nothing, or lands away from the pointer, \
         or a paste after such a copy repeats pdfcer's own older clip"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        let mut guard = ClipGuard::take();
        let driven = launch(ctx, &mut report, "os-image-paste")
            .and_then(|(session, pointer)| drive(ctx, &mut report, &session, &pointer, &mut guard));
        report.note(guard.release());
        match driven {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

/// Hover `p`, paste, and return the newest `clip-pasted` line's rectangle if
/// the paste added one.
fn paste_at(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    p: (f64, f64),
) -> Result<Option<[f64; 4]>> {
    let before = count(session, PASTED)?;
    pointer.hover(session, at(ctx, session, p)?)?;
    pointer.paste(session, None, "x")?;
    session.settle(20);
    let trace = session.trace()?;
    Ok(trace.events(PASTED).nth(before).and_then(rect))
}

/// The failure when the last paste's bitmap was not handed to the engine as
/// samples: a `CF_DIB` round-tripped through an encoded file traces
/// `image=file`.
fn handed_over(session: &Session) -> Result<Option<String>> {
    let trace = session.trace()?;
    let line = trace.events(PASTED).last();
    Ok(match line.and_then(|l| l.get("image")) {
        Some("pixels") => None,
        _ => Some(format!(
            "the bitmap reached the engine other than as samples: `{}`.",
            line.map_or("", |l| l.raw.as_str())
        )),
    })
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    guard: &mut ClipGuard,
) -> Result<Option<String>> {
    let failure = match place_twice(ctx, report, session, pointer, guard)? {
        Some(failure) => Some(failure),
        None => match text_is_no_picture(ctx, session, pointer, guard)? {
            Some(failure) => Some(failure),
            None => newer_wins(ctx, report, session, pointer, guard)?,
        },
    };
    let parked = pointer.gone(session);
    match failure {
        Some(failure) => Ok(Some(failure)),
        None => parked.map(|_| None),
    }
}

/// A bitmap pastes at the pointer, at another point elsewhere, and undoes.
fn place_twice(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    guard: &mut ClipGuard,
) -> Result<Option<String>> {
    guard.set(&[(sys::CF_DIB, dib(64, 32))])?;
    let Some(first) = paste_at(ctx, session, pointer, FIRST)? else {
        return Ok(Some(format!(
            "pasting another program's picture traced no `{PASTED}` line."
        )));
    };
    report.note(format!("first paste {}", show(first)));
    if let Some(failure) = handed_over(session)? {
        return Ok(Some(failure));
    }
    if let Some(failure) = lands(first, FIRST, (48.0, 24.0)) {
        return Ok(Some(failure));
    }
    if count(session, ADDED)? == 0 {
        return Ok(Some(format!(
            "the paste placed nothing (no `{ADDED}` line)."
        )));
    }
    let Some(second) = paste_at(ctx, session, pointer, SECOND)? else {
        return Ok(Some("a second paste traced nothing.".to_owned()));
    };
    if let Some(failure) = lands(second, SECOND, (48.0, 24.0)) {
        return Ok(Some(format!("second paste: {failure}")));
    }
    let undos = count(session, UNDONE)?;
    pointer.key(session, None, "Z", Some("ctrl"))?;
    session.settle(20);
    Ok((count(session, UNDONE)? == undos).then(|| "Ctrl+Z did not undo the paste.".to_owned()))
}

/// Text alone on the clipboard pastes as text, never as a picture.
fn text_is_no_picture(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    guard: &mut ClipGuard,
) -> Result<Option<String>> {
    guard.set(&[(sys::CF_UNICODETEXT, utf16("plain words"))])?;
    let (pasted, added) = (count(session, PASTED)?, count(session, ADDED)?);
    pointer.hover(session, at(ctx, session, FIRST)?)?;
    pointer.paste(session, None, "plain words")?;
    session.settle(20);
    if count(session, ADDED)? != added {
        return Ok(Some(
            "text on the clipboard was placed as a picture.".to_owned(),
        ));
    }
    let trace = session.trace()?;
    let as_text = trace
        .events(PASTED)
        .nth(pasted)
        .is_some_and(|l| l.get("kind") == Some("text"));
    Ok((!as_text).then(|| format!("pasting text traced no `{PASTED} kind=text` line.")))
}

/// pdfcer's clip pastes until another program copies; then that copy does.
fn newer_wins(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    guard: &mut ClipGuard,
) -> Result<Option<String>> {
    guard.set(&[(sys::CF_DIB, dib(64, 32))])?;
    if paste_at(ctx, session, pointer, FIRST)?.is_none() {
        return Ok(Some("the picture to copy was not placed.".to_owned()));
    }
    let copies = count(session, OWN_COPY)?;
    pointer.copy(session, None)?;
    session.settle(20);
    guard.adopt();
    if count(session, OWN_COPY)? == copies {
        return Ok(Some(format!(
            "copying the pasted picture traced no `{OWN_COPY}`."
        )));
    }
    let own = count(session, OWN_PASTE)?;
    if paste_at(ctx, session, pointer, SECOND)?.is_some() {
        return Ok(Some(
            "after pdfcer copied, a paste read the OS clipboard instead of pdfcer's clip."
                .to_owned(),
        ));
    }
    if count(session, OWN_PASTE)? == own {
        return Ok(Some(format!(
            "pdfcer's own clip did not paste (no `{OWN_PASTE}`)."
        )));
    }
    guard.set(&[(sys::CF_DIB, dib(32, 16))])?;
    let Some(newer) = paste_at(ctx, session, pointer, SECOND)? else {
        return Ok(Some(
            "★★★ after another program copied, the paste repeated pdfcer's older clip.".to_owned(),
        ));
    };
    report.note(format!("newer paste {}", show(newer)));
    Ok(lands(newer, SECOND, (24.0, 12.0)).map(|f| format!("the newer copy: {f}")))
}
