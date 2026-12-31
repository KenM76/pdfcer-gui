//! # `run` — one turn of File ▸ Straighten scans or Enlarge scans
//!
//! Contract: a [`DeskewStep::Page`] does its [`ScanJob`] to one picture (the
//! page's scan, or a selected image) through the edit funnel, re-rendering
//! that page only. Straighten measures first and turns only a tilt that is
//! trusted and large enough; Enlarge resamples at the run's factor. Every
//! turn records one [`Outcome`] under its run id in
//! [`runlog`], which [`crate::dialog`] reads.
//! [`DeskewStep::Finish`] folds the run's edits into one undo entry.
//!
//! The measurement runs outside the funnel because a measured-but-left page
//! is not an edit: it must not bump the epoch or post a disclosure.
//! `EditSession::detect_image_skew` is `&mut self` and the session is not
//! `Clone`, so a run cannot be measured off the UI thread; pacing it a page per
//! frame is the workaround, reported as engine request G171.

use std::sync::Arc;

use pdfcer_core::deskew::SkewEstimate;
use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_ocr::upscale::Upscale;
use pdfcer_session::kind::CommandKind;

use pdfcer_gui_base::deskewstep::{DeskewStep, ScanJob};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

use crate::runlog::{self, Folded, Outcome, outcomes};

/// The detector's finest search step in `pdfcer_core::deskew`; a smaller
/// angle is inside its resolution.
pub const MIN_DEGREES: f64 = 0.05;

/// Route one turn. A turn for a document other than the active one does
/// nothing: the dialog pauses while its document is off screen, so this is
/// the guard behind that, not the mechanism.
pub fn apply(doc: &mut OpenDoc, funnel: Funnel<EditError>, step: &DeskewStep) {
    match *step {
        DeskewStep::Page {
            run,
            doc: serial,
            page,
            object,
            job,
        } => {
            let outcome = if serial == doc.serial {
                turn(doc, funnel, page, object, job)
            } else {
                Outcome::Elsewhere
            };
            runlog::record(run, page, outcome);
        }
        DeskewStep::Finish { run, doc: serial } => {
            if serial == doc.serial {
                finish(doc, run);
            } else {
                runlog::record_fold(run, Folded::Unfolded);
            }
        }
    }
}

/// Do `job` to one picture.
fn turn(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    object: Option<usize>,
    job: ScanJob,
) -> Outcome {
    match job {
        ScanJob::Straighten {
            skip_text,
            min_confidence_percent,
            encoding,
        } => {
            let least = f64::from(min_confidence_percent) / 100.0;
            page_turn(doc, funnel, page, object, (skip_text, least), encoding)
        }
        ScanJob::Enlarge {
            factor_halves,
            filter,
        } => match Upscale::new(f32::from(factor_halves) / 2.0, filter) {
            Ok(up) => enlarge(doc, funnel, page, object, up),
            Err(e) => Outcome::Refused(e.to_string()),
        },
    }
}

/// Measure, then straighten when the measurement says to.
fn page_turn(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    object: Option<usize>,
    (skip_text, least): (bool, f64),
    encoding: pdfcer_core::edit::DeskewEncoding,
) -> Outcome {
    let had_text = page_has_text(doc, page);
    if had_text && skip_text {
        return Outcome::HasText;
    }
    let (index, estimate) = match measure(doc, page, object) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let degrees = estimate.angle_degrees;
    let confidence = estimate.confidence;
    if confidence < least {
        return Outcome::Unsure {
            degrees,
            confidence,
        };
    }
    if degrees.abs() < MIN_DEGREES {
        return Outcome::Level { degrees };
    }
    let mut done = None;
    let mut refusal = None;
    funnel.run_on_page(doc, "deskew", page, 1, |session| {
        match session
            .deskew_mut()
            .deskew_image_with(page, index, degrees, encoding)
        {
            Ok(d) => {
                let notes = d.notes.clone();
                done = Some(d);
                Ok(notes)
            }
            Err(e) => {
                refusal = Some(e.to_string());
                Err(e)
            }
        }
    });
    match (done, refusal) {
        (Some(d), _) => Outcome::Straightened {
            degrees,
            confidence,
            bytes: (d.old_stream_bytes, d.new_stream_bytes),
            had_text,
        },
        (None, Some(reason)) => Outcome::Refused(reason),
        (None, None) => Outcome::Busy,
    }
}

/// Enlarge the picture by `up`.
fn enlarge(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    object: Option<usize>,
    up: Upscale,
) -> Outcome {
    doc.render_worker.cancel_and_wait();
    let index = match Arc::get_mut(&mut doc.session) {
        Some(session) => match picture(session, page, object) {
            Ok(i) => i,
            Err(outcome) => return outcome,
        },
        None => return Outcome::Busy,
    };
    let mut done = None;
    let mut refusal = None;
    funnel.run_on_page(doc, "upscale", page, 1, |session| {
        match session.deskew_mut().upscale_image(page, index, up) {
            Ok(u) => {
                let notes = u.notes.clone();
                done = Some(u);
                Ok(notes)
            }
            Err(e) => {
                refusal = Some(e.to_string());
                Err(e)
            }
        }
    });
    match (done, refusal) {
        (Some(u), _) => Outcome::Enlarged {
            from: u.old_size,
            to: u.new_size,
            bytes: (u.old_stream_bytes, u.new_stream_bytes),
        },
        (None, Some(reason)) => Outcome::Refused(reason),
        (None, None) => Outcome::Busy,
    }
}

/// The picture a turn works on: `object`, or the page's scan.
fn picture(
    session: &mut EditSession,
    page: usize,
    object: Option<usize>,
) -> Result<usize, Outcome> {
    match object {
        Some(i) => Ok(i),
        None => match session.deskew_mut().page_scan_image(page) {
            Ok(Some(i)) => Ok(i),
            Ok(None) => Err(Outcome::NoPicture),
            Err(e) => Err(Outcome::Refused(e.to_string())),
        },
    }
}

/// The picture to measure and its skew, or the outcome that ends the turn.
fn measure(
    doc: &mut OpenDoc,
    page: usize,
    object: Option<usize>,
) -> Result<(usize, SkewEstimate), Outcome> {
    doc.render_worker.cancel_and_wait();
    let Some(session) = Arc::get_mut(&mut doc.session) else {
        return Err(Outcome::Busy);
    };
    let index = picture(session, page, object)?;
    match session.deskew_mut().detect_image_skew(page, index) {
        Ok(Some(estimate)) => Ok((index, estimate)),
        Ok(None) => Err(Outcome::Unmeasurable),
        Err(e) => Err(Outcome::Refused(e.to_string())),
    }
}

/// Whether `page` draws any extractable text. An extraction failure is not
/// text: a page whose content will not parse is a scan's likeliest shape.
fn page_has_text(doc: &OpenDoc, page: usize) -> bool {
    use pdfcer_gui_base::settings::SettingsExt as _;
    let Some(tree_page) = doc.pages.get(page) else {
        return false;
    };
    let view = doc.session.view();
    pdfcer_text::text_extract::extract_page_view(
        &view,
        tree_page,
        page,
        &doc.settings.extract_options(),
    )
    .is_ok_and(|text| !text.plain_text().trim().is_empty())
}

/// The undo kind an outcome left on the stack, when it changed the page.
fn edit_kind(outcome: &Outcome) -> Option<CommandKind> {
    match outcome {
        Outcome::Straightened { .. } => Some(CommandKind::DeskewImage),
        Outcome::Enlarged { .. } => Some(CommandKind::UpscaleImage),
        _ => None,
    }
}

/// Fold the run's edits into one undo entry, when they are still the
/// newest entries on the stack. `coalesce_last` cannot tell whose commands
/// it folds, so the kinds are read first: an edit the operator made mid-run
/// sits among them and the fold is declined rather than swallowing it.
fn finish(doc: &mut OpenDoc, run: u64) {
    let kinds: Vec<CommandKind> = outcomes(run)
        .iter()
        .filter_map(|e| edit_kind(&e.outcome))
        .collect();
    let corrected = kinds.len();
    let folded = if corrected < 2 {
        Folded::Nothing
    } else {
        doc.render_worker.cancel_and_wait();
        if Arc::get_mut(&mut doc.session).is_some_and(|s| folds(s, corrected, kinds[0])) {
            Folded::One
        } else {
            Folded::Unfolded
        }
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        let word = match folded {
            Folded::Nothing => "nothing",
            Folded::One => "one",
            Folded::Unfolded => "unfolded",
        };
        format!("deskew-finished run={run} corrected={corrected} folded={word}")
    });
    runlog::record_fold(run, folded);
}

/// Fold the newest `n` entries into one, only when every one is `kind`.
fn folds(session: &mut EditSession, n: usize, kind: CommandKind) -> bool {
    session.history().undo_depth() >= n
        && session.revision().undo_kinds().take(n).all(|k| k == kind)
        && session.history_mut().coalesce_last(n, kind)
}
