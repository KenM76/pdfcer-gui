//! # `panels::forms::edit` — the things a Forms panel can ask for
//!
//! One enum and one function. The enum is the complete vocabulary of what
//! filling a form means in this build; the function is the only place any of
//! it reaches an [`EditSession`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui/panels/forms/edit.md`.

use std::cell::RefCell;
use std::sync::Arc;

use pdfcer_core::edit::{EditError, EditSession, FillOutcome, XfaSync};

use crate::app::state::OpenDoc;

/// What a fill decided that the document cannot afterwards be asked.
///
/// See this module's header, "The exception". Two facts, both **inferences
/// pdfcer made** rather than instructions the file gave, and both invisible in
/// the saved bytes: an auto-size pdfcer chose, and characters it replaced with
/// `?` because the field's font could not encode them.
///
/// # Why the field name travels with them
///
/// A fill raised from the **canvas** happens where the operator is looking and
/// a fill raised from the **panel** happens in a list of forty rows. In both
/// cases the disclosure is read somewhere other than where the value was
/// typed, so a sentence that said only *"the size was chosen for you"* would
/// leave the operator to guess which field it was about.
///
/// The **value** is deliberately absent, exactly as it is absent from
/// [`FormEdit::label`]: a `/Ff` `Password` field's contents must not travel any
/// further than the box they were typed into.
#[derive(Clone, Debug, PartialEq)]
pub struct FillDisclosure {
    /// The field's fully-qualified name.
    pub field: String,
    /// The revision this describes — [`OpenDoc::edit_epoch`] **after** the
    /// fill. A disclosure whose epoch is not the document's current one
    /// describes an edit that has since been undone or superseded, and must
    /// not be shown.
    pub epoch: u64,
    /// `Some(size)` when the field's `/DA` asked for auto-size and pdfcer
    /// picked this one.
    pub applied_autosize: Option<f64>,
    /// **Which constraint chose that size**, and the reason this field exists
    /// separately from the size itself.
    ///
    /// `AutoFitBound::Height` and `::Width` both mean *it fits*. `::Floor` does
    /// not — the engine's own comment at the branch that returns it reads
    /// *"the one case where the returned size does NOT fit the constraint that
    /// produced it"*, so the text is going to overflow the box.
    ///
    /// ⚠⚠ **A size alone cannot say that**, which is the whole point. `9.6 pt`
    /// looks like an answer whether it fitted or not, and the operator finds
    /// out it did not by looking at the printed sheet. That is exactly the
    /// class rule 4's surviving half is about: an inference the operator
    /// cannot see still owes an off-canvas report.
    ///
    /// `None` on a **multiline** field, and that is the engine being careful
    /// rather than incomplete: multiline keeps the older whole-box route, so
    /// naming a bound there *"would report a constraint that was never
    /// evaluated"*. Treat `None` as *no bound was decided*, never as `Height`.
    pub applied_autosize_bound: Option<pdfcer_core::vartext::AutoFitBound>,
    /// How many characters had no `WinAnsi` code and were replaced with `?`.
    pub unencodable_chars: usize,
    /// The typed value of a password field, which the fill did not store.
    ///
    /// `Some` only when the engine withheld it. Held so the panel can offer to
    /// store it after all; it lives only as long as this disclosure does.
    pub password_withheld: Option<String>,
    /// `Some(limit)` when the value is longer than the field's `/MaxLen`. The
    /// engine stores it in full; a comb field draws only the first `limit`.
    pub exceeds_max_len: Option<i64>,
    /// Why the XFA copy of the value was not written, on a static-XFA hybrid
    /// whose fill wrote only the AcroForm half. `None` when it was written or
    /// the form has no second copy to keep.
    pub xfa_not_written: Option<String>,
    /// The XFA copy's outcome as a trace token: `n/a`, `written`, `no-field`,
    /// `password-withheld`, `state-not-mapped`, `refused` or `other`.
    pub xfa_sync: &'static str,
}

impl FillDisclosure {
    /// Whether there is anything here worth a sentence.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.applied_autosize.is_none()
            && self.unencodable_chars == 0
            && self.password_withheld.is_none()
            && self.exceeds_max_len.is_none()
            && self.xfa_not_written.is_none()
    }
}

thread_local! {
    /// The most recent fill's disclosures, waiting to be read by the panel.
    static LAST_FILL: RefCell<Option<FillDisclosure>> = const { RefCell::new(None) };
}

/// What the last fill disclosed, if it still describes the open document.
#[must_use]
pub fn last_fill_disclosure(epoch: u64) -> Option<FillDisclosure> {
    LAST_FILL.with_borrow(|slot| {
        slot.as_ref()
            .filter(|d| d.epoch == epoch && !d.is_empty())
            .cloned()
    })
}

/// Record a fill's disclosures.
fn record_fill_disclosure(disclosure: Option<FillDisclosure>) {
    LAST_FILL.with_borrow_mut(|slot| *slot = disclosure);
}

/// Plant a disclosure, for tests in other modules that must draw one.
#[cfg(test)]
pub(crate) fn plant_fill_disclosure_for_test(disclosure: FillDisclosure) {
    record_fill_disclosure(Some(disclosure));
}

pub use pdfcer_gui_base::formedit::FormEdit;

/// Apply one [`FormEdit`] to `doc`.
pub fn apply(doc: &mut OpenDoc, edit: &FormEdit) {
    let label = edit.label();

    // 1. Stop the render worker, so `Arc::get_mut` can succeed.
    doc.render_worker.cancel_and_wait();

    // 2. Take the session mutably, or decline.
    let Some(session) = Arc::get_mut(&mut doc.session) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("{label}-refused reason=session-borrowed")
        });
        return;
    };

    match run(session, edit) {
        Ok(Applied {
            commands,
            disclosed,
            redrawn,
        }) => {
            // A verb that changed nothing must not invalidate anything. This
            // is reachable and not defensive: `Recompute` with an empty plan
            // is the obvious case, and bumping the epoch for it would drop
            // the page texture, throw away the canvas's resolved selection
            // and clear the Objects tree's expansion set — all to redraw a
            // document nobody touched.
            if commands == 0 {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!("{label} commands=0 (nothing to do)")
                });
                return;
            }
            // 3. The document changed: every paint-order index and every
            //    cached decomposition describing it is now stale.
            doc.edit_epoch = doc.edit_epoch.wrapping_add(1);
            // **…and the per-page answer beside it** —
            // `OPERATOR_REQUESTS.md` O74, and this is the operator's literal
            // case: *"even just fill out a form … it seems to really slow down
            // clicking a checkbox."*
            //
            // Measured, before it was built: on his own 36-sheet SolidWorks
            // set, twelve visible thumbnails cost **666 ms of UI-thread work
            // after every fill**, because the rail's cache is keyed on the
            // document-wide `edit_epoch` and threw all of them away.
            //
            // `scope_of` is deliberately conservative and returns `None` for
            // every verb it has not established — see its own docs. A field
            // whose widgets straddle sheets is `None`; a `/P`-less widget is
            // `None`; `Reset`, `Flatten`, `RegenerateAppearances` and
            // `Recompute` are all `None`. Getting this wrong shows the operator
            // a picture of content he has already changed, which under rule 4
            // outranks the slowness it fixes.
            match scope_of(doc, edit) {
                Some(page) => doc.page_epochs.bump(page),
                None => doc.page_epochs.bump_all(),
            }
            // 4. Nothing else notices an edit — the render key compares page
            //    index and raster scale, and a fill changes neither. The epoch
            //    bump above is what `app::settle` reads, through
            //    `OpenDoc::page_texture_epoch`.
            //
            let disclosed_size = disclosed.as_ref().and_then(|d| d.applied_autosize);
            let disclosed_bound = disclosed.as_ref().and_then(|d| d.applied_autosize_bound);
            let xfa = disclosed.as_ref().map_or("n/a", |d| d.xfa_sync);
            let withheld = disclosed
                .as_ref()
                .is_some_and(|d| d.password_withheld.is_some());
            let over = disclosed
                .as_ref()
                .and_then(|d| d.exceeds_max_len)
                .map_or_else(|| "none".to_owned(), |n| n.to_string());
            record_fill_disclosure(disclosed.map(|d| FillDisclosure {
                epoch: doc.edit_epoch,
                ..d
            }));
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                //
                //
                // The bound is the whole subject. A build that reported the
                // size and dropped the bound produces an identical `commands=1 epoch=N`
                // line while telling the operator *"pdfcer chose 4.0 pt"* about
                // a field the text is going to overflow. Without this, no
                // driven check has an oracle for the one outcome that matters.
                let bound = disclosed_bound.map_or("none", bound_token);
                let size = disclosed_size.map_or_else(|| "none".to_owned(), |s| format!("{s:.1}"));
                format!(
                    "{label} commands={commands} epoch={} autosize={size} bound={bound} \
                     password_withheld={withheld} over_max_len={over} xfa={xfa} redrawn={}",
                    doc.edit_epoch,
                    if redrawn.is_empty() {
                        "none".to_owned()
                    } else {
                        redrawn.join(" | ")
                    }
                )
            });
            if !redrawn.is_empty() {
                crate::app::actions::record_notes(doc.edit_epoch, redrawn);
            }
        }
        // Traced and the document left alone. Every refusal these verbs can
        // raise is asked about before the control is drawn, so reaching here
        // means a precondition moved between the frame that offered the
        // control and the frame that honoured it — or that one of the two
        // gaps in this module's header has been hit.
        Err(error) => crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("{label}-refused detail={error}")
        }),
    }
}

/// **Which single page this form edit could have changed, if exactly one.**
fn scope_of(doc: &OpenDoc, edit: &FormEdit) -> Option<usize> {
    let field_name = match edit {
        FormEdit::FillText { field, .. }
        | FormEdit::FillRichText { field, .. }
        | FormEdit::ConvertRichTextToPlain { field, .. }
        | FormEdit::FillTextStoringPassword { field, .. }
        | FormEdit::SetButtonState { field, .. }
        | FormEdit::SetChoice { field, .. } => field.as_str(),
        // The four whole-form verbs. Listed rather than wildcarded so a fifth
        // variant added later fails to compile here and has to be ruled on,
        // instead of silently inheriting whichever answer a `_` arm gave.
        FormEdit::Recompute { .. }
        | FormEdit::Reset
        | FormEdit::RegenerateAppearances
        | FormEdit::Flatten => return None,
    };

    // Page object id -> page index, so a widget's `/P` can be resolved to the
    // position the caches are keyed on.
    let index_of = |id: pdfcer_core::object::ObjId| doc.pages.iter().position(|p| p.id == id);

    let view = doc.session.view();
    let form = pdfcer_core::forms::parse_acroform(&view)?;
    let field = form
        .fields
        .iter()
        .find(|f| f.fully_qualified_name == field_name)?;

    // Every widget must name a page, and they must all name the SAME one.
    // A widget with no `/P` is not an error — §12.5.6.19 makes the key
    // optional — it is simply a widget whose page this cannot establish, and
    // an unestablished page is `None`.
    let mut page: Option<usize> = None;
    for widget in &field.widgets {
        let here = index_of(widget.page?)?;
        match page {
            None => page = Some(here),
            Some(seen) if seen == here => {}
            Some(_) => return None,
        }
    }
    page
}

/// What one [`FormEdit`] did: how many undo commands it pushed, and whatever
/// it disclosed that the document cannot afterwards be asked.
#[derive(Debug, PartialEq)]
struct Applied {
    /// How many undo commands were pushed. See [`run`] on why a count.
    commands: usize,
    /// The inferences this fill made, if it made any.
    ///
    /// `None` for every verb that is not a fill. A reset or a regeneration
    /// reports what its redraw chose through `redrawn` instead; the trace's
    /// `autosize=` and `bound=` keys are the fill's alone.
    disclosed: Option<FillDisclosure>,
    /// What a whole-form redraw decided (`redraw_notes`), for the status line.
    redrawn: Vec<String>,
}

impl Applied {
    /// A verb that changed `commands` things and inferred nothing.
    const fn plain(commands: usize) -> Self {
        Self {
            commands,
            disclosed: None,
            redrawn: Vec::new(),
        }
    }

    /// A whole-form redraw that changed `commands` things and decided `layout`.
    fn redrawn(
        commands: usize,
        subject: crate::text::forms::RedrawSubject<'_>,
        layout: &pdfcer_core::edit::LayoutDisclosure,
    ) -> Self {
        Self {
            redrawn: crate::text::forms::redraw_notes(subject, layout),
            ..Self::plain(commands)
        }
    }
}

/// The stable trace token for an [`pdfcer_core::vartext::AutoFitBound`].
const fn bound_token(bound: pdfcer_core::vartext::AutoFitBound) -> &'static str {
    use pdfcer_core::vartext::AutoFitBound as B;
    match bound {
        B::Height => "height",
        B::Width => "width",
        B::Floor => "floor",
        // Mandatory: the enum is `#[non_exhaustive]`. See above.
        _ => "other",
    }
}

/// Build a [`FillDisclosure`] from a fill's outcome.
///
/// `epoch` is filled in by [`apply`], which is the only place that knows the
/// revision the disclosure will be read against — see the comment there.
fn disclosure_of(field: &str, value: &str, out: &FillOutcome) -> FillDisclosure {
    FillDisclosure {
        password_withheld: out.password_value_withheld.then(|| value.to_owned()),
        field: field.to_owned(),
        epoch: 0,
        applied_autosize: out.applied_autosize,
        applied_autosize_bound: out.applied_autosize_bound,
        unencodable_chars: out.unencodable_chars,
        exceeds_max_len: out.exceeds_max_len,
        xfa_not_written: xfa_reason(&out.xfa),
        xfa_sync: xfa_token(&out.xfa),
    }
}

/// A disclosure carrying only what a button or choice fill did to the XFA copy.
fn xfa_only(field: &str, xfa: &XfaSync) -> FillDisclosure {
    FillDisclosure {
        field: field.to_owned(),
        epoch: 0,
        applied_autosize: None,
        applied_autosize_bound: None,
        unencodable_chars: 0,
        password_withheld: None,
        exceeds_max_len: None,
        xfa_not_written: xfa_reason(xfa),
        xfa_sync: xfa_token(xfa),
    }
}

fn xfa_token(xfa: &XfaSync) -> &'static str {
    match xfa {
        XfaSync::NotApplicable => "n/a",
        XfaSync::Written(_) => "written",
        XfaSync::NoTemplateField => "no-field",
        XfaSync::PasswordWithheld => "password-withheld",
        XfaSync::StateNotMapped { .. } => "state-not-mapped",
        XfaSync::Refused(_) => "refused",
        _ => "other",
    }
}

/// The sentence for an XFA copy left unwritten, or `None` when there is
/// nothing to say: written, no second copy, or a withheld password (neither
/// copy holds it, so they agree).
fn xfa_reason(xfa: &XfaSync) -> Option<String> {
    use crate::text::forms as t;
    match xfa {
        XfaSync::NoTemplateField => Some(t::forms_xfa_reason_no_field().to_owned()),
        XfaSync::StateNotMapped { state } => Some(t::forms_xfa_reason_state(state)),
        XfaSync::Refused(why) => Some(why.to_string()),
        // `#[non_exhaustive]`: a reason added later is silence until named here.
        _ => None,
    }
}

/// `text` as the runs `fill_rich_text_field_runs` takes: one unstyled run per
/// line, so each line takes the field's `/DS` and an empty line stays a line.
fn rich_runs_from(text: &str) -> Vec<pdfcer_core::richtext::Run> {
    text.split('\n')
        .enumerate()
        .map(|(paragraph, line)| pdfcer_core::richtext::Run {
            text: line.replace('\r', ""),
            style: pdfcer_core::richtext::Style::default(),
            paragraph,
        })
        .collect()
}

/// The runs `field`'s stored `/RV` holds, parsed without `/DS`, so only the
/// formatting a fill would replace is set. Empty when it has none.
fn rich_runs_of(session: &EditSession, field: &str) -> Vec<pdfcer_core::richtext::Run> {
    let view = session.view();
    pdfcer_core::forms::parse_acroform(&view)
        .and_then(|form| {
            let f = form
                .fields
                .into_iter()
                .find(|f| f.fully_qualified_name == field)?;
            let rv = pdfcer_core::edit::decode_text_string(f.rich_value.as_deref()?).text;
            pdfcer_core::richtext::parse(&rv, None).ok()
        })
        .unwrap_or_default()
}

/// Run `edit` against `session`, returning how many **undo commands** it
/// pushed.
fn run(session: &mut EditSession, edit: &FormEdit) -> Result<Applied, EditError> {
    match edit {
        FormEdit::FillText { field, value } => {
            let out = session.forms_mut().fill_text_field(field, value)?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(disclosure_of(field, value, &out)),
                redrawn: Vec::new(),
            })
        }
        FormEdit::FillRichText { field, value } => {
            let before = rich_runs_of(session, field);
            let out = session.forms_mut().fill_rich_text_field_runs(
                field,
                &rich_runs_from(value),
                pdfcer_core::richtext::FlatText::ParagraphLines,
            )?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(disclosure_of(field, value, &out.fill)),
                redrawn: crate::text::forms::rich_fill_notes(field, &before, &out.notes),
            })
        }
        FormEdit::ConvertRichTextToPlain { field, value } => {
            let out = session
                .forms_mut()
                .fill_text_field_downgrading_rich_text(field, value)?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(disclosure_of(field, value, &out)),
                redrawn: Vec::new(),
            })
        }
        FormEdit::FillTextStoringPassword { field, value } => {
            let out = session
                .forms_mut()
                .fill_text_field_storing_password(field, value)?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(disclosure_of(field, value, &out)),
                redrawn: Vec::new(),
            })
        }
        FormEdit::SetButtonState { field, state } => {
            let out = session.forms_mut().set_button_state(field, state)?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(xfa_only(field, &out.xfa)),
                redrawn: Vec::new(),
            })
        }
        FormEdit::SetChoice { field, values } => {
            // `&[&str]` is what the verb takes; the borrow has to be
            // materialised because a `Vec<String>` cannot coerce to it.
            let refs: Vec<&str> = values.iter().map(String::as_str).collect();
            let out = session.forms_mut().set_choice_value(field, &refs)?;
            Ok(Applied {
                commands: 1,
                disclosed: Some(xfa_only(field, &out.xfa)),
                redrawn: Vec::new(),
            })
        }
        FormEdit::Recompute { changes } => {
            // STOPS AT THE FIRST REFUSAL, and leaves what landed.
            //
            // The alternative — carry on and report the failures at the end —
            // would be worse in the one case that matters. These values are
            // computed from each other: a plan is evaluated in dependency
            // order, so a field that refuses is one whose value the fields
            // after it were computed FROM. Writing those anyway would leave
            // the form internally inconsistent, with totals derived from an
            // operand that was never written.
            //
            // The partial write is not rolled back, because the shell has no
            // transaction spanning several commands (core's undo is per-verb)
            // and inventing one out of N undos would be a second, weaker
            // implementation of the undo stack. The operator's route back is
            // Ctrl+Z, once per field written — which is exactly what
            // `crate::text::forms::recompute_apply_tooltip` tells them.
            //
            // The disclosure carried out of a recompute is the LAST fill's,
            // and that is a deliberate narrowing rather than an oversight: the
            // slot holds one, a plan can write forty, and a panel line naming
            // one of forty fields would be worse than one naming none. What
            // saves it from being a silent loss is that a recompute writes
            // *numbers pdfcer computed* — every one of them ASCII digits, a
            // separator and a sign — so `unencodable_chars` cannot fire, and
            // the only reachable disclosure is an auto-size, which is a
            // property of the field rather than of the value. Whoever gives
            // this a real home should make the slot a `Vec`.
            let mut written = 0usize;
            let mut last = None;
            for (field, value) in changes {
                let out = session.forms_mut().fill_text_field(field, value)?;
                last = Some(disclosure_of(field, value, &out));
                written += 1;
            }
            Ok(Applied {
                commands: written,
                disclosed: last.filter(|d| !d.is_empty()),
                redrawn: Vec::new(),
            })
        }
        FormEdit::Reset => {
            let out = session.forms_mut().reset_form(None)?;
            // `fields_reset` and not 1: a reset on a form that already holds
            // its defaults commits a command that writes nothing, and the
            // caller uses this to decide whether to invalidate the page.
            Ok(Applied::redrawn(
                out.fields_reset,
                crate::text::forms::RedrawSubject::Form,
                &out.layout,
            ))
        }
        FormEdit::RegenerateAppearances => {
            let out = session.regenerate_appearances()?;
            // NOT `out.regenerated`. Clearing `/NeedAppearances` is itself a
            // change to the document even when no field's appearance moved —
            // it is the whole point of the control on a form whose values were
            // already drawn — so a run that regenerated nothing and cleared
            // the flag must still count as having done something.
            // `RegenOutcome` carries the same four facts unbundled.
            let mut layout = pdfcer_core::edit::LayoutDisclosure::default();
            layout.applied_autosize = out.applied_autosize;
            layout.applied_autosize_bound = out.applied_autosize_bound;
            layout.da_colour_unmodelled = out.da_colour_unmodelled;
            layout.unencodable_chars = out.unencodable_chars;
            Ok(Applied::redrawn(
                out.regenerated + usize::from(out.need_appearances_cleared),
                crate::text::forms::RedrawSubject::Form,
                &layout,
            ))
        }
        FormEdit::Flatten => {
            let out = session.forms_mut().flatten_fields(None)?;
            Ok(Applied::plain(out.fields_flattened))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every variant has a distinct trace label.**
    #[test]
    fn every_form_edit_traces_under_its_own_name() {
        let all = [
            FormEdit::FillText {
                field: String::new(),
                value: String::new(),
            },
            FormEdit::FillRichText {
                field: String::new(),
                value: String::new(),
            },
            FormEdit::ConvertRichTextToPlain {
                field: String::new(),
                value: String::new(),
            },
            FormEdit::SetButtonState {
                field: String::new(),
                state: String::new(),
            },
            FormEdit::SetChoice {
                field: String::new(),
                values: Vec::new(),
            },
            FormEdit::Recompute {
                changes: Vec::new(),
            },
            FormEdit::Reset,
            FormEdit::RegenerateAppearances,
            FormEdit::Flatten,
        ];
        let mut seen: Vec<&str> = Vec::new();
        for edit in &all {
            let label = edit.label();
            assert!(
                !label.is_empty() && !seen.contains(&label),
                "{label} is empty or already claimed by another verb"
            );
            seen.push(label);
        }
        assert_eq!(seen.len(), 9, "a variant was added without a label");
    }

    /// **A trace label never carries an operand.**
    #[test]
    fn a_trace_label_cannot_contain_a_typed_value() {
        let secret = "hunter2";
        let edit = FormEdit::FillText {
            field: "Personal.Password".to_owned(),
            value: secret.to_owned(),
        };
        assert!(
            !edit.label().contains(secret) && !edit.label().contains("Personal"),
            "the trace label leaked an operand: {}",
            edit.label()
        );
    }

    /// **An empty recompute plan is a no-op, and reports itself as one.**
    #[test]
    fn an_empty_recompute_plan_changes_nothing() {
        use crate::panels::objects::test_support::engine_fixture;

        let path = engine_fixture("pageops/four-pages.pdf");
        let doc = pdfcer_core::document::Document::load(&path).expect("the fixture loads");
        let mut session = EditSession::new(doc);

        let before = session.undo_depth();
        let applied = run(
            &mut session,
            &FormEdit::Recompute {
                changes: Vec::new(),
            },
        )
        .expect("an empty plan cannot fail");

        assert_eq!(applied.commands, 0, "an empty plan must report no commands");
        assert_eq!(
            applied.disclosed, None,
            "a plan that wrote nothing cannot have inferred anything"
        );
        assert_eq!(
            session.undo_depth(),
            before,
            "an empty plan must not push an undo entry the operator did not \
             earn"
        );
    }

    /// **A form verb on a document with no form refuses rather than panicking.**
    #[test]
    fn a_form_verb_on_a_formless_document_is_an_error_not_a_panic() {
        use crate::panels::objects::test_support::engine_fixture;

        let path = engine_fixture("pageops/four-pages.pdf");
        let doc = pdfcer_core::document::Document::load(&path).expect("the fixture loads");
        let mut session = EditSession::new(doc);
        assert!(
            pdfcer_core::forms::parse_acroform(&session.graph()).is_none(),
            "this fixture must carry no /AcroForm, or the test is vacuous"
        );

        for edit in [
            FormEdit::Flatten,
            FormEdit::RegenerateAppearances,
            FormEdit::Reset,
            FormEdit::SetButtonState {
                field: "Nope".to_owned(),
                state: "Yes".to_owned(),
            },
            FormEdit::FillText {
                field: "Nope".to_owned(),
                value: "x".to_owned(),
            },
        ] {
            let result = run(&mut session, &edit);
            assert!(
                result.is_err(),
                "{:?} succeeded on a document with no form",
                edit.label()
            );
        }
        assert_eq!(
            session.undo_depth(),
            0,
            "a refused verb must leave the undo stack alone"
        );
    }

    /// **A fill carries back exactly the two facts the document cannot be
    /// asked again — and only when there is something to say.**
    #[test]
    fn a_fill_discloses_a_substitution_and_an_ordinary_fill_says_nothing() {
        use crate::panels::objects::test_support::engine_fixture;

        let path = engine_fixture("forms/demo-form.pdf");
        let doc = pdfcer_core::document::Document::load(&path).expect("the fixture loads");
        let mut session = EditSession::new(doc);

        // The first fillable text field, found rather than named — the
        // fixture's fully-qualified names are not the `/TU` labels the panel
        // shows, and a test that hard-coded one would break the day the
        // fixture is regenerated.
        let target = {
            let view = session.view();
            let form = pdfcer_core::forms::parse_acroform(&view).expect("the fixture has a form");
            form.fields
                .iter()
                .find(|f| {
                    f.field_type == Some(pdfcer_core::forms::FieldType::Text)
                        && !f.flags.read_only()
                })
                .map(|f| f.fully_qualified_name.clone())
                .expect("the fixture has a text field")
        };

        // Text every WinAnsi font can carry: nothing was substituted.
        let plain = run(
            &mut session,
            &FormEdit::FillText {
                field: target.clone(),
                value: "Anna".to_owned(),
            },
        )
        .expect("a plain fill succeeds");
        assert_eq!(plain.commands, 1);
        let plain = plain.disclosed.expect("a fill always reports an outcome");
        assert_eq!(
            plain.unencodable_chars, 0,
            "ASCII must not be reported as unencodable"
        );
        assert_eq!(plain.field, target);

        // Text it cannot: two CJK characters with no WinAnsi code, written
        // as `?` and counted.
        let substituted = run(
            &mut session,
            &FormEdit::FillText {
                field: target.clone(),
                value: "\u{5341}\u{4e00}".to_owned(),
            },
        )
        .expect("an unencodable fill still succeeds — it substitutes")
        .disclosed
        .expect("a fill always reports an outcome");
        assert_eq!(
            substituted.unencodable_chars, 2,
            "both characters had to be replaced, and the operator has to be \
             told: the SAVED value is the substituted one, so nothing about \
             the document afterwards says this happened"
        );
        assert!(
            !substituted.is_empty(),
            "a substitution must reach the panel"
        );
        assert_eq!(substituted.field, target);

        // …and a verb that infers nothing carries nothing back.
        let regen = run(&mut session, &FormEdit::RegenerateAppearances)
            .expect("a regeneration succeeds on this form");
        assert_eq!(
            regen.disclosed, None,
            "only a FILL makes an inference on the operator's behalf"
        );
    }

    /// A value longer than the field's `/MaxLen` is stored whole and the
    /// limit carried back; one within it carries nothing.
    #[test]
    fn a_fill_over_the_character_limit_is_disclosed() {
        use crate::panels::objects::test_support::engine_fixture;

        let path = engine_fixture("forms/demo-form.pdf");
        let doc = pdfcer_core::document::Document::load(&path).expect("the fixture loads");
        let mut session = EditSession::new(doc);
        let target = {
            let view = session.view();
            let form = pdfcer_core::forms::parse_acroform(&view).expect("the fixture has a form");
            form.fields
                .iter()
                .find(|f| {
                    f.field_type == Some(pdfcer_core::forms::FieldType::Text)
                        && !f.flags.read_only()
                })
                .map(|f| f.fully_qualified_name.clone())
                .expect("the fixture has a text field")
        };
        session
            .forms_mut()
            .edit_field(
                &target,
                &pdfcer_core::edit::FieldEdit::new().with_max_len(Some(3)),
            )
            .expect("a limit can be set");
        let fill = |session: &mut EditSession, value: &str| {
            run(
                session,
                &FormEdit::FillText {
                    field: target.clone(),
                    value: value.to_owned(),
                },
            )
            .expect("a fill succeeds")
            .disclosed
            .expect("a fill always reports an outcome")
        };
        let within = fill(&mut session, "abc");
        assert_eq!(within.exceeds_max_len, None);
        let over = fill(&mut session, "abcdef");
        assert_eq!(over.exceeds_max_len, Some(3));
        assert!(!over.is_empty(), "the limit must reach the status line");
    }

    /// An XFA copy left unwritten is said with its reason; a written copy,
    /// a form with none, and a withheld password say nothing.
    #[test]
    fn an_unwritten_xfa_copy_is_disclosed_with_its_reason() {
        assert!(xfa_reason(&XfaSync::NotApplicable).is_none());
        assert!(xfa_reason(&XfaSync::PasswordWithheld).is_none());
        let none = xfa_reason(&XfaSync::NoTemplateField).expect("no field is said");
        assert!(none.contains("no field"), "{none}");
        let state = xfa_reason(&XfaSync::StateNotMapped {
            state: "Yes".to_owned(),
        })
        .expect("an unmapped state is said");
        assert!(state.contains("Yes"), "{state}");
        let d = xfa_only("Check", &XfaSync::NoTemplateField);
        assert!(
            !d.is_empty(),
            "a disclosure carrying only the XFA reason must show"
        );
        assert!(xfa_only("Check", &XfaSync::NotApplicable).is_empty());
        assert_eq!(d.xfa_sync, "no-field");
        assert_eq!(xfa_token(&XfaSync::PasswordWithheld), "password-withheld");
    }

    /// **A disclosure is shown only while it describes the revision on
    /// screen.**
    #[test]
    fn a_disclosure_is_hidden_once_the_document_moves_past_it() {
        record_fill_disclosure(Some(FillDisclosure {
            field: "Name".to_owned(),
            epoch: 7,
            applied_autosize: Some(12.0),
            applied_autosize_bound: Some(pdfcer_core::vartext::AutoFitBound::Height),
            unencodable_chars: 0,
            password_withheld: None,
            exceeds_max_len: None,
            xfa_not_written: None,
            xfa_sync: "n/a",
        }));
        assert!(last_fill_disclosure(7).is_some());
        assert!(
            last_fill_disclosure(8).is_none(),
            "a later revision must not show a note about an earlier one"
        );
        assert!(last_fill_disclosure(6).is_none());

        // A fill with nothing to say is never shown, at any epoch.
        record_fill_disclosure(Some(FillDisclosure {
            field: "Name".to_owned(),
            epoch: 7,
            applied_autosize: None,
            applied_autosize_bound: None,
            unencodable_chars: 0,
            password_withheld: None,
            exceeds_max_len: None,
            xfa_not_written: None,
            xfa_sync: "n/a",
        }));
        assert!(
            last_fill_disclosure(7).is_none(),
            "an empty disclosure must draw no sentence"
        );
        record_fill_disclosure(None);
    }

    /// **A typed rich-text fill stays rich text and names the bold it
    /// replaced.**
    #[test]
    fn a_rich_fill_keeps_the_field_rich_and_names_what_it_replaced() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/rich-field.pdf");
        let doc = pdfcer_core::document::Document::load(std::path::Path::new(path))
            .expect("the fixture loads");
        let mut session = EditSession::new(doc);
        let out = run(
            &mut session,
            &FormEdit::FillRichText {
                field: "Note".to_owned(),
                value: "A & B\nsecond".to_owned(),
            },
        )
        .expect("a rich fill succeeds");
        assert_eq!(out.commands, 1);
        assert!(
            out.redrawn.iter().any(|n| n.contains("bold")),
            "{:?}",
            out.redrawn
        );
        let view = session.view();
        let form = pdfcer_core::forms::parse_acroform(&view).expect("a form");
        let f = &form.fields[0];
        assert!(f.is_rich_text(), "the field is still rich text");
        assert_eq!(f.value.display_text(), "A & B\nsecond");
        let runs = rich_runs_of(&session, "Note");
        assert!(
            runs.iter()
                .all(|r| r.style == pdfcer_core::richtext::Style::default()),
            "no run is styled now: {runs:?}"
        );
    }

    /// **Blank lines typed into a rich-text field are in its value as typed**:
    /// leading, inner and trailing.
    #[test]
    fn a_rich_fill_keeps_its_blank_lines() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/rich-field.pdf");
        for typed in ["a\n", "\na", "a\n\nb", "a\nb\n\n"] {
            let doc = pdfcer_core::document::Document::load(std::path::Path::new(path))
                .expect("the fixture loads");
            let mut session = EditSession::new(doc);
            run(
                &mut session,
                &FormEdit::FillRichText {
                    field: "Note".to_owned(),
                    value: typed.to_owned(),
                },
            )
            .expect("a rich fill succeeds");
            let view = session.view();
            let form = pdfcer_core::forms::parse_acroform(&view).expect("a form");
            assert_eq!(
                form.fields[0].value.display_text(),
                typed,
                "typed {typed:?}"
            );
        }
    }
}
