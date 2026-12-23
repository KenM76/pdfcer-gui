//! # `dialogs::ocr_phase` — drawing a run and its outcome
//!
//! The Working and Applied phases of Recognise text: the live progress the
//! operator watches to know the program has not frozen, and the outcome once
//! the words are in the open document.

use egui_shell::theme::Theme;

use crate::ocr::{Enlarged, Job, ProgramRun, Recognised};
use crate::text::ocr as t;

/// The progress line; its content is traced as `ocr-progress`.
const REGION_PROGRESS: &str = "ocr-progress"; // ui-text-exempt: trace region name
/// The Stop control.
const REGION_STOP: &str = "ocr-stop"; // ui-text-exempt: trace region name
/// The Cancel control.
const REGION_CANCEL: &str = "ocr-cancel"; // ui-text-exempt: trace region name

/// Height kept clear below the disclosure list for the close row.
const FOOTER_RESERVE: f32 = 96.0;

/// The least height the disclosure list may be given.
const LIST_FLOOR: f32 = 48.0;

/// Recognition finished and **the words are in the open document**.
///
/// `EditSession::add_ocr_layer` puts the layer into the session as one
/// undoable edit, so this carries the run's counts rather than the words,
/// which the session already holds.
#[derive(Debug)]
pub(super) struct Applied {
    /// How many pages got words.
    written: usize,
    /// How many were visited and produced none.
    skipped: usize,
    /// How many words in total.
    words: usize,
    /// `Some((attempted, of))` when the operator pressed **Stop**: a stopped
    /// run is a success with a caveat, and the caveat must be SAID, or
    /// somebody who ended a 200-page run at page 40 believes it is done.
    stopped_at: Option<(usize, usize)>,
    /// Whether the engine scored its words.
    confidence: bool,
    /// The engine's own sentence about the run, shown verbatim.
    disclosure: Option<String>,
    /// The separate program that read the pages, when one did.
    program: Option<ProgramRun>,
    /// The word lists the run used, in the engine's words.
    word_lists: String,
    /// The enlargement the pages were read through, when one was asked.
    enlarged: Option<Enlarged>,
}

impl Applied {
    /// The outcome of `recognised`, traced as `ocr-recognised`.
    pub(super) fn of(recognised: &Recognised, stopped_at: Option<(usize, usize)>) -> Self {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                //
                // `recognised=` beside the page counts, because a build whose
                // placement dropped every word would otherwise emit an
                // identical line. What was WRITTEN is the edit's own answer
                // (`Action::ApplyOcr`).
                "ocr-recognised pages={} skipped={} recognised={} dpi={:.0} enlarged={}",
                recognised.pages_written,
                recognised.pages_skipped,
                recognised.words_recognised,
                recognised.effective_dpi,
                recognised.enlarged.map_or_else(
                    || "none".to_owned(),
                    |e| format!("{}x{}->{}x{}", e.from.0, e.from.1, e.to.0, e.to.1),
                ),
            )
        });
        Self {
            written: recognised.pages_written,
            skipped: recognised.pages_skipped,
            words: recognised.words_recognised,
            confidence: recognised.confidence,
            disclosure: recognised.disclosure.clone(),
            program: recognised.program.clone(),
            word_lists: recognised.dictionary_note.clone(),
            enlarged: recognised.enlarged,
            stopped_at,
        }
    }
}

/// Draw a run in progress. Returns `(attempted, of, words, chars)` when the
/// progress line was drawn, for the caller to trace on change.
pub(super) fn working(ui: &mut egui::Ui, job: &Job) -> Option<(usize, usize, usize, usize)> {
    // Ask for the next frame explicitly. The worker generates no input event,
    // so an idle egui would hold the first frame — a stopped spinner over
    // `Page 1 of 8`, the frozen program he asked us to rule out. The spinner
    // requests repaints itself, which is the trap: replacing it with a
    // progress bar would silently take the live progress with it.
    ui.ctx().request_repaint();
    ui.horizontal(|ui| {
        // Coloured at the call site: a bare `ui.spinner()` takes
        // `strong_text_color()`, the ink for the accent FILL, which on
        // `window_fill` is invisible in all three presets (A15f).
        ui.add(egui::Spinner::new().color(egui_shell::Theme::of(ui.ctx()).palette.text));
        ui.label(t::working());
    });
    // Drawn only once a page has finished: "Page 0 of 36 — 0 words" says less
    // than the spinner while looking like a stall on the longest wait.
    let tally = job.tally();
    let mut seen = None;
    if tally.attempted > 0 {
        ui.add_space(4.0);
        let said = ui.label(t::working_progress(
            tally.attempted,
            tally.of,
            tally.words,
            tally.chars,
        ));
        crate::diag::ui_rect(REGION_PROGRESS, said.rect);
        seen = Some((tally.attempted, tally.of, tally.words, tally.chars));
    }
    ui.add_space(8.0);
    // STOP FIRST: least-destructive-first, so an operator reaching in a hurry
    // meets the button that keeps their work.
    ui.horizontal(|ui| {
        let stop = ui.button(t::stop_button()).on_hover_text(t::stop_tooltip());
        crate::diag::ui_rect(REGION_STOP, stop.rect);
        if stop.clicked() {
            job.stop();
        }
        let cancel = ui
            .button(t::cancel_button())
            .on_hover_text(t::cancel_tooltip());
        crate::diag::ui_rect(REGION_CANCEL, cancel.rect);
        if cancel.clicked() {
            job.cancel();
        }
    });
    seen
}

/// Draw the outcome, traced as `ocr-applied`.
///
/// The engine's per-page report is not re-rendered: it goes through the
/// edit-disclosure channel with every other edit's, and a second copy here
/// could drift from it.
pub(super) fn applied(ui: &mut egui::Ui, theme: &Theme, run: &Applied) {
    ui.label(t::pages_outcome(run.written, run.skipped));
    // THE CAVEAT, before the reassurance: "it is in your document" directly
    // under "40 of 200 pages" reads as a whole job done.
    if let Some((attempted, of)) = run.stopped_at {
        ui.add_space(6.0);
        ui.label(t::stopped_early(attempted, of));
    }
    ui.add_space(6.0);
    ui.label(t::applied_to_document());
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    // The confidence sentence is about the RECOGNITION, not the edit, so it is
    // drawn here once, above the engine's sentence and the program line.
    let disclosures: Vec<String> = run
        .disclosure
        .iter()
        .cloned()
        .chain(run.program.as_ref().map(program_sentence))
        .chain(std::iter::once(t::word_lists_used(&run.word_lists)))
        .chain(run.enlarged.map(|e| {
            crate::text::ocrupscale::enlarged(
                e.upscale.factor(),
                e.upscale.filter().as_str(),
                e.from,
                e.to,
            )
        }))
        .collect();
    answered(ui, theme, confidence_sentence(run.confidence), &disclosures);
    let ran = run
        .program
        .as_ref()
        .map_or_else(|| "none".to_owned(), |p| p.program.display().to_string());
    let (written, skipped, words, scored) = (run.written, run.skipped, run.words, run.confidence);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "ocr-applied written={written} skipped={skipped} words={words} scored={scored} disclosed={} program={ran}",
            disclosures.len(),
        )
    });
}

/// The disclosure block: the confidence statement, then the engine's lines.
fn answered(ui: &mut egui::Ui, theme: &Theme, confidence: &str, disclosures: &[String]) {
    ui.label(t::what_was_inferred());
    ui.add_space(6.0);
    ui.label(confidence);
    ui.add_space(8.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        // Floored: a window shorter than its header makes the difference
        // negative, and a negative `max_height` silently draws nothing.
        .max_height((ui.available_height() - FOOTER_RESERVE).max(LIST_FLOOR))
        .show(ui, |ui| {
            for line in disclosures {
                ui.label(egui::RichText::new(line).color(theme.palette.text_muted));
                ui.add_space(4.0);
            }
        });
}

/// The sentence naming the separate program a run started.
fn program_sentence(run: &ProgramRun) -> String {
    t::program_ran(
        &run.program.display().to_string(),
        &run.languages,
        run.hashed_files,
    )
}

/// The sentence saying what the engine's scores are, or that it has none.
fn confidence_sentence(scored: bool) -> &'static str {
    if scored {
        t::scored_confidence()
    } else {
        t::no_confidence()
    }
}
