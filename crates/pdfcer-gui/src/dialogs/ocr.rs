//! # `dialogs::ocr` — the Recognise-text transaction
//!
//! One dialog, three states, and a shape that is chosen rather than
//! conventional. It is the surface for `file.ocr`, and it is also the
//! **enforcement point for two rules** that would otherwise have nowhere to
//! live in this build.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/dialogs/ocr.md`.

use std::path::{Path, PathBuf};

use egui_shell::theme::Theme;

use crate::app::state::{OpenDoc, Status};
use crate::ocr::{self, EngineId, Job, ProgramRun, Refusal, Request};
use crate::text::ocr as t;

use super::page_scope::PageScope;

// ---------------------------------------------------------------------------
// Named regions
//
// `crate::diag::ui_rect` publishes where a control actually got drawn, so
// `tools/ui-verify` can aim a real click at it. These names are matched
// LITERALLY by `tools/ui-verify/src/checks/ocr.rs`, so renaming one silently
// un-aims the check that measures it.
//
// Why a dialog needs them at all, when the ribbon's controls get theirs for
// free: `egui_shell::ribbon` declares a rect per band control centrally, and
// nothing does that for a window this crate draws itself. Without these, the
// only way a harness could reach the Recognise button would be to guess a
// fraction of a centred window -- which goes stale the first time a sentence
// in the dialog wraps differently.
// ---------------------------------------------------------------------------

/// The whole window.
const REGION_DIALOG: &str = "ocr-dialog"; // ui-text-exempt: trace region name, never displayed

/// The page-scope group, so a driven check can find it.
const REGION_SCOPE: &str = "ocr-scope"; // ui-text-exempt: trace region name, never displayed

/// The skip-existing-text toggle.
const REGION_SKIP: &str = "ocr-skip"; // ui-text-exempt: trace region name, never displayed

/// The no-engine sentence and the button that opens the manager.
const REGION_NO_ENGINE: &str = "ocr-no-engine"; // ui-text-exempt: trace region name, never displayed
const REGION_OPEN_MANAGER: &str = "ocr-open-manager"; // ui-text-exempt: trace region name, never displayed
/// The command the no-engine button runs.
const MANAGER_COMMAND: &str = "file.ocr_models"; // ui-text-exempt: a command id, never displayed
/// The control that starts recognition.
const REGION_RUN: &str = "ocr-run"; // ui-text-exempt: trace region name, never displayed
/// The live progress line, drawn once a page has finished.
const REGION_PROGRESS: &str = "ocr-progress"; // ui-text-exempt: trace region name
/// The control that finishes the page in hand and keeps everything.
const REGION_STOP: &str = "ocr-stop"; // ui-text-exempt: trace region name
/// The control that abandons the run.
const REGION_CANCEL: &str = "ocr-cancel"; // ui-text-exempt: trace region name
/// Close on the refusal, where there is nothing to run.
const REGION_CLOSE: &str = "ocr-close"; // ui-text-exempt: trace region name

/// Where one Recognise-text transaction has got to.
#[derive(Debug, Default)]
enum Phase {
    /// Nothing has been asked for yet.
    #[default]
    Ready,
    /// A thread is recognising.
    Working(Job),
    /// Recognition finished and **the words are in the open document.**
    ///
    /// `EditSession::add_ocr_layer` puts the layer straight into the session as
    /// one undoable edit, so this phase carries no bytes and there is no
    /// transaction to complete — what is left to report is the outcome.
    ///
    /// It carries the run's counts rather than the words, which have already
    /// been handed to the session by the time this phase is entered.
    Applied {
        /// How many pages got words.
        written: usize,
        /// How many were visited and produced none.
        skipped: usize,
        /// How many words in total.
        words: usize,
        /// `Some((attempted, of))` when the operator pressed **Stop**.
        ///
        /// The whole reason this field exists: a stopped run is a success
        /// with a caveat, and the caveat must be SAID. Without it, somebody who
        /// ended a 200-page recognition at page 40 is left believing the
        /// document is done — and finds out months later, searching for a word
        /// on page 150 that is not in the layer.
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
        enlarged: Option<crate::ocr::Enlarged>,
    },
    /// **The operator pressed Cancel.** Nothing was kept and nothing written.
    ///
    /// Its own phase rather than a `Refused`, because it is not a refusal:
    /// nothing went wrong and there is nothing to diagnose. The sentence it
    /// draws says what was discarded and offers to start again, where a refusal
    /// explains why the run could not happen.
    Cancelled {
        /// Pages attempted before the press, so the sentence can say what was
        /// thrown away rather than only that something was.
        attempted: usize,
    },
    /// Recognition did not happen, for a named reason.
    Refused(Refusal),
}

/// The Recognise-text dialog.
#[derive(Debug)]
pub struct OcrDialog {
    /// The page this transaction is about and the pages it covers, both
    /// captured at open — see [`PageScope`]. A `Save` that read the current
    /// page would label bytes recognised from page 3 as whatever page the
    /// operator had scrolled to.
    scope: PageScope,
    /// Leave alone any page that already draws text. On by default.
    ///
    /// See [`crate::ocr::Refusal::AlreadyHasText`] for the measurement that
    /// makes this the default rather than an option: a second pass over a
    /// recognised page **adds a second invisible layer**, doubling every search
    /// hit and every copy.
    skip_pages_with_text: bool,
    /// The models on offer and the one chosen.
    models: super::ocr_model::ModelPicker,
    /// Word lists and read-by-layout.
    reading: super::ocr_reading::Reading,
    /// Enlarge before reading.
    enlarge: crate::ocrwidgets::upscale::Enlarge,
    /// Searchable image or editable text.
    output: crate::ocrwidgets::output::Output,
    /// The engine token of the run this dialog started, for the preference.
    engine: String,
    /// The model a run just started with; [`Self::show`] stores it and its
    /// engine as the preferences, because only `show` holds them.
    remember: Option<String>,
    /// The `attempted` count the last `ocr-progress` line reported.
    ///
    /// **Why the numbers are traced at all, when the rect already is.**
    ///
    /// `crate::diag::ui_rect(REGION_PROGRESS, …)` says *a label was drawn
    /// there*. That is enough to prove something is on screen and is **not**
    /// enough to prove the thing the operator asked for. His words were *"gives
    /// feedback on what it is doing … so that the user can see that it is doing
    /// something and hasn't frozen"* — the subject of that sentence is the
    /// numbers **moving**. A label reading `Page 1 of 8` for the whole run
    /// declares a perfectly substantial rect on every frame and is exactly the
    /// stall he is afraid of.
    ///
    /// So the driven check needs an oracle for the *content*, and a rect cannot
    /// carry one. This line does: `ocr-progress attempted=… of=… words=…
    /// chars=…`, and a check asserts that two of them differ.
    ///
    /// Traced on **change**: an identical line per frame for twenty seconds
    /// is a haystack, not a diagnostic. `usize::MAX` is the "nothing traced yet"
    /// sentinel rather than `0`, because `attempted == 0` is a real state the
    /// label deliberately does not draw and a `0` sentinel would make the first
    /// genuine `attempted = 0` unreportable if that policy ever changed.
    traced_progress: usize,
    /// The transaction's state.
    phase: Phase,
    /// Set by the Close button, consumed by [`Self::show`].
    ///
    /// The two-step every dialog here uses: a widget drawn from the state
    /// cannot drop the state it is being drawn from, so it records the request
    /// and the caller acts after the closure returns.
    close_requested: bool,
    /// Set by the Manage OCR models button, consumed by [`Self::show`],
    /// which owns the action queue.
    open_manager: bool,
    /// Whether the current model list's refusal has been traced, so the
    /// line is written once per list rather than once per frame.
    traced_refusal: bool,
}

impl OcrDialog {
    /// Build the dialog for the page `doc` is showing.
    #[must_use]
    pub(super) fn open(
        doc: &OpenDoc,
        picked: Vec<usize>,
        prefs: &crate::app::prefs::Prefs,
    ) -> Self {
        let models = super::ocr_model::ModelPicker::open(prefs);
        let engine = models
            .chosen()
            .map(|c| c.engine_token.clone())
            .unwrap_or_default();
        Self {
            // All pages by default, which is what every surveyed OCR tool
            // defaults to; this page only is one click away.
            scope: PageScope::new(doc.view.page_index, picked),
            skip_pages_with_text: true,
            models,
            reading: super::ocr_reading::Reading::default(),
            enlarge: crate::ocrwidgets::upscale::Enlarge::default(),
            output: crate::ocrwidgets::output::Output::default(),
            engine,
            remember: None,
            traced_progress: usize::MAX,
            phase: Phase::Ready,
            close_requested: false,
            open_manager: false,
            traced_refusal: false,
        }
    }

    /// Draw one frame. Returns `false` when the dialog should close.
    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        doc: &OpenDoc,
        actions: &mut Vec<crate::app::actions::Action>,
        prefs: &mut crate::app::prefs::Prefs,
    ) -> bool {
        self.poll_worker(actions);
        // The manager added or removed a model while this window was open.
        if matches!(self.phase, Phase::Ready) && self.models.is_stale() {
            self.models = super::ocr_model::ModelPicker::open(prefs);
            self.traced_refusal = false;
        }

        // ITS OWN OS WINDOW. OCR is the longest-running thing in this program
        // — a job an operator starts and then goes back to work while it runs —
        // and a progress window locked inside the application frame is a window
        // that has to be closed to keep working.
        //
        // The dialog region is published from INSIDE the callback, because
        // there is no `egui::Window` response rect to take it from;
        // `ui.max_rect()` is the same rectangle in the coordinates the harness
        // converts, and `dialogs::host` tags it with this viewport.
        let (frame, ()) = crate::dialogs::host::Host::new(
            "ocr", // ui-text-exempt: a viewport key, never displayed.
            t::title(),
            egui::vec2(560.0, 420.0),
            // A floor, on the print and About dialogs' own reasoning: a
            // resizable window with no minimum can be dragged down to a title
            // bar and a scrollbar, which is a state with no way out but
            // closing.
            egui::vec2(420.0, 260.0),
        )
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_DIALOG, ui.max_rect());
            self.body(ui, doc);
        });
        if std::mem::take(&mut self.open_manager) {
            // ui-text-exempt: diagnostic trace, never displayed.
            crate::diag::trace(|| "ocr-open-manager".to_owned());
            actions.push(crate::app::actions::Action::Command(
                MANAGER_COMMAND.to_owned(),
            ));
        }
        let open = !frame.closed;
        let engine = EngineId::from_key(&self.engine).or(prefs.ocr_engine);
        if let Some(model) = self.remember.take()
            && (prefs.ocr_engine != engine
                || prefs.ocr_models.model.as_deref() != Some(model.as_str()))
        {
            prefs.ocr_engine = engine;
            prefs.ocr_models.model = Some(model.clone());
            let saved = prefs.save().is_ok();
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!(
                    "ocr-engine-remembered engine={} model={model} saved={saved}",
                    self.engine
                )
            });
        }

        open && !std::mem::take(&mut self.close_requested)
    }

    /// Move a finished job into the phase that describes its answer.
    fn poll_worker(&mut self, actions: &mut Vec<crate::app::actions::Action>) {
        let Phase::Working(job) = &mut self.phase else {
            return;
        };
        let Some(outcome) = job.poll() else {
            return;
        };
        // Three endings, and the shell must keep them apart.
        //
        // `Complete` is the run finishing on its own. `Stopped` is the operator
        // asking for what had been done so far, which is a SUCCESS with a
        // caveat that must be said. `Cancelled` is the operator asking for
        // none of it, which touches the document not at all.
        //
        // Collapsing Stopped into Complete would leave somebody who ended a
        // 200-page run at page 40 believing the whole document was recognised;
        // collapsing Cancelled into "nothing was recognised" would tell them
        // the recogniser could not read their scan, which is a different
        // sentence with a different remedy.
        let (outcome, stopped_at) = match *outcome {
            crate::ocr::progress::Outcome::Complete(result) => (result, None),
            crate::ocr::progress::Outcome::Stopped {
                result,
                attempted,
                of,
            } => (result, Some((attempted, of))),
            crate::ocr::progress::Outcome::Cancelled { attempted } => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!("ocr-cancelled attempted={attempted}")
                });
                self.phase = Phase::Cancelled { attempted };
                return;
            }
        };
        self.phase = match outcome {
            Ok(recognised) => {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed.
                        //
                        // `recognised=` beside the page counts, because a
                        // count of pages alone is not an ink trail: a
                        // build whose placement silently dropped every word
                        // would emit an otherwise identical line, and the pair
                        // is what makes the numbers comparable from a trace
                        // alone. What was WRITTEN is reported separately by
                        // the edit itself — see `Action::ApplyOcr` — because
                        // that is now a different subsystem's answer.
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
                let phase = Phase::Applied {
                    written: recognised.pages_written,
                    skipped: recognised.pages_skipped,
                    words: recognised.words_recognised,
                    confidence: recognised.confidence,
                    disclosure: recognised.disclosure.clone(),
                    program: recognised.program.clone(),
                    word_lists: recognised.dictionary_note.clone(),
                    enlarged: recognised.enlarged,
                    // Carried into the outcome so the sentence the operator
                    // reads afterwards can say the run ended early. A partial
                    // layer reported as a whole one is the failure this whole
                    // pair of buttons has to avoid.
                    stopped_at,
                };
                // **The edit is raised here, in the poll, rather than in the
                // window body.**
                //
                // Two reasons, and the second is the one that matters. A dialog
                // scrolled behind another window still polls, so the operator's
                // recognition lands whether or not this window drew — the same
                // argument that put `poll_worker` outside `body` in the first
                // place. And a body that raised an edit would raise it on
                // *every* frame it drew this phase, which is forty undo entries
                // for one recognition.
                actions.push(crate::app::actions::Action::ApplyOcr {
                    pages: recognised.pages,
                    engine: recognised.engine,
                    // Drawn only while Ready, so it is the choice the run
                    // started with.
                    output: self.output.chosen(),
                });
                phase
            }
            Err(refusal) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!("ocr-refused reason={refusal:?}")
                });
                Phase::Refused(refusal)
            }
        };
    }

    /// Everything inside the window.
    fn body(&mut self, ui: &mut egui::Ui, doc: &OpenDoc) {
        let theme = Theme::of(ui.ctx());
        ui.label(t::intro());
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);

        // Filled by the `Working` arm and consumed after the match, rather
        // than traced where it is read.
        //
        // The match borrows `self.phase` immutably for the whole of its body,
        // so nothing inside it may touch `self.traced_progress`. Threading the
        // tally out through a local is the smallest way to keep both — the
        // alternative, destructuring `self` into disjoint fields, would have to
        // account for `self.ready(…)` in the arm above, which needs the whole
        // of `self`.
        let mut progress_seen: Option<(usize, usize, usize, usize)> = None;

        match &self.phase {
            Phase::Ready => self.ready(ui, doc),
            Phase::Working(job) => {
                // **Ask for the next frame explicitly, and do not rely on
                // the spinner to do it.**
                //
                // The worker is on another thread and nothing it does generates
                // an input event. egui is immediate-mode and idle: with no
                // input and no repaint request, this window would draw ONCE at
                // the moment the run started and then hold that frame until the
                // operator moved the mouse over it — a stopped spinner above a
                // progress line reading `Page 1 of 8`, which is a **pixel-exact
                // rendition of the frozen application he asked us to rule out.**
                //
                // It works today without this line, and that is the trap.
                // `egui::Spinner` calls `ui.request_repaint()` itself because
                // it is animated (`egui-0.35.0/src/widgets/spinner.rs:40`). So the
                // whole visibility of this feature currently rests on a
                // side effect of a decorative widget, and anyone replacing the
                // spinner with a progress bar — a completely reasonable change,
                // and one this dialog will plausibly get — would silently take
                // the live progress with it and leave every unit test green.
                //
                // One redundant call per frame during a run costs nothing.
                // Stating the dependency is the point.
                ui.ctx().request_repaint();
                ui.horizontal(|ui| {
                    // **A BARE `ui.spinner()` IS INVISIBLE IN ALL THREE
                    // PRESETS — A15f, which the widened contrast gate catches,
                    // and it is the funniest defect in the tree because this
                    // control exists to prove the program has not frozen.**
                    //
                    // `egui::Spinner` resolves its own colour from
                    // `visuals.strong_text_color()` (egui-0.35
                    // `egui-0.35.0/src/widgets/spinner.rs:44`) and draws it on
                    // `window_fill`. That accessor **is**
                    // `widgets.active.fg_stroke.color` — the ink meant for the
                    // accent FILL — so on a dialog background the luminance gap
                    // measures **Quiet 17.9 / Airy 5.0 / Dark 29.1** against a
                    // readable floor of 90. Airy is white on white to within
                    // five levels.
                    //
                    // Those are the same three numbers as `DEFECTS.md` D2,
                    // because it is the same pair: a plate colour used against
                    // a background nobody paired it with. The fourth
                    // recurrence.
                    //
                    // And `check-strong-text.sh` structurally cannot see it.
                    // That gate greps for a `.strong()` or a colour named at a
                    // call site; **a bare `ui.spinner()` names no colour at
                    // all**. It took a gate that enumerates what a `Style` will
                    // RENDER rather than what a source file SAYS.
                    //
                    // ⇒ Stated at the call site, in the body-text role, because
                    // that is what this is: a spinner beside "Working…" is
                    // content at the same weight as the sentence next to it,
                    // not an emphasis and not a selection. Measured on
                    // `window_fill`: Quiet 204.0 / Airy 217.1 / Dark 183.1.
                    ui.add(
                        egui::Spinner::new().color(egui_shell::Theme::of(ui.ctx()).palette.text),
                    );
                    ui.label(t::working());
                });
                // **WHAT IT IS DOING** — so the operator can see that the
                // program is doing something and has not frozen on a large
                // document.
                //
                // Drawn only once a page has finished. Before that the tally is
                // all zeros, and "Page 0 of 36 — 0 words" beside a spinner says
                // less than the spinner alone while looking like a stall on the
                // very first page, which is the longest wait in the run.
                let tally = job.tally();
                if tally.attempted > 0 {
                    ui.add_space(4.0);
                    let said = ui.label(t::working_progress(
                        tally.attempted,
                        tally.of,
                        tally.words,
                        tally.chars,
                    ));
                    crate::diag::ui_rect(REGION_PROGRESS, said.rect);
                    // The numbers the label is showing, carried out of the
                    // borrow so they can be traced. See `traced_progress`.
                    progress_seen = Some((tally.attempted, tally.of, tally.words, tally.chars));
                }
                ui.add_space(8.0);
                // STOP FIRST, and the order is the argument. It is the
                // non-destructive one, and this project's standing rule for a
                // row of controls is least-destructive-first — the same reading
                // that orders the Format tab's group. An operator reaching in a
                // hurry meets the button that keeps their work.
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
            }
            Phase::Applied {
                written,
                skipped,
                words,
                stopped_at,
                confidence,
                disclosure,
                program,
                word_lists,
                enlarged,
            } => {
                // **What this says now, and what it no longer has to.**
                //
                // Everything about choosing a destination is gone: the words
                // are in the document, `Ctrl+Z` takes them out and `Ctrl+S`
                // writes them. What is left is the outcome and the one
                // disclosure this surface owes.
                //
                // The engine's per-page report is NOT re-rendered here. It
                // goes through `crate::app::actions`' edit-disclosure channel
                // with every other edit's, which is where the operator already
                // looks — a second, differently-worded copy on this window
                // would be two accounts of one run that could drift.
                ui.label(t::pages_outcome(*written, *skipped));
                // THE CAVEAT, before the reassurance.
                //
                // A stopped run is a success and an incomplete one, and the
                // order these two sentences appear in decides which the
                // operator remembers. *"It is in your document"* directly under
                // *"40 of 200 pages"* reads as a whole job done; the other way
                // round it reads as what it is.
                if let Some((attempted, of)) = stopped_at {
                    ui.add_space(6.0);
                    ui.label(t::stopped_early(*attempted, *of));
                }
                ui.add_space(6.0);
                ui.label(t::applied_to_document());
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                // The confidence sentence stays, and stays prominent. It is the
                // one fact a reader who skims must not miss, and it is about
                // the RECOGNITION rather than about the edit — so it does not
                // belong on the disclosure channel with the counts.
                // The list below it is the engine's sentence and the program
                // line; the confidence sentence is drawn once, above them.
                let scored = *confidence;
                let disclosures: Vec<String> = disclosure
                    .iter()
                    .cloned()
                    .chain(program.as_ref().map(program_sentence))
                    .chain(std::iter::once(t::word_lists_used(word_lists)))
                    .chain(enlarged.map(|e| {
                        crate::text::ocrupscale::enlarged(
                            e.upscale.factor(),
                            e.upscale.filter().as_str(),
                            e.from,
                            e.to,
                        )
                    }))
                    .collect();
                Self::answered(ui, &theme, confidence_sentence(scored), &disclosures);
                let ran = program
                    .as_ref()
                    .map_or_else(|| "none".to_owned(), |p| p.program.display().to_string());
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "ocr-applied written={written} skipped={skipped} words={words} scored={scored} disclosed={} program={ran}",
                        disclosures.len(),
                    )
                });
            }
            // Cancelled draws its own sentence rather than a refusal's.
            // Nothing went wrong, so there is nothing to diagnose — the
            // sentence says what was discarded and the ordinary Recognise
            // button below is the way to start again.
            Phase::Cancelled { attempted } => {
                ui.label(t::cancelled(*attempted));
            }
            Phase::Refused(refusal) => {
                ui.label(sentence(refusal));
            }
        }

        // The progress line's CONTENT, traced on change. See
        // [`Self::traced_progress`] for why a rect alone is not an oracle for
        // *"the user can see it is doing something"*.
        if let Some((attempted, of, words, chars)) = progress_seen
            && attempted != self.traced_progress
        {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("ocr-progress attempted={attempted} of={of} words={words} chars={chars}")
            });
            self.traced_progress = attempted;
        }

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(t::close()).clicked() {
                self.close_requested = true;
            }
        });
    }

    /// The pre-run state: one button, and the refusals that can be answered
    /// without running anything.
    fn ready(&mut self, ui: &mut egui::Ui, doc: &OpenDoc) {
        if let Some(refusal) = self.preflight() {
            // Nothing discovered at all is the operator having removed every
            // model, or a build shipped without them: say that, not where
            // the search looked.
            let none = self.models.is_empty() && matches!(refusal, Refusal::ModelsMissing(_));
            let line = ui.label(if none {
                crate::text::ocrmanage::no_engine_installed().to_owned()
            } else {
                sentence(&refusal)
            });
            crate::diag::ui_rect(REGION_NO_ENGINE, line.rect);
            if !std::mem::replace(&mut self.traced_refusal, true) {
                // ui-text-exempt: diagnostic trace, never displayed.
                crate::diag::trace(|| format!("ocr-no-engine none-installed={none}"));
            }
            let manage = ui
                .button(crate::text::ocrmanage::open_manager_button())
                .on_hover_text(crate::text::ocrmanage::open_manager_hover());
            crate::diag::ui_rect(REGION_OPEN_MANAGER, manage.rect);
            if manage.clicked() {
                self.open_manager = true;
            }
            if !self.models.is_empty() {
                self.models.show(ui);
            }
            ui.separator();
            let close = ui.button(t::close());
            crate::diag::ui_rect(REGION_CLOSE, close.rect);
            if close.clicked() {
                self.close_requested = true;
            }
            return;
        }
        self.models.show(ui);
        self.reading
            .show(ui, self.models.chosen().map(|c| &c.model));
        let count = doc.pages.len();
        self.scope_group(ui, count);
        let first = self.scope.pages(count).and_then(|p| p.first().copied());
        self.enlarge.show(
            ui,
            self.models.chosen().map(|c| &c.model),
            first.and_then(|i| crate::ocr::raster_size(&doc.pages[i])),
        );
        self.output.show(ui);
        ui.add_space(10.0);

        // **The button is unavailable when the scope names no page** —
        // greyed, not hidden, because this is R9's *temporarily* unavailable
        // case: the operator is mid-way through typing a range and the control
        // will come back on its own. Hiding it would make the dialog jump under
        // their hands as they type.
        let pages = self.scope.pages(count);
        let chosen = self.models.chosen().is_some();
        let run = ui
            .add_enabled(pages.is_some() && chosen, egui::Button::new(t::run()))
            .on_hover_text(t::run_tooltip())
            .on_disabled_hover_text(if chosen {
                t::scope_range_unresolved()
            } else {
                crate::text::ocrmodels::choose_first()
            });
        crate::diag::ui_rect(REGION_RUN, run.rect);
        if run.clicked() {
            self.start(doc);
        }
    }

    /// **Which pages**, and whether pages that already draw text are left.
    fn scope_group(&mut self, ui: &mut egui::Ui, count: usize) {
        self.scope.show(ui, count, REGION_SCOPE, REGION_SCOPE);
        ui.add_space(8.0);
        let skip = ui
            .checkbox(&mut self.skip_pages_with_text, t::skip_pages_with_text())
            .on_hover_text(t::skip_pages_with_text_tooltip());
        crate::diag::ui_rect(REGION_SKIP, skip.rect);
    }

    /// Everything that can be refused before a thread is spawned.
    ///
    /// There is no unsaved-edits guard: `EditSession::add_ocr_layer` plans
    /// against the session graph, so a recognised copy carries unsaved edits.
    fn preflight(&self) -> Option<Refusal> {
        if self.models.any_runnable() {
            return None;
        }
        // Nothing runnable and no engine linked: the build, not the models.
        Some(if crate::ocr::available().is_empty() {
            Refusal::EngineAbsent
        } else {
            Refusal::ModelsMissing(self.models.roots().to_vec())
        })
    }

    /// Spawn the worker on the chosen model.
    fn start(&mut self, doc: &OpenDoc) {
        let Some(model) = self.models.chosen().map(|c| c.model.clone()) else {
            return;
        };
        let (name, folder) = (model.name.clone(), model.folder.clone());
        self.engine.clone_from(&model.engine);
        let bundled = ocr::exe_dir().map(|d| d.join(ocr::catalog::BUNDLED_DIR));
        let source = if bundled.is_some_and(|b| folder.starts_with(b)) {
            "bundled" // ui-text-exempt: trace token
        } else {
            "extra-folder" // ui-text-exempt: trace token
        };
        let upscale = self.enlarge.upscale(&model);
        let (factor, filter) = crate::ocrwidgets::upscale::trace_tokens(upscale);
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                "ocr-started engine={} page={} models={} source={source} model={name} builtin-lists={} user-words={} by-layout={} upscale={factor} filter={filter} magnify={} output={} codec={}",
                model.engine,
                self.scope.page_index,
                folder.display(),
                self.reading.dictionaries(&model).uses_builtin(),
                self.reading.dictionaries(&model).user_words().len(),
                self.reading.by_layout(&model),
                crate::ocr::magnify(&model).token(),
                self.output.token(),
                self.output.codec_token(),
            )
        });
        self.phase = Phase::Working(Job::spawn(Request {
            session: std::sync::Arc::clone(&doc.session),
            pages: self.scope.pages(doc.pages.len()).unwrap_or_default(),
            skip_pages_with_text: self.skip_pages_with_text,
            // Through the funnel. See `ocr::Request::extract_options`.
            extract_options: {
                use crate::app::settings::SettingsExt as _;
                doc.settings.extract_options()
            },
            policy: self.models.policy(),
            dictionaries: self.reading.dictionaries(&model),
            by_layout: self.reading.by_layout(&model),
            upscale,
            // Through the funnel, then smoothed: see `ocr::raster`.
            render_options: {
                use crate::app::settings::SettingsExt as _;
                crate::ocr::raster_options(doc.settings.render_options(), &model)
            },
            model,
        }));
        self.remember = Some(name);
    }

    /// The disclosure block: the confidence statement, then the engine's own
    /// lines.
    fn answered(ui: &mut egui::Ui, theme: &Theme, confidence: &str, disclosures: &[String]) {
        ui.label(t::what_was_inferred());
        ui.add_space(6.0);
        ui.label(confidence);
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            // The same negative-height trap the About dialog documents: a
            // window shorter than its own header makes `available_height()`
            // minus a reservation go negative, and a negative `max_height` is
            // a scroll area that silently draws nothing rather than an error.
            .max_height((ui.available_height() - FOOTER_RESERVE).max(LIST_FLOOR))
            .show(ui, |ui| {
                for line in disclosures {
                    ui.label(egui::RichText::new(line).color(theme.palette.text_muted));
                    ui.add_space(4.0);
                }
            });
    }
}

/// Height kept clear below the disclosure list for the save and close rows.
const FOOTER_RESERVE: f32 = 96.0;

/// The least height the disclosure list may be given.
const LIST_FLOOR: f32 = 48.0;

/// The sentence naming the separate program a run started.
fn program_sentence(run: &ProgramRun) -> String {
    t::program_ran(
        &run.program.display().to_string(),
        &run.languages,
        run.hashed_files,
    )
}

/// The operator-visible sentence for a refusal.
fn sentence(refusal: &Refusal) -> String {
    match refusal {
        // Unreachable from the dialog, which turns a cancellation into
        // `Phase::Cancelled` before it ever reaches here — and worded anyway,
        // because a `match` arm that cannot be hit today is one line, while a
        // catch-all that swallowed a real refusal would be silent. Named so a
        // future caller that DOES reach it says something true.
        Refusal::Cancelled { attempted } => t::cancelled(*attempted),
        Refusal::EngineAbsent => t::engine_absent().to_owned(),
        // The paths go to the catalog as a LIST, not as a pre-joined string.
        //
        // The separator between them is copy: it is punctuation an operator
        // reads, and `tools/gates/check-ui-strings.sh` caught a `", "` sitting
        // here, correctly. Joining inside `text::ocr::models_missing` puts the
        // whole sentence — wording, punctuation and all — in the one file that
        // is allowed to decide how pdfcer phrases things, which is what rule R1
        // is actually asking for rather than a technicality about where a comma
        // lives.
        Refusal::ModelsMissing(searched) => {
            let paths: Vec<String> = searched.iter().map(|p| p.display().to_string()).collect();
            t::models_missing(&paths)
        }
        Refusal::NothingRecognised => t::nothing_recognised().to_owned(),
        Refusal::AlreadyHasText => t::already_has_text().to_owned(),
        // A page index past the end and a page with no area are both
        // structural impossibilities from a dialog opened on a page the canvas
        // is showing. They are worded through the engine's own channel rather
        // than given catalog entries of their own: inventing operator copy for
        // a state nothing can reach is how a catalog fills with sentences
        // nobody has ever seen.
        Refusal::NoSuchPage(i) => t::failed(&(i + 1).to_string()),
        Refusal::EmptyPage => t::failed(&(0).to_string()),
        Refusal::Engine(reason) => t::failed(reason),
    }
}

/// The name to suggest for the recognised copy.
#[must_use]
pub fn suggested_path(source: &Path) -> PathBuf {
    let stem = source.file_stem().map_or_else(
        || String::from("document"),
        |s| s.to_string_lossy().into_owned(),
    ); // ui-text-exempt: a filename fallback, not operator copy
    let name = format!("{stem}{}.pdf", t::suggested_suffix());
    source
        .parent()
        .map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name))
}

/// The sentence saying what the engine's scores are, or that it has none.
fn confidence_sentence(scored: bool) -> &'static str {
    if scored {
        t::scored_confidence()
    } else {
        t::no_confidence()
    }
}

/// Open the dialog for the document in `status`, if there is one.
pub(super) fn open_for(
    status: &Status,
    picked: Vec<usize>,
    prefs: &crate::app::prefs::Prefs,
) -> Option<OcrDialog> {
    let Status::Open(doc) = status else {
        return None;
    };
    Some(OcrDialog::open(doc, picked, prefs))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The suggested name is never the file that was opened.**
    #[test]
    fn the_suggested_name_is_never_the_source_file() {
        let source = PathBuf::from("D:\\scans\\survey.pdf");
        let suggested = suggested_path(&source);
        assert_ne!(suggested, source);
        assert_eq!(suggested, PathBuf::from("D:\\scans\\survey-recognised.pdf"));
        assert_eq!(
            suggested.parent(),
            source.parent(),
            "the copy should land beside the original, where the operator will look for it"
        );
    }

    /// A capitalised extension still produces a `.pdf`.
    #[test]
    fn the_suggested_name_always_ends_in_pdf() {
        for name in ["scan.PDF", "scan.pdf", "scan"] {
            let suggested = suggested_path(Path::new(name));
            assert!(
                suggested.to_string_lossy().ends_with(".pdf"),
                "{name} suggested {suggested:?}"
            );
        }
    }

    /// A source with no parent directory still yields a usable name.
    #[test]
    fn a_bare_filename_still_produces_a_suggestion() {
        assert_eq!(
            suggested_path(Path::new("scan.pdf")),
            PathBuf::from("scan-recognised.pdf")
        );
    }

    /// **Every refusal produces a different sentence.**
    #[test]
    fn each_named_refusal_says_something_different() {
        let all = [
            Refusal::EngineAbsent,
            Refusal::ModelsMissing(vec![PathBuf::from("C:\\a"), PathBuf::from("C:\\b")]),
            Refusal::NothingRecognised,
            Refusal::Engine("the runtime rejected the model".to_owned()),
        ];
        let mut seen: Vec<String> = Vec::new();
        for refusal in &all {
            let s = sentence(refusal);
            assert!(!s.is_empty(), "{refusal:?} produced no sentence");
            assert!(
                !seen.contains(&s),
                "{refusal:?} repeats a sentence another refusal already uses"
            );
            seen.push(s);
        }
    }

    /// The searched paths survive into the message an operator reads.
    #[test]
    fn a_missing_model_directory_names_every_place_that_was_tried() {
        let s = sentence(&Refusal::ModelsMissing(vec![
            PathBuf::from("C:\\app\\models\\ocrs"),
            PathBuf::from("C:\\users\\x\\models\\ocrs"),
        ]));
        assert!(s.contains("C:\\app\\models\\ocrs"));
        assert!(s.contains("C:\\users\\x\\models\\ocrs"));
    }

    /// A dialog opened with nothing loaded is not built at all.
    #[test]
    fn no_document_means_no_dialog() {
        assert!(
            open_for(
                &Status::Empty,
                Vec::new(),
                &crate::app::prefs::Prefs::default()
            )
            .is_none()
        );
    }

    /// The no-engine button raises the command the ribbon registers.
    #[test]
    fn the_manager_button_raises_a_registered_command() {
        let mut registry = egui_shell::commands::CommandRegistry::new();
        crate::shell::commands::register(&mut registry);
        assert!(
            registry.get(MANAGER_COMMAND).is_some(),
            "`{MANAGER_COMMAND}` is not registered, so the button would do nothing"
        );
    }
}
