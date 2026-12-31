//! # `format` — the contextual Format tab's commands
//!
//! Each acts on the selection. A ribbon item being greyed enforces nothing on
//! a chord or a menu, so every command that needs the mode asks it again here.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formatverbs/format.md`.

use pdfcer_forms::annot_author::restyle::MarkupStyle;
use pdfcer_gui_base::annotselection::AnnotTarget;
use pdfcer_gui_base::editactions::StyleChange;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::Status;
use pdfcer_gui_base::subactions::XObjectAction;
use pdfcer_gui_base::text::runmerge::RunMergeRefusal;
use pdfcer_gui_base::{appaction::Action, subactions::VectorAction};
use pdfcer_gui_canvas::deleting::Route;

/// Whether this file owns `id`.
#[must_use]
pub fn handles(id: &str) -> bool {
    matches!(
        id,
        "format.delete"
            | "format.properties"
            | "format.select_form"
            // Its operand is not the selection but the line a right-click was
            // over, so it has no ribbon home and is registered `TAB_SCOPED`.
            | "format.select_text_line"
            | "format.unshare_form"
            // Joins the selected runs of one text object (G035).
            | "format.merge_text_runs"
            // Cuts one text object into one per line.
            | "format.split_text_lines"
            // Opens the Move to layer window for the selection.
            | "format.move_to_layer"
            // The Font group's three custom controls: a custom control REPORTS
            // (it parks an operand and returns a token) and this file ACTS.
            // Bold, Italic, the decorations and alignment are `textformat`'s.
            | "format.font"
            | "format.font_size"
            | "format.font_colour"
            // The Markup group's six custom controls, on the same terms.
            | "format.colour"
            | "format.fill"
            | "format.line_width"
            | "format.line_style"
            | "format.opacity"
            | "format.arrowheads"
    )
}

/// Takes the edit the Markup group parked, with the mark it was parked for.
pub type TakeMarkup<'a> = &'a mut dyn FnMut() -> Option<(AnnotTarget, MarkupStyle)>;

/// Turn one Format command into an intent.
///
/// `font` is the change the ribbon's Font group parked and `take_markup` takes
/// the one its Markup group parked. Each is touched only by the commands that
/// apply it, once, before anything can decline: a declined edit is spent, and
/// an edit parked for one command is never spent by another.
pub fn dispatch(
    status: &mut Status,
    caps: Capabilities,
    font: &mut Option<StyleChange>,
    take_markup: TakeMarkup<'_>,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) {
    match id {
        "format.delete" => delete(status, caps, id, actions),
        "format.select_form" => select_form(status, caps),
        "format.select_text_line" => select_text_line(status, caps, ctx),
        "format.merge_text_runs" => merge_text_runs(status, caps, actions),
        "format.split_text_lines" => split_text_lines(status, caps, actions),
        "format.move_to_layer" => move_to_layer(status, caps, ctx),
        "format.unshare_form" => unshare_form(status, caps, actions),
        "format.properties" => {
            actions.push(Action::Command(
                // ui-text-exempt: a registered command id, never displayed
                "file.properties".to_owned(),
            ));
        }
        "format.font" | "format.font_size" | "format.font_colour" => {
            restyle_text(status, font, ctx, actions);
        }
        "format.colour" | "format.fill" | "format.line_width" | "format.opacity"
        | "format.line_style" | "format.arrowheads" => {
            restyle_markup(status, caps, take_markup, id, actions);
        }
        // ui-text-exempt: a panic message, read from a stack trace by whoever
        // adds an id to `handles` and forgets the arm. Never rendered.
        other => unreachable!("format::dispatch was handed `{other}`, which it does not claim"),
    }
}

/// Delete what is selected: a field, then an annotation, then page content,
/// as `canvas::deleting::route` decides for the Delete key too.
fn delete(status: &Status, caps: Capabilities, id: &str, actions: &mut Vec<Action>) {
    let Status::Open(doc) = status else {
        return;
    };
    let ask = pdfcer_gui_canvas::deleting::Ask {
        edit_content: caps.edit_content,
        author_markup: caps.author_markup,
        selected_field: doc.selected_field.as_ref(),
        field_set: &doc.field_set,
        field_refused: pdfcer_gui_properties::formfield::refuses_delete(doc),
        annot_refused: pdfcer_gui_properties::annotdelete::refuses(doc, &doc.selection),
        selection: &doc.selection,
    };
    match pdfcer_gui_canvas::deleting::route(&ask) {
        Route::Fields(delete) => actions.extend(delete),
        Route::FieldRefused(field) => pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "command-declined id={id} reason=field-delete-refused field={}",
                field.field
            )
        }),
        Route::Annots(Some(verb)) => actions.push(verb),
        Route::Annots(None) | Route::AnnotRefused(_) => {
            if let Some(annot) = doc.selection.annot() {
                pdfcer_gui_base::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "command-declined id={id} reason=annot-delete-refused primary={}",
                        annot.target.id.num
                    )
                });
            }
        }
        Route::ModeCannotEditContent => pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-delete-declined reason=mode-cannot-edit-content".to_owned()
        }),
        Route::Content => delete_the_selection(doc, actions),
    }
}

/// Re-aim the selection from a leaf to the outermost form that paints it.
///
/// Guarded on `edit_content` although it edits nothing: in Read it would turn
/// a following Delete of one picture into a Delete of the whole form.
fn select_form(status: &mut Status, caps: Capabilities) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-select-form-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let page = doc.view.page_index;
    let container = doc
        .selection
        .leaf_indices_on(page)
        .first()
        .and_then(|&leaf| {
            let target = pdfcer_gui_base::canvastarget::TargetId::Leaf(leaf as u64);
            doc.page_objects()?.containing_form(page, target)
        });
    match container {
        Some(form) => {
            doc.selection.select_only(page, form, "select-form");
        }
        // The fact recorded is that NOTHING selected is inside a form; the
        // sibling variants state the inverse and would retire unread.
        None => pdfcer_gui_statusbar::decline::record_inside_form(
            pdfcer_gui_base::text::status::InsideFormRefusal::NoContainingForm,
        ),
    }
}

/// Re-aim the selection from a text block to the one line the right-click was
/// over, read from the pick `canvas::runmenu` parked.
///
/// A decline is silent: the menu row is absent without a live pick, so only a
/// model changed between the click and the press can reach one.
fn select_text_line(status: &mut Status, caps: Capabilities, ctx: &egui::Context) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-select-text-line-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let page = doc.view.page_index;
    // The `Ref` is dropped before `doc` is borrowed mutably. `resolve`
    // re-validates the parked pick against the current model.
    let resolved = {
        let targets = doc.page_objects();
        pdfcer_gui_canvas::runmenu::resolve(ctx, targets.as_deref(), page)
    };
    if let Some((object, run)) = resolved {
        doc.selection
            .select_part(page, object, run, "select-text-line");
    }
}

/// Join the selected runs of one text object.
///
/// The operand is re-derived from the selection on the press, so a stale menu
/// cannot merge runs the preflight has not just approved.
fn merge_text_runs(status: &Status, caps: Capabilities, actions: &mut Vec<Action>) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-merge-text-runs-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let page = doc.view.page_index;
    let merge = {
        let targets = doc.page_objects();
        pdfcer_gui_canvas::runmerge::operand(targets.as_deref(), &doc.selection, page)
    };
    match merge {
        Some(merge) => match merge.refusal {
            None => actions.push(Action::Vector(VectorAction::MergeTextRuns {
                page,
                target: merge.target,
                runs: merge.runs,
            })),
            Some(why) => {
                pdfcer_gui_statusbar::decline::record_run_merge(RunMergeRefusal::of_vector(&why))
            }
        },
        None => pdfcer_gui_statusbar::decline::record_run_merge(RunMergeRefusal::NeedsTwoRuns),
    }
}

/// Cut one text object into one per line, its operand re-derived on the press.
fn split_text_lines(status: &Status, caps: Capabilities, actions: &mut Vec<Action>) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-split-text-lines-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    match pdfcer_gui_canvas::runsplit::press(doc) {
        Ok(split) => actions.push(split),
        Err(why) => pdfcer_gui_statusbar::decline::record_run_split(why),
    }
}

/// Open the Move to layer window over a movable selection, else say why not.
fn move_to_layer(status: &Status, caps: Capabilities, ctx: &egui::Context) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-move-to-layer-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    match pdfcer_gui_layers::actions::layerassign::operand(doc) {
        Ok(_) => pdfcer_gui_layers::properties::open_window(ctx),
        Err(why) => pdfcer_gui_statusbar::decline::record_layer(why),
    }
}

/// Give this page its own copy of the shared form the first selected leaf is
/// painted from.
///
/// The form is the leaf's OUTERMOST one, as `containing_form_object` returns
/// it: `EditSession::unshare_form` refuses a form nested in another.
fn unshare_form(status: &Status, caps: Capabilities, actions: &mut Vec<Action>) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-unshare-declined reason=mode-cannot-edit-content".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let page = doc.view.page_index;
    let form = doc
        .selection
        .leaf_indices_on(page)
        .first()
        .and_then(|&leaf| {
            let target = pdfcer_gui_base::canvastarget::TargetId::Leaf(leaf as u64);
            doc.page_objects()?.containing_form_object(page, target)
        });
    match form {
        Some(form) => actions.push(Action::XObject(XObjectAction::Unshare { page, form })),
        // Not `record_inside_form`, whose sentence says the selection IS in a
        // form.
        None => pdfcer_gui_statusbar::decline::record_unshare(
            pdfcer_gui_base::text::unshare::UnshareRefusal::NothingInAForm,
        ),
    }
}

/// Apply the style change the Font group parked to the text it means.
///
/// Takes `parked` before anything can decline, so a declined change is spent.
/// Nothing parked is a chord, which has no value to apply, and is silent.
fn restyle_text(
    status: &Status,
    parked: &mut Option<StyleChange>,
    ctx: &egui::Context,
    actions: &mut Vec<Action>,
) {
    let Some(change) = parked.take() else {
        return;
    };
    let Status::Open(doc) = status else {
        return;
    };
    // The control is greyed on `selection.text_runs` in this state, so only a
    // chord arrives here without an operand.
    if pdfcer_gui_textedit::read(ctx).is_none()
        && pdfcer_gui_textedit::operand::resolve(doc).is_none()
    {
        return;
    }
    crate::textformat::restyle(ctx, doc, change, actions);
}

/// Apply the edit the Markup group parked to the mark it was parked for.
///
/// Takes the edit before anything can decline, so a declined one is spent.
/// The parked target is verified against the selection, never re-derived from
/// it: a click in the same frame may have selected another mark.
fn restyle_markup(
    status: &Status,
    caps: Capabilities,
    take: TakeMarkup<'_>,
    id: &str,
    actions: &mut Vec<Action>,
) {
    let Some((target, style)) = take() else {
        return;
    };
    // `author_markup`, not `edit_content`: Review restyles marks.
    if !caps.author_markup {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "format-markup-style-declined reason=mode-cannot-author-markup".to_owned()
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let addressed = doc
        .selection
        .annot()
        .is_some_and(|a| a.target == target && !a.target.locked);
    if !addressed {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!(
                "format-markup-style-declined id={id} reason=selection-moved-or-locked \
                 page={} annot={:?}",
                target.page, target.id
            )
        });
        return;
    }
    actions.push(Action::SetMarkupStyle {
        page: target.page,
        id: target.id,
        style,
    });
}

/// **The ribbon's Delete, asked through the same function as the key.**
fn delete_the_selection(doc: &pdfcer_gui_base::opendoc::OpenDoc, actions: &mut Vec<Action>) {
    let page = doc.view.page_index;
    let outcome = {
        let targets = doc.page_objects();
        pdfcer_gui_canvas::deleting::subject(&doc.selection, page, targets.as_deref())
    };
    match outcome {
        Ok(subject) => actions.push(pdfcer_gui_canvas::deleting::action(subject).into()),
        // The identical channel the key uses, epoch and all — see
        // `pdfcer_gui_objects::text::deleting::refusal` for which refusals speak and why the
        // rest are silent on purpose. Routing an empty operand list to the
        // inside-a-form decline instead leaves a Part or Node rung with no
        // trace line at all, and the command ends up quieter than the key.
        // `true` for `model_attempted`, and it is a fact rather than a
        // convenience: this arm asks `doc.page_objects()` unconditionally just
        // above, so a `None` here can only mean the page would not decompose.
        // The key's answer can differ, because it inherits the canvas's
        // conditional borrow and this route never has one.
        Err(reason) => {
            pdfcer_gui_canvas::deleting::decline(&doc.selection, reason, doc.edit_epoch, true);
        }
    }
}
