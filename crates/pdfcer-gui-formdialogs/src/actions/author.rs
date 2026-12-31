//! # `pdfcer_gui_formdialogs::actions::author` — making a form control from the operator's choices
//!
//! One verb. It is the path the **placement dialog** commits through, and
//! its sibling [`super::paste`] is the path a **clipboard** commits through.
//!
//! ## Why those are two paths and not one
//!
//! `paste`'s own header carries the long form; in a sentence: `New*Field` is a
//! **spec** — geometry plus a dozen booleans — so authoring from it can only
//! carry what the spec can *express*, and that is exactly right when the
//! operator has just chosen every value in a dialog. It is exactly wrong when
//! the values came from an existing field, which is why the paste route carries
//! a clip instead.
//!
//! Its own file under **R2**, along that seam.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions/author.md`.

use pdfcer_annot::style::BorderSpec;
use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_forms::verbs::author_spec::{
    ChoiceOption, FieldAuthorOutcome, NewCheckBox, NewChoiceField, NewPushButton, NewRadioButton,
    NewTextField, TooltipChoice,
};
use pdfcer_gui_base::formdraft::Draft;
use pdfcer_gui_prefs::formfieldkind::FormFieldKind as K;
use pdfcer_model::page_tree::Rect;

use super::host::{FieldDoc, vector_edit};

/// What every kind takes from the draft identically.
struct Common {
    page: usize,
    name: String,
    rect: Rect,
    tooltip: TooltipChoice,
    border: BorderSpec,
    chrome: pdfcer_forms::annot_author::WidgetChrome,
}

/// What happened after the field was placed: a refused second verb (said as
/// a note), and whether the push button's two commands folded into one undo.
struct After {
    refused: Option<String>,
    folded: bool,
}

/// **Author one new form control** from the draft the dialog accepted.
///
/// No pre-check of the dotted-name rule: the engine's own refusal is read
/// instead, so the shell carries no copy of a rule that is not its own.
pub fn author(doc: &mut FieldDoc<'_>, page: usize, rect: Rect, draft: &Draft) {
    let placed_name = draft.name.trim().to_owned();
    // Empty means DECLINED, not undecided (see the header).
    let tooltip = if draft.tooltip.trim().is_empty() {
        TooltipChoice::Declined
    } else {
        TooltipChoice::Text(draft.tooltip.trim().to_owned())
    };
    let common = Common {
        page,
        name: placed_name.clone(),
        rect,
        tooltip,
        // A zero width is how PDF spells "no border".
        border: BorderSpec {
            style: draft.border_style,
            width: draft.border_width.max(0.0),
        },
        chrome: pdfcer_forms::annot_author::WidgetChrome::new(draft.background, draft.border_color),
    };
    // The epoch BEFORE: the funnel bumps it only on success, and that is the
    // one signal of success available outside the closure.
    let before = doc.edit_epoch();
    let mut after = After {
        refused: None,
        folded: true,
    };
    let host = doc.host();
    vector_edit(doc, "add-form-field", page, 1, |session| {
        let outcome = place(session, common, draft, &mut after);
        // Recorded inside the closure so this sentence speaks before the
        // funnel's floor (`decline::floor`).
        if let Err(error) = &outcome
            && let Some(declined) = super::correctable(error)
        {
            (host.funnel.decline)(declined);
        }
        outcome.map(|o| super::disclosures(&o, draft.kind))
    });
    if let Some(note) = after.refused {
        pdfcer_gui_base::editdisclosure::record_note(doc.edit_epoch(), note);
    } else if !after.folded {
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch(),
            pdfcer_gui_forms::text::buttonaction::two_undo_entries(&placed_name),
        );
    }
    // Select what was just placed (O53). Widget 0: a field authored here
    // has exactly one.
    if doc.edit_epoch() != before && !placed_name.is_empty() {
        *doc.selected() = Some(pdfcer_gui_base::opendoc::SelectedField {
            field: placed_name,
            widget: 0,
            page,
        });
    }
}

/// The one `add_*` verb `draft.kind` names, then the push button's action.
fn place(
    session: &mut EditSession,
    c: Common,
    draft: &Draft,
    after: &mut After,
) -> Result<FieldAuthorOutcome, EditError> {
    match draft.kind {
        K::Text => text(session, c, draft, after),
        K::CheckBox => {
            let mut spec = NewCheckBox::new(c.page, c.name, c.rect);
            spec.on_state = draft.export_value.clone();
            spec.checked = draft.checked;
            spec.tooltip = c.tooltip;
            spec.read_only = draft.read_only;
            spec.required = draft.required;
            spec.border = c.border;
            spec.chrome = c.chrome;
            spec.style = draft.check_style;
            session.forms_mut().add_check_box(&spec)
        }
        K::Radio => {
            let mut spec = NewRadioButton::new(c.page, c.name, c.rect, draft.export_value.clone());
            spec.selected = draft.checked;
            spec.tooltip = c.tooltip;
            // `no_toggle_to_off` and `radios_in_unison` stay at the engine's
            // defaults: they belong to a GROUP, not to one widget.
            spec.read_only = draft.read_only;
            spec.required = draft.required;
            spec.border = c.border;
            spec.chrome = c.chrome;
            spec.style = draft.radio_style;
            session.forms_mut().add_radio_button(&spec)
        }
        K::Choice => choice(session, c, draft, after),
        K::PushButton => button(session, c, draft, after),
    }
}

fn text(
    session: &mut EditSession,
    c: Common,
    draft: &Draft,
    after: &mut After,
) -> Result<FieldAuthorOutcome, EditError> {
    let fqn = c.name.clone();
    let mut spec = NewTextField::new(c.page, c.name, c.rect);
    spec.value = draft.value.clone();
    spec.max_len = draft.max_len;
    spec.tooltip = c.tooltip;
    spec.multiline = draft.multiline;
    spec.password = draft.password;
    // Gated on `comb_ok`: comb divides the width into `max_len` cells.
    spec.comb = draft.comb && draft.comb_ok();
    spec.read_only = draft.read_only;
    spec.required = draft.required;
    spec.border = c.border;
    spec.chrome = c.chrome;
    styled(draft.text, &fqn, &mut after.refused, |look| {
        spec.appearance = look;
        session.forms_mut().add_text_field(&spec)
    })
}

fn choice(
    session: &mut EditSession,
    c: Common,
    draft: &Draft,
    after: &mut After,
) -> Result<FieldAuthorOutcome, EditError> {
    let fqn = c.name.clone();
    // Export value and display text the same (`ChoiceOption::plain`): the
    // dialog offers no second column.
    let options: Vec<ChoiceOption> = draft
        .options()
        .into_iter()
        .map(ChoiceOption::plain)
        .collect();
    let mut spec = NewChoiceField::new(c.page, c.name, c.rect, options);
    spec.combo = draft.combo;
    spec.editable = draft.editable;
    spec.multi_select = draft.multi_select;
    spec.sort = draft.sort;
    spec.tooltip = c.tooltip;
    spec.read_only = draft.read_only;
    spec.required = draft.required;
    spec.border = c.border;
    spec.chrome = c.chrome;
    styled(draft.text, &fqn, &mut after.refused, |look| {
        spec.appearance = look;
        session.forms_mut().add_choice_field(&spec)
    })
}

/// Place an inert push button, then give it the chosen action as a second
/// command folded into the same undo entry. Nothing is written when the
/// action is `Nothing`.
fn button(
    session: &mut EditSession,
    c: Common,
    draft: &Draft,
    after: &mut After,
) -> Result<FieldAuthorOutcome, EditError> {
    let fqn = c.name.clone();
    let mut spec = NewPushButton::new(c.page, c.name, c.rect, draft.caption.clone());
    spec.tooltip = c.tooltip;
    spec.read_only = draft.read_only;
    spec.border = c.border;
    spec.chrome = c.chrome;
    let placed = session.forms_mut().add_push_button(&spec);
    let (true, Some(deed)) = (placed.is_ok(), draft.action.to_core()) else {
        return placed;
    };
    match session.forms_mut().set_button_action(&fqn, Some(deed)) {
        Ok(change) => {
            let kind = draft.action.kind;
            let replaced = change.replaced.clone();
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "button-action-applied name={fqn} kind={kind:?} replaced={}",
                    replaced.as_deref().unwrap_or("none")
                )
            });
            // Fold now, before anything else can push: two commands, the
            // gesture's label. `false` means only the grouping failed.
            after.folded = session
                .history_mut()
                .coalesce_last(2, pdfcer_session::kind::CommandKind::AddFormField);
        }
        // The button IS placed and the action is not: said, in the engine's
        // words, rather than a button that looks right and does nothing.
        Err(why) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("button-action-refused name={fqn} why={why}")
            });
            after.refused = Some(pdfcer_gui_forms::text::buttonaction::action_refused(
                &fqn,
                &why.to_string(),
            ));
        }
    }
    placed
}

/// Place a text or choice field with `look` as its `/DA`, in one command. A
/// look equal to what the engine writes on its own is not stated, so an
/// untouched Style band authors the bytes it always did.
///
/// A name that joins an existing field cannot carry a look (its widgets share
/// that field's `/DA`), so the engine refuses it; the field is then placed
/// without one and `refused` says why.
fn styled<T>(
    look: pdfcer_gui_prefs::fieldlook::TextLook,
    fqn: &str,
    refused: &mut Option<String>,
    mut place: impl FnMut(
        Option<pdfcer_forms::verbs::author_spec::FieldAppearance>,
    ) -> Result<T, pdfcer_edit_error::EditError>,
) -> Result<T, pdfcer_edit_error::EditError> {
    use pdfcer_edit_error::EditError;
    use pdfcer_forms::verbs::author_spec::FieldAppearance;
    if look == pdfcer_gui_prefs::fieldlook::TextLook::ENGINE {
        return place(None);
    }
    let stated = FieldAppearance::standard(look.font, look.size, look.colour);
    match place(Some(stated)) {
        Err(EditError::FieldAppearanceOnMerge { .. }) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("field-text-look-refused name={fqn} why=joins-existing-field")
            });
            *refused = Some(pdfcer_gui_forms::text::formlook::joins_field_style(fqn));
            place(None)
        }
        Ok(outcome) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("field-text-look-applied name={fqn} size={}", look.size)
            });
            Ok(outcome)
        }
        other => other,
    }
}
