//! # `runlog` — what each turn of a Straighten or Enlarge scans run did
//!
//! Contract: `pdfcer-gui`'s scan interpreter records one [`Logged`] per turn
//! with [`record`] and the run's fold with [`record_fold`], both keyed by run
//! id; [`crate::dialogs::deskew`] reads them with [`outcomes`] and [`folded`]
//! and drops them with [`forget`]. Thread-local: the interpreter and the
//! window both run on the UI thread.

use std::cell::RefCell;

/// What one turn did.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The picture was turned.
    Straightened {
        /// The measured tilt, degrees counter-clockwise.
        degrees: f64,
        /// The engine's confidence, 0 to 1.
        confidence: f64,
        /// The picture's stream before and after, bytes.
        bytes: (usize, usize),
        /// The page also draws text, which did not turn with it.
        had_text: bool,
    },
    /// The picture was enlarged.
    Enlarged {
        /// Its size before and after, in samples.
        from: (u32, u32),
        to: (u32, u32),
        /// Its stream before and after, bytes.
        bytes: (usize, usize),
    },
    /// Measured with confidence, but under the detector's resolution.
    Level { degrees: f64 },
    /// Measured under the run's least confidence.
    Unsure { degrees: f64, confidence: f64 },
    /// Too little ink to measure.
    Unmeasurable,
    /// The page draws no image.
    NoPicture,
    /// Skipped: the page has text and the run said to skip such pages.
    HasText,
    /// Another holder had the session.
    Busy,
    /// Another document was active when the turn arrived.
    Elsewhere,
    /// The engine declined; its sentence, verbatim.
    Refused(String),
}

/// One turn's entry in the log. `page` is 0-based.
#[derive(Debug, Clone, PartialEq)]
pub struct Logged {
    pub page: usize,
    pub outcome: Outcome,
}

/// What a run's `DeskewStep::Finish` found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folded {
    /// Nothing or one page was changed; there was nothing to fold.
    Nothing,
    /// One undo entry now holds the run.
    One,
    /// The run is several undo entries.
    Unfolded,
}

thread_local! {
    static LOG: RefCell<Vec<(u64, Logged)>> = const { RefCell::new(Vec::new()) };
    static FOLDS: RefCell<Vec<(u64, Folded)>> = const { RefCell::new(Vec::new()) };
}

/// Every turn logged under `run`, in order.
pub fn outcomes(run: u64) -> Vec<Logged> {
    LOG.with(|l| {
        l.borrow()
            .iter()
            .filter(|(r, _)| *r == run)
            .map(|(_, e)| e.clone())
            .collect()
    })
}

/// What `run`'s `DeskewStep::Finish` found, once it has run.
pub fn folded(run: u64) -> Option<Folded> {
    FOLDS.with(|f| f.borrow().iter().find(|(r, _)| *r == run).map(|(_, x)| *x))
}

/// Record what `run`'s `DeskewStep::Finish` found.
pub fn record_fold(run: u64, folded: Folded) {
    FOLDS.with(|f| f.borrow_mut().push((run, folded)));
}

/// Drop `run`'s entries.
pub fn forget(run: u64) {
    LOG.with(|l| l.borrow_mut().retain(|(r, _)| *r != run));
    FOLDS.with(|f| f.borrow_mut().retain(|(r, _)| *r != run));
}

/// Record one turn's outcome under `run`.
pub fn record(run: u64, page: usize, outcome: Outcome) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "deskew-page run={run} page={page} outcome={}",
            token(&outcome)
        )
    });
    LOG.with(|l| l.borrow_mut().push((run, Logged { page, outcome })));
}

/// The trace's word for an outcome, with its numbers.
fn token(outcome: &Outcome) -> String {
    // ui-text-exempt: diagnostic trace vocabulary, never displayed
    match outcome {
        Outcome::Straightened {
            degrees,
            confidence,
            bytes,
            had_text,
        } => format!(
            "straightened degrees={degrees:.3} confidence={confidence:.3} old={} new={} had-text={had_text}", // ui-text-exempt: diagnostic trace, never displayed
            bytes.0, bytes.1
        ),
        Outcome::Enlarged { from, to, bytes } => format!(
            "enlarged from={}x{} to={}x{} old={} new={}", // ui-text-exempt: diagnostic trace, never displayed
            from.0, from.1, to.0, to.1, bytes.0, bytes.1
        ),
        Outcome::Level { degrees } => format!("level degrees={degrees:.3}"), // ui-text-exempt: diagnostic trace, never displayed
        Outcome::Unsure {
            degrees,
            confidence,
        } => format!("unsure degrees={degrees:.3} confidence={confidence:.3}"), // ui-text-exempt: diagnostic trace, never displayed
        Outcome::Unmeasurable => "unmeasurable".to_owned(),
        Outcome::NoPicture => "no-picture".to_owned(),
        Outcome::HasText => "has-text".to_owned(),
        Outcome::Busy => "busy".to_owned(),
        Outcome::Elsewhere => "elsewhere".to_owned(),
        Outcome::Refused(_) => "refused".to_owned(),
    }
}
