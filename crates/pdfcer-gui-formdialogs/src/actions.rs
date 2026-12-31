//! # `actions` — everything done to a form FIELD
//!
//! The apply logic the field verbs of [`FieldAction`] reach. Each takes a
//! [`FieldDoc`], the narrow handle `pdfcer-gui` builds over the open document
//! with its [`Host`]; the app keeps the few verbs that need more than that.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions.md`.

/// **Authoring a form control from the placement dialog's choices.**
///
/// Its sibling [`paste`] is authoring from a SOURCE; the two are not
/// duplicates, and each header says which input it starts from.
pub mod author;
/// **A push button's icon from an image file** — Forms ▸ button ▸ Icon.
pub mod buttonicon;
/// Deleting a **grouping node** — the two-press verb, its preview store and
/// both apply paths.
pub mod delete;
/// **Forms ▸ Manage ▸ Repair fonts** — inline `/DR` fonts made indirect.
pub mod formfonts;
/// **An XFA form's laid-out pages written as AcroForm**, and one XFA field
/// filled at a page instance.
pub mod formpages;
pub mod groups;
/// The handle a verb takes and the application's answers.
pub mod host;
/// **Putting a copied form field back** — `EditSession::paste_field`. Its
/// header carries why the shell does almost nothing in it any more.
pub mod paste;
pub mod radiogroup;
/// **A page's `/Annots` order** — Tab order, `/Tabs`, and Arrange.
pub mod reorder;
/// **A field's format, validate and calculate scripts.**
pub mod scripts;
/// **Verbs about the BOX rather than the field** — rotation today, and the
/// natural home for the next one. A field's identity and a widget's placement
/// are two subjects.
pub mod widget;

use pdfcer_model::object::ObjId;

use pdfcer_gui_base::declined::Declined;

use crate::text::status as t;
use host::vector_edit;
pub use host::{FieldDoc, Host, Refused};

use pdfcer_gui_base::fieldaction::FieldAction;
use pdfcer_gui_foundation::text::opacitynote::{self, Faded};

/// Apply a field verb that needs only `doc`. Returns the action untouched
/// when it needs the application instead (a dialog, the Forms panel's edit, a
/// reorder, a hand signature).
pub fn apply(doc: &mut FieldDoc<'_>, action: FieldAction) -> Option<FieldAction> {
    use FieldAction as F;
    match action {
        F::Select(_) | F::Toggle(_) | F::Band { .. } => select(doc, action),
        F::RotateWidget { .. }
        | F::TurnWidget { .. }
        | F::MoveWidget { .. }
        | F::EditProperties { .. }
        | F::EditWidget { .. }
        | F::Import { .. }
        | F::Rename { .. }
        | F::SetButtonAction { .. }
        | F::SetScript { .. } => edit(doc, action),
        F::Paste { .. }
        | F::PasteMany { .. }
        | F::PasteSet { .. }
        | F::DeleteField { .. }
        | F::DeleteWidget { .. }
        | F::DeleteWidgets { .. }
        | F::DeleteFields { .. }
        | F::JoinRadioGroup { .. }
        | F::ArmGroupDeletion(_)
        | F::DeleteGroup { .. }
        | F::Adopt { .. } => structure(doc, action),
        other => return Some(other),
    }
    None
}

/// Selection is VIEW STATE. It changes no document, bumps no epoch and
/// invalidates no page — which is why it does not go near the funnel.
fn select(doc: &mut FieldDoc<'_>, action: FieldAction) {
    let (selected, set) = doc.selection();
    match action {
        FieldAction::Select(field) => {
            set.clear();
            *selected = field;
        }
        FieldAction::Toggle(field) => *selected = set.toggle(selected.as_ref(), field),
        FieldAction::Band { fields, merge } => {
            *selected = set.band(selected.as_ref(), fields, merge);
        }
        _ => {}
    }
}

/// The verbs that change one field or one box in place.
fn edit(doc: &mut FieldDoc<'_>, action: FieldAction) {
    match action {
        // The panel already resolved left/right into a counterclockwise
        // angle, and `rotate_widget` owns the rest -- the multiple-of-90
        // refusal, the normalisation and the appearance regeneration.
        FieldAction::RotateWidget {
            field,
            widget,
            degrees,
        } => widget::rotate(doc, &field, widget, degrees),
        FieldAction::TurnWidget {
            field,
            widget,
            degrees,
        } => widget::turn(doc, &field, widget, degrees),
        FieldAction::MoveWidget {
            field,
            widget,
            dx,
            dy,
        } => move_widget(doc, &field, widget, dx, dy),
        FieldAction::EditProperties {
            field,
            edit,
            touched,
        } => edit_properties(doc, &field, &edit, touched),
        FieldAction::EditWidget {
            field,
            widget,
            edit,
            touched,
        } => edit_widget(doc, &field, widget, &edit, touched),
        FieldAction::Import { path } => import_data(doc, &path),
        FieldAction::Rename { from, to } => rename(doc, &from, &to),
        FieldAction::SetButtonAction { field, action } => {
            set_button_action(doc, &field, *action);
        }
        FieldAction::SetScript { field, edit } => scripts::set(doc, &field, *edit),
        _ => {}
    }
}

/// The verbs that add, remove or regroup fields and boxes.
fn structure(doc: &mut FieldDoc<'_>, action: FieldAction) {
    match action {
        FieldAction::Paste {
            page,
            rect,
            clip,
            policy,
        } => paste::paste(doc, page, rect, &clip, &policy),
        FieldAction::PasteMany { items } => paste::many(doc, &items),
        FieldAction::PasteSet {
            page,
            origin,
            set,
            policy,
        } => paste::set(doc, page, origin, &set, &policy),
        FieldAction::DeleteField { field } => delete::field(doc, &field),
        FieldAction::DeleteWidget { field, widget } => delete::widget(doc, &field, widget),
        FieldAction::DeleteWidgets { widgets } => delete::widgets(doc, &widgets),
        FieldAction::DeleteFields { fields, page } => delete::fields(doc, &fields, page),
        FieldAction::JoinRadioGroup {
            field,
            widget,
            page,
            to,
        } => {
            let selected = pdfcer_gui_base::opendoc::SelectedField {
                field,
                widget,
                page,
            };
            radiogroup::move_to(doc, &selected, &to);
        }
        // The arm changes no document and bumps no epoch, so it does not go
        // near the funnel; the deletion does. See `groups`' header.
        FieldAction::ArmGroupDeletion(group) => groups::arm(doc, group),
        FieldAction::DeleteGroup { group } => groups::delete(doc, &group),
        FieldAction::Adopt { page, widget, name } => adopt(doc, page, widget, name),
        _ => {}
    }
}

/// Register one unclaimed widget into the document's `/AcroForm`.
pub fn adopt(doc: &mut FieldDoc<'_>, page: usize, widget: ObjId, name: Option<String>) {
    let host = doc.host();
    vector_edit(doc, "adopt-widget", page, 1, |session| {
        match session.forms_mut().adopt_widget(widget, name.as_deref()) {
            Ok(outcome) => Ok(vec![t::adopted(
                &outcome.name,
                outcome.field_type.is_some(),
                outcome.acroform_created,
            )]),
            Err(error) => {
                if let Some(declined) = correctable(&error) {
                    (host.funnel.decline)(declined);
                }
                Err(error)
            }
        }
    });
}

/// Every field name the document already carries.
pub fn field_names(session: &pdfcer_core::edit::EditSession) -> Vec<String> {
    let view = session.view();
    pdfcer_forms::forms::parse_acroform(&view)
        .map(|form| {
            form.fields
                .iter()
                .map(|f| f.fully_qualified_name.clone())
                .collect()
        })
        .unwrap_or_default()
}

// A dotted field name that crosses an existing TERMINAL field is refused by
// the engine, not by a pre-check here. `place_new_field_deferred` is the single
// choke point every `add_*` verb and `paste_field` reach, and it raises
// `FieldPathCrossesTerminal` before a byte is staged or an undo entry pushed.
//
// Do not reintroduce a shell-side prefix walk. The engine refuses only when the
// deepest existing node on the path is a **terminal** (`child_field_count ==
// 0`, §12.7.3.1's own definition); a walk that refuses on any prefix present in
// `AcroForm::fields` is a different, wider set. The two differ on the **mixed
// node** — a node carrying child fields *and* its own bare widget kids, which
// `pdfcer_forms::forms`'s `walk_field` models and pdfcer's own same-name merge
// can generate. A second child there loses nothing and the engine allows it; a
// prefix walk refuses it while claiming a field would be destroyed.
//
// The shell's whole share of this is `correctable`'s `FieldPathCrossesTerminal`
// arm, which words the refusal with the name **the engine identified**. That
// answer cannot drift from the engine's, because it is the engine's.
//
// The sentence lives in `crate::text::fieldclip::name_crosses_a_field`. The
// engine's own `Display` prose names the victim and cites the clause, but it
// reaches `PDFCER_DIAG` and stops there: `check-ui-strings.sh`'s exclusion 3 is
// explicit that an error type's `Display` is not permission to route operator
// text through it. Without the arm, a correct engine refusal would reach the
// operator as the floor's generic *"That change was refused"*.

/// **Change one property of an existing field.**
pub fn edit_properties(
    doc: &mut FieldDoc<'_>,
    field: &str,
    edit: &pdfcer_forms::verbs::field_edit_types::FieldEdit,
    touched: &'static str,
) {
    let edit = edit.clone();
    let field = field.to_owned();
    vector_edit(doc, "edit-field", 0, 1, move |session| {
        session
            .forms_mut()
            .edit_field(&field, &edit)
            .map(|outcome| {
                let mut lines = Vec::new();
                // Verbatim, and FIRST. It is the one line that says the
                // operator's stored data no longer matches the field's own rules,
                // which outranks every count.
                if let Some(why) = outcome.value_no_longer_fits {
                    lines.push(why);
                }
                if outcome.password_value_removed {
                    lines.push(crate::text::forms::field_password_value_removed(&field));
                }
                if outcome.sort_claim_unmet {
                    lines.push(crate::text::forms::field_sort_claim_unmet().to_owned());
                }
                // A reorder the shell did not expect. `choiceopts` sorts the list
                // it sends with the engine's own exported sorter, so this is
                // normally false and says nothing — it is true only if the two
                // orderings have come apart, which is the drift `G026` exported the
                // comparator to prevent and which no test on either side can see.
                if outcome.options_sorted {
                    lines.push(crate::text::forms::field_options_reordered().to_owned());
                }
                if outcome.widgets_affected > 1 {
                    lines.push(crate::text::forms::field_widgets_affected(
                        outcome.widgets_affected,
                    ));
                }
                // Nothing at all when the edit was ordinary, which is most of the
                // time. A bar that narrated every checkbox would stop being read,
                // and `vector_edit` treats an empty list as "no line".
                lines.extend(crate::text::forms::redraw_notes(
                    crate::text::forms::RedrawSubject::Field(&field),
                    &outcome.layout,
                ));
                let _ = touched;
                lines
            })
    });
}

/// **Change one placement of a field** — its rectangle, its border, its
/// caption, its visibility, or either of its two `/MK` colours.
pub fn edit_widget(
    doc: &mut FieldDoc<'_>,
    field: &str,
    widget: usize,
    edit: &pdfcer_forms::verbs::widget_edit_types::WidgetEdit,
    touched: &'static str,
) {
    let edit = edit.clone();
    let field = field.to_owned();
    vector_edit(doc, "edit-widget", 0, 1, move |session| {
        session
            .forms_mut()
            .edit_widget(&field, widget, &edit)
            .map(|outcome| {
                trace_widget_edit(&field, widget, touched, &edit, &outcome);
                widget_edit_lines(&field, touched, &outcome)
            })
    });
}

/// Writes `edit-widget-applied`: what one widget edit changed.
fn trace_widget_edit(
    field: &str,
    widget: usize,
    touched: &str,
    edit: &pdfcer_forms::verbs::widget_edit_types::WidgetEdit,
    outcome: &pdfcer_forms::verbs::widget_edit_types::WidgetEditOutcome,
) {
    // `redrawn` and `resized` are reported apart because a screenshot cannot
    // separate them: a border that thickened because `/BS /W` changed and one
    // that §12.5.5's placement matrix scaled are the same pixels.
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "edit-widget-applied field={field} widget={widget} touched={touched:?} \
         geometry={} resized={} redrawn={} foreign_replaced={} appearance={:?} \
         opacity={} opacity_appearance={}",
            outcome.rect_after.is_some(),
            outcome.resized,
            if matches!(
                outcome.appearance,
                pdfcer_forms::verbs::widget_edit_types::AppearanceOutcome::RecordedNotPainted(_)
            ) {
                "no"
            } else {
                "yes"
            },
            u8::from(outcome.foreign_appearance_replaced),
            outcome.appearance,
            match edit.opacity {
                None => "unchanged".to_owned(),
                Some(None) => "cleared".to_owned(),
                Some(Some(v)) => v.to_string(),
            },
            outcome
                .opacity_appearance
                .map_or("unchanged", opacitynote::token),
        )
    });
}

/// The status lines for one widget edit, the one about the screen first.
fn widget_edit_lines(
    field: &str,
    touched: &'static str,
    outcome: &pdfcer_forms::verbs::widget_edit_types::WidgetEditOutcome,
) -> Vec<String> {
    let mut lines = Vec::new();
    // **First**, because it is the only one about something on screen.
    //
    // Read off `AppearanceOutcome` rather than off `appearance_stale`
    // being `Some`, which is what the engine's own field doc asks for:
    // `appearance_regenerated: false` + `appearance_stale: None` meant
    // two different things — *nothing needed redrawing* and *something
    // did and pdfcer could not* — and this crate read the ambiguous
    // pair for the whole of the time `with_background` existed. An enum
    // cannot silently acquire a fourth meaning for an existing value.
    if let pdfcer_forms::verbs::widget_edit_types::AppearanceOutcome::RecordedNotPainted(why) =
        &outcome.appearance
    {
        lines.push(crate::text::forms::field_appearance_not_repainted(
            outcome.resized,
            why,
        ));
    }
    // **`rect_after`, not "always"**. This line was pushed
    // unconditionally, so every border, caption, visibility and — since
    // O202 — colour edit ended with *"The box was moved."* on the
    // status line, naming an act the operator had not performed. The
    // engine reports geometry as `Option`; a `None` there means the
    // edit never touched the rectangle, and there is nothing to say
    // about a move that did not happen.
    if outcome.rect_after.is_some() {
        lines.push(
            crate::text::forms::field_widget_moved(outcome.resized, outcome.appearance_regenerated)
                .to_owned(),
        );
    } else {
        lines.push(crate::text::forms::field_widget_property_changed(
            touched,
            outcome.appearance_regenerated,
        ));
    }
    // The engine's own sentence is set only when the field was left below
    // 100 %; the words are this program's.
    lines.extend(outcome.opacity_appearance.and_then(|appearance| {
        opacitynote::sentence(
            Faded::Field,
            appearance,
            outcome.opacity_disclosure.is_some(),
        )
    }));
    if outcome.foreign_appearance_replaced {
        lines.push(crate::text::forms::field_foreign_appearance_replaced().to_owned());
    }
    if outcome.siblings_untouched > 0 {
        lines.push(crate::text::forms::field_siblings_untouched(
            outcome.siblings_untouched,
        ));
    }
    lines.extend(crate::text::forms::redraw_notes(
        crate::text::forms::RedrawSubject::Field(field),
        &outcome.layout,
    ));
    lines
}

/// **Read an FDF, XFDF or CSV file and set this document's field values from
/// it.**
pub fn import_data(doc: &mut FieldDoc<'_>, path: &std::path::Path) {
    let Some(data) = read_import(doc, path) else {
        return;
    };
    let fields = data.fields.len();
    vector_edit(doc, "import-form-data", 0, 1, move |session| {
        session.forms_mut().import_form_data(&data).map(|outcome| {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    // `-applied`, NOT plain `import-form-data`.
                    //
                    // `vector_edit` writes its own line for the same edit —
                    // `import-form-data page=0 n=1 epoch=1 disclosures=…` —
                    // and trace matching is on the **exact event name**. Two
                    // lines sharing a name is how a check reads the wrong one
                    // and then reports failure about a gesture that worked: a
                    // driven check taking `.last()` gets `vector_edit`'s line,
                    // which carries no `applied=` key, and reports
                    // `applied=0` about an import that set every field it was
                    // given.
                    //
                    // **A module's own summary line takes a verb suffix; the
                    // funnel's label keeps the bare name.**
                    "import-form-data-applied read={fields} applied={} skipped={}",
                    outcome.applied, outcome.skipped
                )
            });
            import_lines(
                outcome.applied,
                outcome.skipped,
                outcome.password_values_withheld,
            )
        })
    });
}

/// Reads and parses a form-data file, choosing the parser by extension. A file
/// that will not read or parse is traced, recorded as a note, and `None`.
fn read_import(
    doc: &mut FieldDoc<'_>,
    path: &std::path::Path,
) -> Option<pdfcer_forms::fdf::FormData> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("import-form-data-failed stage=read detail={error}")
            });
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch(),
                pdfcer_gui_files::text::export_form::import_unreadable(&error.to_string()),
            );
            return None;
        }
    };
    // The extension decides the parser, matching the export's rule exactly —
    // one convention for both halves of the round trip, so a file exported as
    // `.csv` and imported as `.csv` cannot land in a branch nobody chose. FDF
    // is the default for the same reason it is on the way out: it is the format
    // §12.7.8 defines for this data.
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let parsed = match extension.as_str() {
        // ui-text-exempt: file extensions, matched not displayed.
        "xfdf" => pdfcer_forms::fdf::FormData::parse_xfdf(&bytes).map_err(|e| e.to_string()),
        "csv" => pdfcer_forms::formcsv::parse_csv(&bytes).map_err(|e| e.to_string()),
        _ => pdfcer_forms::fdf::FormData::parse_fdf(&bytes).map_err(|e| e.to_string()),
    };
    match parsed {
        Ok(data) => Some(data),
        Err(detail) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("import-form-data-failed stage=parse format={extension} detail={detail}")
            });
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch(),
                pdfcer_gui_files::text::export_form::import_unparseable(&detail),
            );
            None
        }
    }
}

/// The status lines for a finished import.
fn import_lines(applied: usize, skipped: usize, passwords_withheld: usize) -> Vec<String> {
    let mut lines = vec![pdfcer_gui_files::text::export_form::imported(
        applied, skipped,
    )];
    if passwords_withheld > 0 {
        lines.push(
            pdfcer_gui_files::text::export_form::import_passwords_withheld(passwords_withheld),
        );
    }
    lines
}

/// **Give an existing push button an action**, as one undoable command.
fn set_button_action(
    doc: &mut FieldDoc<'_>,
    field: &str,
    action: Option<pdfcer_forms::field_action::ButtonAction>,
) {
    let name = field.to_owned();
    vector_edit(doc, "set-button-action", 0, 1, |session| {
        session
            .forms_mut()
            .set_button_action(field, action)
            .map(|change| {
                vec![pdfcer_gui_forms::text::buttonaction::changed(
                    &name,
                    change.replaced.as_deref(),
                )]
            })
    });
}

/// **Rename the selected field.**
pub fn rename(doc: &mut FieldDoc<'_>, from: &str, to: &str) {
    let to = to.trim().to_owned();
    if to.is_empty() || to == from {
        return;
    }
    *doc.selected() = None;
    let host = doc.host();
    vector_edit(doc, "rename-field", 0, 1, |session| {
        session
            .forms_mut()
            .rename_field(from, &to)
            // `inspect_err`, so the error is still returned unchanged for the
            // funnel to trace and for the floor to word if `correctable`
            // declines to claim it. Recording is an addition to the error path,
            // never a substitution for it.
            .inspect_err(|error| {
                if let Some(declined) = correctable(error) {
                    (host.funnel.decline)(declined);
                }
            })
            .map(|outcome| {
                let mut lines = vec![crate::text::forms::form_field_renamed(
                    &outcome.to,
                    outcome.descendants_renamed,
                )];
                // Rule 4: pdfcer rewrote buttons the operator did not touch.
                //
                // `/ResetForm` and `/SubmitForm` name their targets as fully
                // qualified NAME STRINGS, so a rename that did nothing else would
                // leave them pointing at nothing. `rename_field` repairs them —
                // correctly, invisibly, and not as anything the operator pressed.
                // No view in this shell shows an action's target list, so without
                // this sentence the repair is unobservable.
                //
                // Conditional, like every disclosure on this surface: a rename
                // that touched no action says one thing. A receipt that recites
                // "0 buttons updated" after every rename is a form, and by the
                // third one nobody reads the line that matters.
                if outcome.action_targets_retargeted > 0 {
                    lines.push(crate::text::forms::form_field_actions_retargeted(
                        outcome.action_targets_retargeted,
                    ));
                }
                lines
            })
    });
}

/// The status lines one authoring outcome owes the operator.
pub fn disclosures(
    outcome: &pdfcer_forms::verbs::author_spec::FieldAuthorOutcome,
    kind: pdfcer_gui_prefs::formfieldkind::FormFieldKind,
) -> Vec<String> {
    let mut lines = vec![crate::text::forms::form_field_added(
        &crate::text::forms::form_noun(kind),
    )];
    if outcome.merged {
        lines.push(crate::text::forms::form_field_merged());
    }
    if outcome.disclosures.tooltip_declined {
        lines.push(crate::text::forms::form_field_no_tooltip());
    }
    if outcome.disclosures.has_no_options {
        lines.push(crate::text::forms::form_field_no_options());
    }
    if outcome.disclosures.tagged_document || outcome.disclosures.structure_tab_order {
        lines.push(crate::text::forms::form_field_tagged_document());
    }
    lines
}

/// Which refusals the operator can do something about.
pub fn correctable(error: &pdfcer_edit_error::EditError) -> Option<Declined> {
    use pdfcer_edit_error::EditError as E;
    use pdfcer_forms::forms_author::FormAuthorError as A;
    match error {
        E::FieldNameTaken { .. } => Some(Declined::FieldNameTaken),
        E::WidgetHasNoFieldIdentity { .. } => Some(Declined::WidgetHasNoName),
        // Unreachable from `adopt_widget` and the only refusal `author` can
        // raise — which is why this is a table shared by two surfaces rather
        // than a helper belonging to one of them.
        //
        // `EditError::FieldAuthoring` is `#[error(transparent)]`, so the inner
        // variant is the whole of the error and matching it is matching the
        // refusal. `terminal` is the fully-qualified name of the existing field
        // in the way, which the engine built by walking `/Parent` — it is not
        // derivable from the operator's string, which is exactly why it is
        // cloned out and carried rather than recomputed.
        //
        // Matched on the VARIANT, never on `error.to_string()`. The engine's
        // prose for this refusal is good and names the field, and it is still
        // the wrong thing to key on: prose is the part of an API with no
        // compatibility promise, so an arm keyed on words goes on firing after
        // the engine narrows the condition underneath it.
        E::FieldAuthoring(A::FieldPathCrossesTerminal { terminal, .. }) => {
            Some(Declined::FieldPathCrossesTerminal(terminal.clone()))
        }
        // A **floor**, not the first line of defence: no surface in this shell
        // currently reaches it, because each of the three routes to a partial
        // name greys its own control first.
        //
        // | route | the control | reaches this arm |
        // |---|---|---|
        // | `adopt_widget` | `panels::forms::tab_order::register`'s per-widget name box — free text, but the row calls `adopt_preview` every frame and `add_enabled(false, ..)`s the button on any `Err` | no — the button greys while the period is typed |
        // | `rename_field` | `pdfcer_gui_fieldprops::formfield`'s name box — commit greyed on `validate_partial_name` | no |
        // | `sign` | no name box at all; the window lists fields that exist, and an existing FQN takes the engine's reuse branch where a period is legitimate | no |
        //
        // Kept rather than deleted because every `no` above is a claim about a
        // shell-side gate, not about the engine. Two are judgments a refactor
        // can relax; the third is a preview call that a `&self`-to-`&mut self`
        // change upstream would silently end. When one goes, the operator gets
        // a sentence instead of `Display` output with nobody having to notice.
        //
        // The general rule the table teaches: **a guard's placement decides
        // which surface has to explain it.** `reject_dotted_partial` lives
        // inside the engine's `adopt_plan`, and `adopt_preview` is that same
        // plan with the writes dropped, so the refusal arrives in the preview a
        // row already draws from — a hover, not the status bar. A panel that
        // greys on a refusal it cannot name falls into `refusal_hint`'s
        // catch-all, which is the program apologising for a rule it is
        // enforcing correctly; give it wording of its own instead.
        //
        // Measured by two deliberately separate tests: the grey by
        // `panels::forms::tab_order::register::tests::a_dotted_name_greys_the_register_button_and_the_hover_names_the_rule`,
        // this arm by `tests::adopting_under_a_dotted_name_is_refused_and_worded`.
        E::FieldAuthoring(A::DottedPartialName { supplied }) => {
            Some(Declined::DottedPartialName(supplied.clone()))
        }
        // A rename onto a name something already bears: the **most common**
        // way a rename fails, and the **only** refusal the rename surface can
        // reach that its own gate cannot predict, because predicting it needs
        // the field tree rather than the typed string.
        //
        // Mapped to `FieldNameTaken` rather than to a variant of its own,
        // under *one fact, one wording*: the engine raises two variants here
        // (`EditError::FieldNameTaken` from `adopt_widget`,
        // `FormAuthorError::RenameCollision` from `rename_field`) because they
        // are produced by different code, but from the operator's chair they
        // are one sentence — *something already has that name* — with one
        // remedy. See that variant's own doc for the table.
        E::FieldAuthoring(A::RenameCollision { .. }) => Some(Declined::FieldNameTaken),
        _ => None,
    }
}

/// **Move one widget by a page-space delta.**
pub fn move_widget(doc: &mut FieldDoc<'_>, field: &str, widget: usize, dx: f64, dy: f64) {
    vector_edit(doc, "move-widget", 0, 1, |session| {
        session
            .forms_mut()
            .move_widget(field, widget, dx, dy)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        // `-applied`, per the convention this module records at
                        // length: the funnel writes its own bare-named line for the
                        // same edit and `.last()` would read that one.
                        "move-widget-applied field={field} widget={widget} dx={dx:.3} \
                     dy={dy:.3} siblings={}",
                        outcome.siblings_left_behind
                    )
                });
                if outcome.siblings_left_behind > 0 {
                    vec![crate::text::forms::widget_siblings_unmoved(
                        outcome.siblings_left_behind,
                    )]
                } else {
                    Vec::new()
                }
            })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_annot::verbs::ap_opacity::OpacityAppearance;
    use pdfcer_forms::verbs::widget_edit_types::WidgetEdit;

    /// **A text field's opacity shows, and nothing is said against it**: the
    /// engine redraws the stored picture, so the only line is the plain one.
    #[test]
    fn a_text_field_that_fades_gets_no_warning() {
        let mut doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("widget-turn.pdf");
        let edit = WidgetEdit::new().with_opacity(0.4);
        let session = std::sync::Arc::get_mut(&mut doc.session).expect("one owner");
        let outcome = session
            .forms_mut()
            .edit_widget("Name", 0, &edit)
            .expect("the edit is accepted");
        assert_eq!(outcome.opacity_appearance, Some(OpacityAppearance::Drawn));
        let lines = widget_edit_lines("Name", "opacity", &outcome);
        assert_eq!(lines.len(), 1, "{lines:?}");
    }
}
