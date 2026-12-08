//! # `app::actions::textstyle` — changing how existing text looks
//!
//! > *"We should also have all the font tools available that Word does."*
//! > — `OPERATOR_REQUESTS.md` **O37**
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/actions/textstyle.md`.

use pdfcer_core::settings::StylePolicy;
use pdfcer_core::text_edit::{
    FormatError, FormatOptions, FormatReport, FormatRequest, StyleLadder, StyleRung, TextRenderMode,
};
use pdfcer_core::vector::VectorEditError;

use crate::app::state::OpenDoc;
use crate::app::status::decline;
use crate::text::status as t;
use crate::text::textedit::ReflowRefusal;

pub use pdfcer_gui_base::editactions::StyleChange;

/// The request for one show operator, addressed **by pin alone**.
fn request(page: usize, pinned: crate::canvas::textedit::pin::Pinned) -> FormatRequest {
    FormatRequest::whole_operator(page, pinned.span).target(pinned.target)
}

/// Restyle every run the selection covers.
pub(super) fn apply(doc: &mut OpenDoc, page: usize, runs: &[usize], change: &StyleChange) {
    if let StyleChange::RunWidth { target, run, width } = *change {
        runwidth::apply(doc, page, target, run, width);
        resweep(doc, page);
        return;
    }
    if *change == StyleChange::FaceFile(None) {
        if let crate::app::files::Picked::Path(path) = crate::app::files::pick_font_file() {
            apply(doc, page, runs, &StyleChange::FaceFile(Some(path)));
        }
        return;
    }
    // The re-sweep runs when the restyle's job closes.
    restyle(doc, page, runs, change);
}

/// **Keep the operator's sweep alive across the edit that just happened** —
/// `OPERATOR_REQUESTS.md` **O198**.
pub(super) fn resweep(doc: &mut OpenDoc, page: usize) {
    let Some(previous) = doc.text_selection.take() else {
        return;
    };
    // The `Ref` into the text cache and the `&mut doc.selection` write
    // cannot overlap, so the whole read is a block that yields a value. This is
    // the short-borrow discipline `app::cache::page_text`'s docs ask for, and
    // holding the `Ref` across the assignment below does not compile — which
    // is the borrow checker enforcing it rather than a convention doing so.
    let renewed = {
        let Some(text) = doc.page_text() else {
            return;
        };
        let Some(page_ref) = doc.pages.get(page) else {
            return;
        };
        let ctx = crate::canvas::textsel::PageContext {
            text: &text,
            page: page_ref,
            index: page,
            epoch: doc.edit_epoch,
        };
        crate::canvas::textsel::reresolve(&ctx, &previous)
    };
    let kept = renewed.is_some();
    doc.text_selection = renewed;
    crate::diag::trace(move || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("text-selection-resweep page={page} kept={kept}")
    });
}

/// The restyle itself: gather the operators, then hand them to a job.
fn restyle(doc: &mut OpenDoc, page: usize, runs: &[usize], change: &StyleChange) {
    // Sampled once, so a setting cannot change halfway through a multi-run
    // restyle and leave two runs decided by two different answers.
    let policy = doc.settings.style_policy;
    let ordered = ordered_runs(doc, runs);
    let total = ordered.len();
    if total == 0 {
        decline::record_text_style(t::TextStyleRefusal::NoRun);
        return;
    }
    // One plan for the whole gesture, covering every run's characters, so
    // the first operator embeds the face and the rest reuse that resource.
    let plan = match change {
        StyleChange::FaceFile(Some(path)) => match donor_plan(doc, &ordered, path) {
            Ok(plan) => Some(plan),
            Err(why) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!("text-style-declined page={page} font-file={path:?} detail={why}")
                });
                decline::record_text_style(t::TextStyleRefusal::FontFileUnusable(why));
                return;
            }
        },
        _ => None,
    };

    // One extraction for the whole gesture, and every operator in one engine
    // call: `super::restylebatch` carries why.
    let (pins, stopped) = crate::canvas::textedit::pin::operators_of_runs(doc, page, &ordered);
    if pins.is_empty() {
        stop(doc, 0, t::TextStyleRefusal::Unpinnable);
        return;
    }
    let requests = requests(doc, (page, &ordered), pins, change, plan.as_ref());
    let gesture = super::restylebatch::Gesture {
        page,
        policy,
        change: change.label(),
        runs: total,
        stopped,
    };
    super::restylebatch::run(doc, &gesture, &requests);
}

/// `runs` without glyphless ones, deduplicated, last first.
fn ordered_runs(doc: &OpenDoc, runs: &[usize]) -> Vec<usize> {
    // Derived-whitespace runs carry no glyphs, so no show operator stands
    // behind them: they are skipped, never treated as an unpinnable run, which
    // stops the gesture. Filtering on `glyphs.is_empty()` rather than on a
    // failed pin keeps the two apart; otherwise the first word space of a swept
    // label ends the restyle.
    let glyphless: std::collections::BTreeSet<usize> =
        doc.page_text()
            .map_or_else(std::collections::BTreeSet::new, |text| {
                text.runs
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.glyphs.is_empty())
                    .map(|(i, _)| i)
                    .collect()
            });
    let mut ordered: Vec<usize> = runs
        .iter()
        .copied()
        .filter(|r| !glyphless.contains(r))
        .collect();
    ordered.sort_unstable();
    ordered.dedup();
    ordered.reverse();

    ordered
}

/// One request per pinned operator: `change`, the gesture's face file, and
/// for Bold and Italic the operator's donor faces for the ladder's rung 3.
fn requests(
    doc: &OpenDoc,
    (page, ordered): (usize, &[usize]),
    pins: Vec<crate::canvas::textedit::pin::Pinned>,
    change: &StyleChange,
    plan: Option<&pdfcer_core::font_embed::FontEmbedPlan>,
) -> Vec<FormatRequest> {
    let donors = if matches!(change, StyleChange::Weight { .. }) {
        donor::plans(doc, &gesture_chars(doc, ordered))
    } else {
        Vec::new()
    };
    pins.into_iter()
        .map(|pin| {
            let req = donors
                .iter()
                .cloned()
                .fold(change.stamp(request(page, pin)), FormatRequest::style_donor);
            match plan {
                Some(plan) => req.embedded_font(plan.clone()),
                None => req,
            }
        })
        .collect()
}

/// **One `format_text` call through the funnel** — the notes it owes the
/// operator, or the engine's refusal, already worded on the bar.
pub(super) fn format_op(
    doc: &mut OpenDoc,
    page: usize,
    policy: StylePolicy,
    req: &FormatRequest,
) -> Result<Vec<String>, FormatError> {
    let mut outcome: Option<FormatError> = None;
    let mut notes: Vec<String> = Vec::new();
    super::apply::vector_edit(doc, "format-text", page, 1, |session| {
        match format_in(session, page, policy, req) {
            Ok(said) => {
                notes.clone_from(&said);
                Ok(said)
            }
            Err(error) => {
                decline::record_text_style(refusal_of(&error));
                outcome = Some(error);
                Err(FormatError::NoOp)
            }
        }
    });
    outcome.map_or(Ok(notes), Err)
}

/// **One `format_text` call on a session already taken** — the notes it owes
/// the operator, or the engine's refusal unrecorded.
///
/// The operator's posture goes straight to the engine: `set_style` walks all
/// four rungs itself, so one call answers what a probe, a pre-check and a
/// commit would ask three times of a page whose answer can change between
/// them. Under `Refuse` the ladder's fourth rung returns
/// `SynthesisRefusedByPosture`.
pub(super) fn format_in(
    session: &mut pdfcer_core::edit::EditSession,
    page: usize,
    policy: StylePolicy,
    req: &FormatRequest,
) -> Result<Vec<String>, FormatError> {
    let options = FormatOptions::default().with_style_policy(policy);
    let report = session.text_mut().format_text(req, &options)?;
    Ok(report_notes(page, policy, report))
}

/// What one applied restyle owes the operator: the ladder's own sentence
/// first, then the engine's disclosures, so what happened to the text comes
/// before how.
pub(super) fn report_notes(page: usize, policy: StylePolicy, report: FormatReport) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if let Some(note) = ladder_note(&report, policy) {
        notes.push(note);
    }
    if let Some(note) = render_mode_note(&report) {
        notes.push(note);
    }
    if let Some(source) = report.strike_source {
        let source = strike_token(source);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("text-strike-source page={page} source={source}")
        });
    }
    notes.extend(report.disclosures);
    notes
}

/// The trace token for where a strikethrough's line came from. The engine
/// words the matching clause in `FormatReport::disclosures`.
const fn strike_token(source: pdfcer_core::text_edit::decoration::StrikeSource) -> &'static str {
    use pdfcer_core::text_edit::decoration::StrikeSource;
    match source {
        StrikeSource::FontTable => "font_table",
        StrikeSource::XHeight => "x_height",
        StrikeSource::QuarterEm => "quarter_em",
        _ => "other",
    }
}

/// The subset of the font at `path` covering every character of `runs` on
/// the current page. `Err` is the reason in the operator's words.
fn donor_plan(
    doc: &OpenDoc,
    runs: &[usize],
    path: &std::path::Path,
) -> Result<pdfcer_core::font_embed::FontEmbedPlan, String> {
    donor::plan(path, &gesture_chars(doc, runs))
}

/// Every character the runs hold, as a plan wants them.
fn gesture_chars(doc: &OpenDoc, runs: &[usize]) -> Vec<char> {
    doc.page_text().map_or_else(Vec::new, |text| {
        donor::chars_of(
            runs.iter()
                .filter_map(|r| text.runs.get(*r))
                .map(|r| r.text.as_str()),
        )
    })
}

/// Re-record the whole gesture's disclosures, on the last step.
pub(super) fn emit_carried(
    doc: &OpenDoc,
    page: usize,
    applied: usize,
    total: usize,
    carried: &[String],
) {
    let mut notes: Vec<String> = carried.to_vec();
    if total > 1 {
        notes.push(t::text_style_multi(applied));
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "text-style-disclosed page={page} n={} notes=\"{}\"",
            notes.len(),
            notes.join(" | ")
        )
    });
    super::disclosure::record_edit_disclosure(Some(super::disclosure::EditDisclosure {
        epoch: doc.edit_epoch,
        notes,
    }));
}

/// Record that the gesture stopped, and how far it got.
pub(super) fn stop(doc: &mut OpenDoc, applied: usize, why: t::TextStyleRefusal) {
    let _ = doc;
    decline::record_text_style(why);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("text-style-declined applied={applied} detail=unpinnable")
    });
}

/// The one sentence the style ladder earns, or `None` to let the engine speak.
///
/// # One sentence per rung, and never two about one outcome
///
/// [`StyleLadder::rung`] is the engine's own account of how it made the text
/// bold, and it is a closed question with one answer — so this is a **mapping,
/// not an accumulation**. Pushing a sentence per branch taken is how one
/// `Warn`-posture synthesis produces both *"pdfcer had to fake this"* and *"no
/// real face was available"* about a single event.
///
/// The `Warn` and default synthetic sentences are therefore **mutually
/// exclusive**, not additive. `Warn` means the operator asked to be told
/// prominently; they are told once, in the catalog's `Warn` words. Adding the
/// ordinary sentence underneath would be the same fact twice, and a disclosure
/// repeated is a disclosure skipped.
///
/// # What returns `None`, and why silence is the right answer there
///
/// `None` is not "nothing happened" — [`FormatReport::disclosures`] is appended
/// immediately after this in every case, and the engine's ladder disclosure is
/// already in it, naming the rung, the bound face and every face passed over.
/// `None` means **this shell has nothing to add that the engine did not say
/// better**, and there are three such cases:
///
/// * **A change that is not a style change.** `style_ladder` is `None` unless
///   `set_style` was set, so size, colour and face fall out here.
/// * **A rung this build does not know.** [`StyleRung`] is `#[non_exhaustive]`
///   and a further rung is possible.
///   An invented sentence for an outcome nobody here has seen is
///   worse than the engine's precise one — it would be untestable, and it would
///   assert something about a mechanism this file has never read. Traced so it
///   is visible to whoever wires it.
/// * **A MIXED outcome** — a real face bound for one axis while the other was
///   synthesised. The engine supports it per axis (an exceed over Acrobat) and
///   it is **unreachable from this shell**, because both controls send exactly
///   one axis: `dispatch::format` sends `{bold: true, italic: false}` and the
///   properties panel sends `{bold: false, italic: true}`. A sentence for a
///   state no gesture can produce is a sentence no test can falsify.
///
/// # Rung 1 is two sentences, keyed on `same_family`
///
/// **Nothing in this function reads `FormatReport::font_change`.** Naming both
/// `/BaseFont`s — *"was set in Calibri and is now set in Times-Bold"* — is
/// entitled and unguessed, and it is weaker prose than the fact the operator
/// needs, which is whether the letterforms changed. Engine invariant `R74`
/// forbids this shell re-deriving `family_stem` to work that out, so
/// [`StyleLadder::same_family`] is the only honest source, and the two
/// sentences are:
///
/// * `Some(true)` — the page carried the bold or italic form of this text's
///   own typeface. The letterforms are unchanged, and the sentence says so,
///   because that is the outcome the operator needs no warning about.
/// * `Some(false)` — the only real face that could show the run belonged to
///   another typeface. The letterforms will look different, not just heavier,
///   and on a plot that is visible where a status line is not.
///
/// `None` means **nothing was bound**, and it must not be flattened into
/// `Some(false)` — the engine says so at the field. On a rung that bound a face
/// it is an engine invariant breaking, so it is **traced, not guessed at**: a
/// third sentence for it would be a sentence about a state the engine says
/// cannot arise here, which is untestable by construction. The same reasoning,
/// and the same shape, as the `no-bound-face` arm below.
///
/// [`StyleLadder::same_family`]: pdfcer_core::text_edit::StyleLadder::same_family
///
/// [`StyleLadder`]: pdfcer_core::text_edit::StyleLadder
/// [`StyleLadder::rung`]: pdfcer_core::text_edit::StyleLadder::rung
/// [`StyleRung`]: pdfcer_core::text_edit::StyleRung
/// [`FormatReport::disclosures`]: pdfcer_core::text_edit::FormatReport::disclosures
fn ladder_note(report: &FormatReport, policy: StylePolicy) -> Option<String> {
    let ladder: &StyleLadder = report.style_ladder.as_ref()?;
    off::trace(ladder);
    if !ladder.removed.is_none() && ladder.requested.is_none() {
        return off::note(ladder);
    }
    let bold = ladder.requested.bold();
    let italic = ladder.requested.italic();

    // A real rung that left one axis synthetic — unreachable from this shell.
    // Traced rather than guessed at; see the doc comment.
    let mixed = !ladder.synthesised.is_none() && !matches!(ladder.rung, StyleRung::Synthetic);

    match ladder.rung {
        _ if mixed => {
            trace_rung(ladder, "mixed");
            None
        }
        StyleRung::AlreadyStyled => Some(t::text_style_already_that_way(bold, italic)),
        StyleRung::RealFaceOnPage => match (ladder.bound.as_deref(), ladder.same_family) {
            (Some(to), Some(true)) => Some(t::text_style_used_sibling_face(bold, italic, to)),
            (Some(to), Some(false)) => Some(t::text_style_used_other_family(bold, italic, to)),
            // A rung that bound a face and reports no family verdict would be
            // an engine invariant breaking — `same_family` is `None` only when
            // `bound` is. Traced rather than asserted: a shell that panics on
            // the other side's invariant takes the operator's document down
            // over a sentence it could simply not have said.
            _ => {
                trace_rung(ladder, "no-family-verdict");
                None
            }
        },
        StyleRung::StandardFourteenSibling => match ladder.bound.as_deref() {
            Some(to) => Some(t::text_style_used_standard_face(bold, italic, to)),
            None => {
                trace_rung(ladder, "no-bound-face");
                None
            }
        },
        StyleRung::SuppliedFaceEmbedded => match ladder.bound.as_deref() {
            Some(to) => Some(t::text_style_used_supplied_face(bold, italic, to)),
            None => {
                trace_rung(ladder, "no-bound-face");
                None
            }
        },
        // Mutually exclusive with the `Warn` sentence, never both. See above.
        StyleRung::Synthetic => Some(if policy == StylePolicy::Warn {
            t::text_style_faked_warning().to_owned()
        } else {
            t::text_style_faked(bold, italic)
        }),
        _ => {
            trace_rung(ladder, "unknown-rung");
            None
        }
    }
}

/// Trace a ladder outcome this build has no sentence for.
fn trace_rung(ladder: &StyleLadder, why: &'static str) {
    let rung = ladder.rung.to_string();
    let bound = ladder.bound.as_deref().unwrap_or("-").to_owned();
    let requested = ladder.requested.axes();
    let synthesised = ladder.synthesised.axes();
    // Spelled by hand, **not** `{:?}` over the `Option<bool>`. A machine-read
    // field rendered through `Debug` is a standing defect: a driven check
    // keying on `family=false` matches `family=Some(false)` and `family=None`
    // alike once somebody widens the pattern, and then reports the opposite of
    // the truth while quoting the truth.
    let family = match ladder.same_family {
        Some(true) => "same",
        Some(false) => "other",
        None => "none-bound",
    };
    let passed = ladder.passed_over.len();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "text-style-ladder-unhandled why={why} rung={rung} bound={bound} requested={requested} synthesised={synthesised} family={family} passed={passed}"
        )
    });
}

/// Which operator-facing sentence a refusal earns.
///
/// The engine's own `Display` prose is deliberately **not** the sentence.
/// `check-ui-strings.sh` exclusion 3 says in as many words that an error type's
/// prose is not permission to route UI text through it; the prose goes to the
/// trace, where whoever is debugging wants it, and the catalog says the same
/// thing in the operator's terms with the remedy first.
///
/// Four named cases and a catch-all, chosen because they are the ones an
/// operator can *do something about*. Everything else — encryption, a no-op
/// request, a page index — is either impossible from this surface or is not
/// improved by being subdivided.
///
/// # The wildcard is the hazard, and every named arm here is hand-added
///
/// `FormatError` is `#[non_exhaustive]` and this `match` ends in `_`, so the
/// compiler cannot tell anyone that a new variant arrived — it lands in
/// `Other`, gets the generic sentence, and nothing anywhere goes red:
///
/// > *"any `match` of yours ending in `_` just gained a variant it will not
/// > distinguish, and the one it will not distinguish is the one you care
/// > about."*
///
/// [`FormatError::SynthesisRefusedByPosture`] is the case that proves it, and
/// the single most important refusal this surface can produce: it fires
/// **only** when the operator explicitly chose `StylePolicy::Refuse` and pdfcer
/// then walked every real rung and found nothing. Left to the wildcard, an
/// operator who ticked *"never fake it"* would press Bold, have their setting
/// honoured exactly as asked, and be told *"pdfcer could not change that text"*
/// — which reads as a malfunction rather than as their own instruction being
/// obeyed.
///
/// [`FormatError::SynthesisRefusedByPosture`]: pdfcer_core::text_edit::FormatError::SynthesisRefusedByPosture
pub(super) fn refusal_of(error: &FormatError) -> t::TextStyleRefusal {
    match error {
        FormatError::TargetFontMissing(_) => t::TextStyleRefusal::FaceNotOnPage,
        FormatError::ShearUnsupported(_) => t::TextStyleRefusal::ItalicWouldMove,
        // The **only** arm that carries a payload out of the engine's error,
        // because it is the only refusal here an operator can act on without
        // guessing. `Refusal::remedy_faces` is the faces that *would* show
        // this run — the same list the engine's own message names in prose,
        // structured. Cloned rather than borrowed because the sentence
        // outlives the error: it is recorded in the decline slot and read by
        // the bar on later frames.
        //
        // ⚠ Do not reconstruct that list by splitting `Refusal::message` on a
        // clause, and do not substitute the public helper that looks like the
        // answer — the engine measured it as **wrong** on the very fixture
        // this refusal exists for. A structured field is the only source.
        FormatError::CoverageFailure(refusal) => {
            t::TextStyleRefusal::FaceLacksCharacters(refusal.remedy_faces.clone())
        }
        // The operator's own setting, reported back as their setting. This
        // variant carries `style`, `run_font`, `passed` and `flag`; none of them
        // reaches the sentence, because the remedy is *"turn the setting off"*
        // and naming the face pdfcer refused to fake would invite the operator
        // to go looking for a face that does not exist. The full detail is in
        // the `text-style-declined detail=` trace, where debugging wants it.
        FormatError::SynthesisRefusedByPosture { .. } => t::TextStyleRefusal::FakingDeclined,
        FormatError::NoFaceWithoutStyle { style, .. } => t::TextStyleRefusal::NoPlainFace(style),
        FormatError::InvalidRenderMode { .. } => t::TextStyleRefusal::RenderModeInvalid,
        FormatError::ConflictingRenderMode => t::TextStyleRefusal::RenderModeWithFakeBold,
        FormatError::BadTargetWidth(_) => t::TextStyleRefusal::WidthNotPositive,
        FormatError::NoAdvanceWidth { .. } => t::TextStyleRefusal::WidthNoMetrics,
        FormatError::WidthFitKerned => t::TextStyleRefusal::WidthKerned,
        FormatError::NoMatch(_) | FormatError::FormLeafOutOfRange { .. } => {
            t::TextStyleRefusal::SpanNotFound
        }
        FormatError::DecorationOnInvisibleText { .. } => t::TextStyleRefusal::DecorationInvisible,
        FormatError::OpacityUnrestorable => t::TextStyleRefusal::OpacityUnreadable,
        FormatError::WordSpacingComposite { .. } => t::TextStyleRefusal::WordSpacingComposite,
        FormatError::BadHorizScale(_) => t::TextStyleRefusal::ScaleNotPositive,
        FormatError::TextRun(VectorEditError::TextRunHasNoWidth { .. }) => {
            t::TextStyleRefusal::WidthNoBaseline
        }
        _ => t::TextStyleRefusal::Other,
    }
}

/// **Which sentence the engine's reflow refusal earns.**
pub(super) fn reflow_refusal(error: &pdfcer_core::text_edit::ReflowApplyError) -> ReflowRefusal {
    use pdfcer_core::text_edit::ReflowApplyError as E;
    use pdfcer_core::text_edit::ReflowDecline as D;
    match error {
        // Named by **trigger**, not by variant, and the distinction is the
        // whole safety of this arm. `ReflowApplyError::Refused` is documented
        // as "the font-on-edit gate refused, by name (composite/CJK,
        // R-INV-4)" and `reflow_apply::refuse_if_composite` is its only
        // constructor today — but the payload is a general `encoding::Refusal`
        // carrying any of eight `RInvTrigger`s, and a match on the VARIANT
        // would silently start showing a composite-font sentence the first time
        // the engine refuses a reflow for some other encoding reason.
        //
        // So the guard reads the engine's own discriminant, and anything else
        // falls through to the funnel below and earns the honest general
        // sentence. This costs one comparison and removes an entire class of
        // "the sentence used to be true" defect. It is worth the arm because
        // the case is common: a drawing that sets its body text in a CIDFont
        // refuses every reflow, and `EngineDeclined`'s *"something about how
        // this page was drawn"* tells the operator nothing they can act on,
        // where *"the paragraph is set in a composite font"* does.
        E::Refused(refusal)
            if refusal.trigger == pdfcer_core::text_edit::RInvTrigger::Composite =>
        {
            ReflowRefusal::FontIsComposite
        }
        // **No wildcard.** See the header: a wildcard here swallows any
        // refusal the engine carves out of a broader one, on the day it ships.
        other => match other.decline() {
            // ⚠ Unreachable at engine `025d703d`, and mandatory anyway.
            // `ReflowDecline` is exhaustive on purpose, so this arm has
            // to exist; but `ReflowApplyError::PageEditedThisSession` is
            // the decline's sole source and the engine has no code that
            // constructs it, so nothing an operator does reaches this
            // line. Retained rather than `unreachable!()` — a panic here
            // would turn a future engine reinstating the guard into a
            // crash instead of a correct sentence, which is the wrong
            // direction for a refusal path.
            //
            // The chain is two links and **both** are watched, because a
            // marker on the error alone would miss an engine that gave
            // this decline a second, different producer:
            //
            // UNREACHABLE-FROM: pdfcer_core::text_edit::ReflowDecline::RetryAfterSaveAndReopen @ 025d703d
            //
            // (the other half sits on `ReflowRefusal::PageAlreadyEdited`'s
            // own definition, and names the error rather than the decline).
            D::RetryAfterSaveAndReopen => ReflowRefusal::PageAlreadyEdited,
            D::NotFound => ReflowRefusal::CannotTrace,
            D::NotReflowable => ReflowRefusal::EngineDeclined,
            D::StructureForbids => ReflowRefusal::Other,
        },
    }
}

/// The shell's sentence when a restyle left the text invisible (`Tr` 3 or 7).
///
/// Off-canvas only: an invisible run has nothing to mark.
fn render_mode_note(report: &FormatReport) -> Option<String> {
    let (_, emitted) = report.render_mode_change?;
    TextRenderMode::try_from(emitted)
        .is_ok_and(TextRenderMode::is_invisible)
        .then(|| t::text_render_mode_invisible().to_owned())
}

mod align;
pub(super) use align::align;
pub(crate) mod donor;
mod off;
pub(crate) use off::rung_token;
mod runwidth;
pub(super) mod span;

#[cfg(test)]
mod tests;

/// **Re-wrap one paragraph to its own box.** `OPERATOR_REQUESTS.md` **O54**.
///
/// **The disclosures are the engine's, passed through verbatim.**
/// `ReflowApplyReport::disclosures` is already a `Vec<String>` written for an
/// operator, and it names the things this shell could not: how many lines the
/// paragraph had before and after, whether justification was applied, whether
/// the block now overflows the page. Re-wording them here would be a second
/// author for one fact — the rule this module's synthesis disclosure already
/// follows, and for the same reason.
///
/// # What reflow does to a multi-stream page
///
/// `reflow_block` re-emits the page's **first** `/Contents` object and its
/// commit sweep empties every other one. That is safe rather than lossy because
/// the plan is read from the **session's** graph and `ContentStream::from_page`
/// concatenates every `/Contents` entry, so a run appended this session is
/// inside the plan's source and is carried through verbatim. The collapse is
/// disclosed by the engine — *"multi-stream page: N additional /Contents
/// stream(s) were collapsed into the first"* — and that sentence reaches the
/// status line unchanged, which is the whole of what the operator is owed
/// about it.
///
/// ⇒ So reflow **accumulates with the other text verbs**, exactly as they
/// accumulate with each other. `super::text`'s header states that as a property
/// of the program and its test re-measures it against the pinned engine, which
/// is the only honest way to assert anything about a branch dependency.
///
/// # Nothing here forecasts a refusal
///
/// Every engine-side refusal is worded **after** the attempt, by
/// [`reflow_refusal`], from the engine's own discriminant. A shell-side
/// pre-flight would be a second implementation of the engine's predicate, in a
/// second crate, over the same `/Contents` list — two predicates over one
/// model, each self-consistent, and no test of either able to see them
/// disagree. The engine owns the question; the shell words the answer.
///
/// ⚠ The refusal a reader will actually meet on a CAD sheet is
/// [`ReflowRefusal::FontIsComposite`]: a paragraph set in a Type 0 / CIDFont is
/// refused by name, which is an engine feature not yet built rather than a
/// guard.
///
/// `alignment` is `None` to keep the paragraph's own alignment (O54) and
/// `Some` to set it (O271).
pub(super) fn reflow(
    doc: &mut OpenDoc,
    page: usize,
    block: usize,
    alignment: Option<pdfcer_core::text_edit::BlockAlignment>,
    width: Option<f64>,
) -> bool {
    let mut applied = false;
    // ⚠ **There is no pre-flight gate here, and adding one is a mistake.**
    //
    // The tempting one refuses reflow whenever the document has been edited, or
    // whenever *this* page carries a second non-empty `/Contents` stream. Both
    // are wrong, for different reasons, and both have to stay refused:
    //
    // * The wide form costs the operator reflow on every page touched this
    //   session, including the ones that were always safe. A guard whose reason
    //   nobody remembers reads as a limitation of the product.
    // * The narrow form is a **second implementation of the engine's own
    //   predicate**, in a second crate, over the same `/Contents` list — two
    //   predicates over one model, each self-consistent, with no test of either
    //   able to see them disagree.
    //
    // A structural test is also the wrong instrument for the question it looks
    // like it answers: a producer that splits page content across streams
    // (SOLIDWORKS does — one drawing's page 0 carries eight) is indistinguishable
    // from a page edited this session, so the predicate fires on the first frame
    // after `File > Open`.
    //
    // ⇒ What stands in its place is **nothing**. The call below routes the
    // engine's refusal through `record_reflow`, so the operator meets a specific
    // sentence rather than a blanket one, and the sentence stays the engine's.
    //
    // **The cropbox is supplied, and supplying it is the whole of the overflow
    // disclosure.**
    //
    // `ReflowRequest::page_cropbox` defaults to `None`, which means *"do not
    // check whether the re-wrapped block runs off the page"* — and a shell that
    // takes that default has silently declined a rule-4 disclosure it was
    // offered for free. Re-wrapping can only ever ADD lines when it narrows a
    // block, and lines are added downward, so *"your paragraph now ends below
    // the bottom of the sheet"* is a real outcome the operator cannot see from
    // a canvas that has scrolled.
    //
    // ⇒ It is the same argument the engine makes for its own disclosures and
    // the same shape as every other one this shell forwards: render normally,
    // report separately. The report arrives in `report.disclosures` and goes to
    // the status line verbatim.
    let request = pdfcer_core::text_edit::ReflowRequest::new()
        .with_alignment_opt(alignment)
        .with_wrap_width_opt(width);
    let request = match doc.pages.get(page) {
        Some(page_ref) => request.with_page_cropbox(page_ref.crop_box),
        // A page index this document does not have. The reflow below will
        // refuse it by name; declining to guess a cropbox is what keeps the
        // refusal ABOUT the missing page rather than about a rectangle this
        // shell invented for it.
        None => request,
    };
    super::apply::vector_edit(doc, "reflow-block", page, 1, |session| {
        session
            .text_mut()
            .reflow_block(page, block, &request)
            // **The engine's own refusal, worded** — O127, defect 3.
            //
            // `funnel::vector_edit`'s error arm traces `detail={error}` and
            // shows `Declined::EditRefused`: *"That change was refused, and the
            // document is unchanged."* Nine words, no cause, no remedy — and
            // reflow has four engine-side causes with four different next
            // steps. An operator told only that something was refused has been
            // given the fact he already had.
            //
            // `inspect_err` rather than a `match` around the funnel, and the
            // ordering is what makes it work: `vector_edit` takes the decline
            // floor *before* running this closure, so the slot is empty when
            // this line writes to it — and `BeforeTheVerb::refused` only fills
            // the slot `if slot.is_none()`, so this specific sentence survives
            // and the generic one stands aside. That mechanism is `floor`'s
            // documented purpose (*"unless the verb already said something
            // better"*); this is the first verb to use it.
            .inspect_err(|error| {
                crate::app::status::decline::record_reflow(reflow_refusal(error));
            })
            .map(|report| {
                applied = true;
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        // `-applied`, per the convention `forms::import_data`
                        // records: the funnel writes its own bare-named line for
                        // the same edit and `.last()` would read that one.
                        "reflow-block-applied page={page} block={block} lines={}->{} \
                         justified={} height_delta={:.2} alignment={alignment:?} width={width:?}",
                        report.lines_before,
                        report.lines_after,
                        report.justified_lines,
                        report.height_delta
                    )
                });
                let mut notes = report.disclosures;
                // A reflow that changed nothing is a correct outcome — the
                // paragraph already fitted — and reads as a failure without a
                // sentence. It leads, because the engine's own notes are
                // always present and would otherwise be all he reads.
                if alignment.is_some() && report.lines_before == 1 {
                    notes.insert(0, crate::text::textedit::align_single_line().to_owned());
                } else if alignment.is_none() && report.lines_before == report.lines_after {
                    notes.insert(0, crate::text::textedit::reflow_unchanged().to_owned());
                }
                notes
            })
    });
    applied
}
