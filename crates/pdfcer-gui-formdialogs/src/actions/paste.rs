//! # `pdfcer_gui_formdialogs::actions::paste` — putting a copied form field back
//!
//! One verb, `EditSession::paste_field`, and the reason it is a module of its
//! own is R2: `super`'s file hit the 1,500-line ceiling the moment this arrived,
//! and this is the seam — a paste is *authoring from a source*, which is a
//! different subject from `super::author`'s *authoring from choices*.
//!
//! ## Why the shell does almost nothing here
//!
//! A paste routed through `add_text_field` and its siblings would have to
//! **re-author**: read the source field into a `canvas::formfield::Draft`,
//! mapping the field type, decoding the text strings, translating the flags.
//! `New*Field` is a **spec** — geometry plus a dozen booleans — so such a paste
//! could carry only what the spec can *express*, and these are readable on
//! `forms::Field` and writable nowhere: `/DA`, `/Q`, `/DV`, `/AA`, `/MK`'s
//! colours, `/BS`'s styles beyond solid, the `/Ff` bits no spec names, and the
//! baked `/AP`. `FieldClip` does not express properties; it **carries** them,
//! which is why `copy_field` / `paste_field` is the pair used here.
//!
//! ⇒ What is left here is the three things the *shell* owns and the engine
//! cannot know: which policy the operator's chord meant, what to call a new
//! field, and what to leave selected afterwards.
//!
//! ## Rule 4 — the disclosure is the engine's, verbatim
//!
//! `FieldPasteOutcome::disclosures` reaches the status row through
//! `vector_edit`, like every other verb's. Nothing here paraphrases it: *one
//! fact, one wording*, and the engine's version is the authoritative one because
//! it reports what the operation **did** rather than what the shell intended.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions/paste.md`.

use super::host::{FieldDoc, vector_edit};

/// **Author the form control that came off the clipboard.**
pub fn paste(
    doc: &mut FieldDoc<'_>,
    page: usize,
    rect: pdfcer_model::page_tree::Rect,
    clip: &[u8],
    policy: &pdfcer_forms::formclip::FieldPastePolicy,
) {
    let Some(clip) = read_clip(doc, page, clip) else {
        return;
    };

    // The name to select afterwards, taken BEFORE the move into the closure.
    let wanted = name_to_select(policy);
    // NOTHING HERE READS `outcome.merged`, AND THAT IS DELIBERATE.
    //
    // `FieldPasteOutcome::merged` does **not** mean what
    // `FieldAuthorOutcome::merged` means, and on the two cases this shell has,
    // the two are INVERTED:
    //
    // | type | `merged` means |
    // |---|---|
    // | `FieldAuthorOutcome` (`add_*_field`) | this widget joined an EXISTING field |
    // | `FieldPasteOutcome` (`paste_field`)  | the field is in Shape A — one dict that is both field and widget (12.5.6.19) |
    //
    // Measured on the release binary:
    //
    //     Ctrl+V       (a NEW independent field)    -> merged=true
    //     Ctrl+Shift+V (another widget of the SAME) -> merged=false
    //
    // Both are correct under their own type's definition. The trap is that a
    // confirmation phrased from `FieldAuthorOutcome::merged` reads correctly
    // until it is pointed at a paste, where it prints exactly the wrong
    // sentence on exactly the wrong chord — and survives review, because the
    // field name is the same.
    //
    // ⇒ The sentence here is the ENGINE's, verbatim, through `disclosures`. The
    // field that says which of the two happened is `created`, not `merged`.
    let before = doc.edit_epoch();
    let widgets = std::cell::Cell::new(0usize);

    vector_edit(doc, "paste-field", page, 1, |session| {
        session
            .forms_mut()
            .paste_field(&clip, page, rect, policy)
            .map(|mut outcome| {
                widgets.set(outcome.widget_ids.len());
                if let Some(state) = &outcome.radio_on_state {
                    trace_radio(&wanted, state, page);
                    let joined = pdfcer_gui_properties::text::radiogroup::joined(&wanted, state);
                    outcome.disclosures.insert(0, joined);
                }
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "paste-field-applied page={page} merged={} created={} widgets={} \
                         actions_dropped={}",
                        outcome.merged,
                        outcome.created,
                        outcome.widget_ids.len(),
                        outcome.dropped_actions
                    )
                });
                outcome.disclosures
            })
    });

    // O53 — leave what was just placed selected. Guarded on the epoch, so a
    // refusal leaves the previous selection alone rather than pointing at a
    // field that was never created.
    if doc.edit_epoch() != before && !wanted.is_empty() {
        let index = widget_index_after_paste(doc, &wanted);
        *doc.selected() = Some(pdfcer_gui_base::opendoc::SelectedField {
            field: wanted,
            widget: index,
            page,
        });
    }
}

/// Decodes a copied field. One that will not read back is traced, recorded as a
/// note, and `None`.
fn read_clip(
    doc: &mut FieldDoc<'_>,
    page: usize,
    clip: &[u8],
) -> Option<pdfcer_forms::formclip::FieldClip> {
    match pdfcer_forms::formclip::FieldClip::from_bytes(clip) {
        Ok(c) => Some(c),
        Err(e) => {
            // A clip this shell wrote itself failing to read back is not an
            // operator error and not a document error — it is a version skew
            // between the writer and the reader, which is exactly what the
            // format's magic and version word exist to catch. Traced and
            // reported, never silent.
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("paste-field-refused page={page} reason=unreadable-clip err={e}")
            });
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch(),
                crate::text::fieldclip::refusal(
                    &pdfcer_gui_base::refusals::fieldclip::Refusal::EngineRefused(e.to_string()),
                ),
            );
            None
        }
    }
}

/// The field name to select once the paste lands; empty for a policy this build
/// does not know.
fn name_to_select(policy: &pdfcer_forms::formclip::FieldPastePolicy) -> String {
    use pdfcer_forms::formclip::FieldPastePolicy;

    match policy {
        FieldPastePolicy::NewField { name, .. } => name.clone(),
        FieldPastePolicy::AdditionalWidget { existing } => existing.clone(),
        // `FieldPastePolicy` is `#[non_exhaustive]`, so a third policy the
        // engine adds later compiles here rather than breaking the build. It
        // reaches this arm with no name to select afterwards, which costs the
        // O53 re-selection and nothing else -- the paste itself still happens.
        // Traced, so a build that started taking this arm says so instead of
        // quietly losing the selection.
        _ => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                "paste-field-unknown-policy reason=engine-added-a-variant".to_owned()
            });
            String::new()
        }
    }
}

/// Another member of a radio group: the engine chose `state`, a free
/// on-state when the copied one was taken.
fn trace_radio(group: &str, state: &str, page: usize) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("radio-paste-applied group={group} export={state} page={page} engine=paste_field")
    });
}

/// Which widget of `fqn` the paste just added — the last one.
fn widget_index_after_paste(doc: &FieldDoc<'_>, fqn: &str) -> usize {
    let view = doc.session().view();
    pdfcer_forms::forms::parse_acroform(&view)
        .and_then(|form| {
            form.fields_named(fqn)
                .next()
                .map(|f| f.widgets.len().saturating_sub(1))
        })
        .unwrap_or(0)
}

/// One field of a several-field paste, decoded before the session is taken:
/// `paste_field`'s operands. Another button of a radio group goes this way
/// too; the engine gives it an on-state no member uses.
struct Step {
    page: usize,
    rect: pdfcer_model::page_tree::Rect,
    clip: pdfcer_forms::formclip::FieldClip,
    policy: pdfcer_forms::formclip::FieldPastePolicy,
}

/// **Paste several copied fields as one undo step**, leaving them selected.
pub fn many(doc: &mut FieldDoc<'_>, items: &[pdfcer_gui_base::fieldaction::FieldPaste]) {
    let Some(page) = items.first().map(|i| i.page) else {
        return;
    };
    let Some((steps, names)) = decode(doc, items) else {
        return;
    };
    let before = doc.edit_epoch();
    let mut report = (0_usize, false);
    let depth = doc.host().funnel.within_undo_depth;
    vector_edit(doc, "paste-fields", page, steps.len(), |session| {
        commit(session, &steps, depth, &mut report)
    });
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "paste-fields-applied pasted={}/{} one_step={}",
            report.0,
            steps.len(),
            report.1
        )
    });
    if doc.edit_epoch() == before {
        return;
    }
    let placed: Vec<pdfcer_gui_base::opendoc::SelectedField> = names
        .into_iter()
        .take(report.0)
        .map(|(field, page)| pdfcer_gui_base::opendoc::SelectedField {
            widget: widget_index_after_paste(doc, &field),
            field,
            page,
        })
        .collect();
    let (selected, set) = doc.selection();
    *selected = set.band(None, placed, pdfcer_gui_base::fieldset::BandMerge::Replace);
}

/// **Paste a set of copied fields onto `page`** with the lower-left of its
/// bounding box at `origin`, as one undo step, leaving them selected.
pub fn set(
    doc: &mut FieldDoc<'_>,
    page: usize,
    origin: (f64, f64),
    bytes: &[u8],
    policy: &pdfcer_forms::formclip::FieldSetPastePolicy,
) {
    let set = match pdfcer_forms::formclip::FieldClipSet::from_bytes(bytes) {
        Ok(s) => s,
        Err(e) => {
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch(),
                crate::text::fieldclip::refusal(
                    &pdfcer_gui_base::refusals::fieldclip::Refusal::EngineRefused(e.to_string()),
                ),
            );
            return;
        }
    };
    let before = doc.edit_epoch();
    let names = std::cell::RefCell::new(Vec::new());
    vector_edit(doc, "paste-fields", page, set.len(), |session| {
        session
            .forms_mut()
            .paste_fields(&set, page, origin, policy)
            .map(|outcome: pdfcer_forms::formclip::FieldSetPasteOutcome| {
                let mut said = vec![pdfcer_gui_forms::text::fieldclip::fields_pasted(
                    outcome.names.len(),
                )];
                said.extend(outcome.disclosures);
                *names.borrow_mut() = outcome.names;
                said
            })
    });
    let names = names.into_inner();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "paste-fields-applied pasted={}/{} one_step=true engine=paste_fields objects={}",
            names.len(),
            set.len(),
            set.object_count()
        )
    });
    if doc.edit_epoch() == before {
        return;
    }
    let placed: Vec<pdfcer_gui_base::opendoc::SelectedField> = names
        .into_iter()
        .map(|field| pdfcer_gui_base::opendoc::SelectedField {
            widget: widget_index_after_paste(doc, &field),
            field,
            page,
        })
        .collect();
    let (selected, set) = doc.selection();
    *selected = set.band(None, placed, pdfcer_gui_base::fieldset::BandMerge::Replace);
}

/// A pasted field's name and page.
type Placed = (String, usize);

/// The steps, and the field each one leaves to select with its page. `None`
/// when a clip cannot be read back, which is said.
fn decode(
    doc: &FieldDoc<'_>,
    items: &[pdfcer_gui_base::fieldaction::FieldPaste],
) -> Option<(Vec<Step>, Vec<Placed>)> {
    use pdfcer_forms::formclip::{FieldClip, FieldPastePolicy};
    let (mut steps, mut names) = (Vec::new(), Vec::new());
    for item in items {
        let name = match item.policy.as_ref() {
            FieldPastePolicy::NewField { name, .. } => name.clone(),
            FieldPastePolicy::AdditionalWidget { existing } => existing.clone(),
            _ => String::new(),
        };
        let clip = match FieldClip::from_bytes(&item.clip) {
            Ok(c) => c,
            Err(e) => {
                pdfcer_gui_base::editdisclosure::record_note(
                    doc.edit_epoch(),
                    crate::text::fieldclip::refusal(
                        &pdfcer_gui_base::refusals::fieldclip::Refusal::EngineRefused(
                            e.to_string(),
                        ),
                    ),
                );
                return None;
            }
        };
        steps.push(Step {
            page: item.page,
            rect: item.rect,
            clip,
            policy: (*item.policy).clone(),
        });
        names.push((name, item.page));
    }
    Some((steps, names))
}

/// Run each step, then fold. `report` is (placed, folded), set even when a
/// verb refuses part-way, since what was placed stays placed.
fn commit(
    session: &mut pdfcer_core::edit::EditSession,
    steps: &[Step],
    within_undo_depth: fn(usize) -> Result<(), pdfcer_edit_error::EditError>,
    report: &mut (usize, bool),
) -> Result<Vec<String>, pdfcer_edit_error::EditError> {
    use pdfcer_forms::formclip::FieldPastePolicy;
    use pdfcer_gui_foundation::foldeach::{OnRefusal, fold_each};
    use pdfcer_session::kind::CommandKind;
    let done = fold_each(
        session,
        steps.iter(),
        CommandKind::PasteFormField,
        OnRefusal::Stop,
        within_undo_depth,
        |session, step| {
            let outcome =
                session
                    .forms_mut()
                    .paste_field(&step.clip, step.page, step.rect, &step.policy)?;
            let mut lines = outcome.disclosures;
            if let (Some(state), FieldPastePolicy::AdditionalWidget { existing }) =
                (&outcome.radio_on_state, &step.policy)
            {
                trace_radio(existing, state, step.page);
                lines.insert(
                    0,
                    pdfcer_gui_properties::text::radiogroup::joined(existing, state),
                );
            }
            Ok(Some(lines))
        },
    )?;
    let (pushed, folded, told, failure) = (
        done.run.pushed,
        done.folded,
        done.run.told,
        done.run.failure,
    );
    if pushed == 0 {
        return failure.map_or(Ok(Vec::new()), Err);
    }
    *report = (pushed, folded);
    let mut said = vec![pdfcer_gui_forms::text::fieldclip::fields_pasted(pushed)];
    said.extend(told);
    if let Some(e) = failure {
        said.push(pdfcer_gui_forms::text::fieldclip::fields_partly_pasted(
            pushed,
            steps.len(),
            &e.to_string(),
        ));
    }
    if !folded {
        said.push(pdfcer_gui_forms::text::fieldclip::fields_pasted_not_one_undo().to_owned());
    }
    Ok(said)
}
