//! # `app::dispatch::format` — the contextual Format tab's command arms
//!
//! ## The seam
//!
//! The same one `dispatch::pages` took, one tab over. [`super`]'s subject is
//! *"a command id becomes an intent"* across the whole ribbon; this file's is
//! the **Format tab's** share of it. They change for different reasons: a new
//! tab or a new dispatch convention touches the parent, a new verb on the
//! thing-you-just-clicked touches this.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/format.md`.

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use pdfcer_gui_canvas::deleting::Route;

/// Whether this file owns `id`.
#[must_use]
pub(crate) fn handles(id: &str) -> bool {
    matches!(
        id,
        "format.delete"
            | "format.properties"
            | "format.select_form"
            // The text-run re-aim — O188(A). It sits next to
            // `format.select_form` because it is the same act one rung down:
            // both RE-AIM the selection at something the click could not have
            // named on its own, and neither edits anything. `select_form`
            // ascends from a leaf to the form that paints it; this one descends
            // from a text block to the one line the pointer was over.
            //
            // It is the only arm in this file whose operand is not the
            // selection. It reads a pick parked in `egui::Memory` by the
            // right-click that opened the menu — which is why `dispatch`
            // takes an `egui::Context` at all — and that is not a shortcut:
            // no ribbon control can ask *"which line of this block
            // is the pointer on?"*, so the command has no ribbon home and is
            // registered `TAB_SCOPED` for exactly that reason.
            | "format.select_text_line"
            // The form-XObject unshare. It sits with
            // `format.select_form` rather than with the Font group because it
            // asks the same first question every arm in this file has to ask —
            // *which of the two index spaces is this?* — and answers it the
            // same way: from a LEAF, which is the only operand either command
            // can be built from.
            | "format.unshare_form"
            // Joins the selected runs of one text object (G035).
            | "format.merge_text_runs"
            // Cuts one text object into one per line.
            | "format.split_text_lines"
            // Opens the Move to layer window for the selection.
            | "format.move_to_layer"
            // The Font group's three custom controls: a custom control REPORTS
            // (it parks an operand and returns a token) and this file ACTS.
            // Bold, Italic, the decorations and alignment are
            // `dispatch::textformat`'s.
            | "format.font"
            | "format.font_size"
            | "format.font_colour"
            // The Markup group. All six are drawn by an
            // `Item::Custom` — `app::markupband` REPORTS (it parks a
            // `(target, edit)` pair and returns a token) and this file ACTS, so
            // every one of them arrives here and none has a second
            // implementation inside the renderer.
            //
            // `format.line_style` needs no machinery of its own here — it
            // parks a `MarkupEdit` like the rest of the group — which is what
            // that type's one-field-per-variant design buys.
            | "format.colour"
            | "format.fill"
            | "format.line_width"
            | "format.line_style"
            | "format.opacity"
            | "format.arrowheads"
    )
}

/// Turn one Format command into an intent.
pub(crate) fn dispatch(
    app: &mut PdfcerApp,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) {
    match id {
        // The ribbon's Delete — the contextual Format tab's one command.
        //
        // The id is `format.delete`, not `edit.delete`: `RIBBON_IA.md`
        // §5.8 puts Delete on the **Format** tab, which is contextual and
        // appears only while something is selected, and
        // `shell::commands` registers exactly that id gated on
        // `selection.any`. There is no `edit.delete` in this build, and
        // adding an arm for one would be an arm no token can ever reach —
        // dead code wearing a design pattern, which is what the
        // no-placeholders invariant forbids.
        //
        // **The selection lives on `OpenDoc`, and this function's
        // `egui::Context` is not a licence to move it back into frame
        // memory.** The context is here so `format.select_text_line` can read
        // an operand the RIBBON could not have asked for — a pointer pick
        // parked by the right-click. State kept in `egui::Memory` is invisible
        // to everything outside a frame and no test can hold it.
        //
        // **The rule is not restated here.**
        // `pdfcer_gui_canvas::deleting::subject` decides what a Delete may act on,
        // for whichever rung the operator is at, and the canvas's Delete key
        // asks the same function. Two statements of a destructive rule is one
        // too many.
        //
        // An empty list raises nothing rather than an empty action the
        // engine would have to refuse. That is reachable in practice: the
        // Format tab is visible whenever *anything* is selected, including
        // at a rung whose delete verb does not exist yet.
        "format.delete" => {
            if let Status::Open(doc) = &app.status {
                // A field, then an annotation, then page content, decided by
                // `canvas::deleting::route` exactly as for the Delete key.
                let caps = app.capabilities();
                let ask = pdfcer_gui_canvas::deleting::Ask {
                    edit_content: caps.edit_content,
                    author_markup: caps.author_markup,
                    selected_field: doc.selected_field.as_ref(),
                    field_set: &doc.field_set,
                    field_refused: crate::panels::properties::formfield::refuses_delete(doc),
                    annot_refused: crate::panels::properties::annotdelete::refuses(
                        doc,
                        &doc.selection,
                    ),
                    selection: &doc.selection,
                };
                match pdfcer_gui_canvas::deleting::route(&ask) {
                    Route::Fields(delete) => actions.extend(delete),
                    Route::FieldRefused(field) => crate::diag::trace(|| {
                        // ui-text-exempt: diagnostic trace, never displayed.
                        format!(
                            "command-declined id={id} reason=field-delete-refused field={}",
                            field.field
                        )
                    }),
                    Route::Annots(Some(verb)) => actions.push(verb),
                    Route::Annots(None) | Route::AnnotRefused(_) => {
                        if let Some(annot) = doc.selection.annot() {
                            crate::diag::trace(|| {
                                // ui-text-exempt: diagnostic trace, never displayed.
                                format!(
                                    "command-declined id={id} reason=annot-delete-refused primary={}",
                                    annot.target.id.num
                                )
                            });
                        }
                    }
                    Route::ModeCannotEditContent => crate::diag::trace(|| {
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        "format-delete-declined reason=mode-cannot-edit-content".to_owned()
                    }),
                    Route::Content => delete_the_selection(doc, actions),
                }
            }
        }

        // **Select the form that contains what is selected.**
        //
        // The deliberate second act that pays for the deep hit test. A click
        // reaches inside a form XObject and the form itself is excluded from
        // the hit test outright, because a `/BBox` is a clipping extent and
        // not a claim about ink — include it and a page-sized form wins every
        // click at every point, which the operator reported as *"all I get is
        // the page selected"*.
        //
        // A form is nonetheless a legitimate thing to want: it is one page
        // object with an ordinary paint-order index, and moving a title
        // block is *the form*, not the two hundred objects inside it. This
        // is the route to it, and it is the only one on the canvas.
        //
        // # The FIRST leaf, not all of them
        //
        // A multi-selection can hold leaves from several different forms,
        // and there is no single container for such a set. Taking the
        // first — in `leaf_indices_on`'s ascending, deduplicated order, so
        // it is deterministic rather than click-ordered — makes the act
        // mean one thing always. `select_only` then replaces the selection
        // outright, which is the honest report: what you now have is the
        // form, and not the set you had before.
        // Guarded with the other re-aims. Non-destructive on its own, but
        // it is the FIRST HALF of the compound that makes A18 a data-loss
        // defect: in Read, click a picture inside a title block,
        // `select_form` re-aims the selection from the one image to the whole
        // form XObject, and `format.delete` then takes the lot.
        "format.select_form" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-select-form-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        "format.select_form" => {
            if let Status::Open(doc) = &mut app.status {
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
                    // **The sentence must say that NOTHING is inside a
                    // form, not that something is.**
                    //
                    // Nothing selected is drawn inside a form, or this page's
                    // model could not be read; `NoContainingForm` reports both
                    // honestly. A wording about a form-interior selection is
                    // the exact inverse of what happened here, and it would not
                    // even be visibly wrong: `Declined::still_true` retires
                    // that fact on `selection_in_form`, which is false whenever
                    // this arm runs, so the decline would be discarded on the
                    // frame it was written. `InsideFormRefusal`'s own doc
                    // carries the variant-per-fact rule.
                    None => crate::app::status::decline::record_inside_form(
                        crate::text::status::InsideFormRefusal::NoContainingForm,
                    ),
                }
            }
        }
        // **Select just the line of text the pointer was over.**
        //
        // O188(A). The operator's words, `OPERATOR_REQUESTS.md`:
        // *"In text that is grouped together or whatever it is called, such
        // as in my title blocks, I would like a way to move the individual
        // text blocks within it around, and have the ability to delete
        // them"*.
        //
        // Deleting one line works. **Without this arm, reaching the rung it
        // works at has exactly one route and nothing in the program names
        // it**: arm the Points tool first (`A`), then single-click. A route he
        // can find only after already failing is not a route, which is the
        // whole of what this arm is for.
        //
        // # Where the operand comes from, and why it is not the selection
        //
        // Every other arm in this file acts on `doc.selection`. This one
        // cannot: the selection at the moment of the click is the whole text
        // block, and *which line* is a property of the POINTER, not of the
        // selection. `canvas::menus` parks the pick — page, object, run
        // index, and how many runs the object has — on the frame that opens
        // the context menu, because egui reopens that menu every frame while
        // the pointer travels onto it, and by the time this arm runs the
        // pointer is over a menu row and not over the text at all. The markup
        // node menu established the pattern; `canvas::runmenu` states the
        // argument in full.
        //
        // # What it deliberately does not do
        //
        // It does not edit, move, or delete anything, and it raises no
        // `Action`. Re-aiming the selection is not an edit, which is why a
        // menu row is allowed to do it where `DESIGNS.md` §6.2 forbids a menu
        // row that edits. Nothing is pushed, nothing is undoable, and Escape
        // ascends back to the whole block exactly as it does from any
        // Part-rung selection.
        //
        // # Why a decline raises nothing
        //
        // The same reason the markup node commands do. By the time this arm
        // runs the menu has closed, and a closed menu is not a surface an
        // explanation can arrive on. It is also not reachable in practice:
        // the row is ABSENT unless a pick was parked with a live run on the
        // current page, per R9 — not greyed, absent — so a decline here means
        // the model changed between the click and the press, and the honest
        // report of that is to leave the selection where the operator last
        // saw it. The trace still says so, for the harness.
        //
        // Guarded on `edit_content` with the other re-aim, and for the
        // same measured reason: `select_form` + `delete` is a data-loss
        // compound in Read mode (A18). This one re-aims DOWN rather than up,
        // so the same compound narrows a delete rather than widening it —
        // but Read mode does not select parts of content at all, and an arm
        // that acts anyway is the divergence, not the risk it happens to
        // carry.
        "format.select_text_line" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-select-text-line-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        "format.select_text_line" => {
            if let Status::Open(doc) = &mut app.status {
                let page = doc.view.page_index;
                // The `Ref` is taken and dropped inside this block, before
                // `doc` is borrowed mutably to move the selection. `resolve`
                // re-validates the parked pick against the CURRENT model —
                // the object is still a text run, the run index is still in
                // range, the page is still the one that was clicked — so a
                // reflow between the click and the press narrows the
                // selection to nothing rather than to somewhere the operator
                // never pointed.
                let resolved = {
                    let targets = doc.page_objects();
                    pdfcer_gui_base::runmenu::resolve(ctx, targets.as_deref(), page)
                };
                if let Some((object, run)) = resolved {
                    doc.selection
                        .select_part(page, object, run, "select-text-line");
                }
            }
        }
        // **Give this page its own copy of the shared drawing.**
        //
        // The "option" half of `pdfcer-core`'s decision 076, and the only route
        // in this shell to `EditSession::unshare_form`.
        //
        // # What this arm computes, and why it is the dispatcher's job
        //
        // Two hops, both of which must happen on the near side of the action
        // funnel:
        //
        // 1. the selection's **first leaf** on this page — the same accessor,
        //    in the same ascending, de-duplicated order, that
        //    `format.select_form` above takes its container from, so the two
        //    commands cannot come to different answers about which form the
        //    operator means;
        // 2. that leaf's **outermost** enclosing form, as an `ObjId`, through
        //    `ObjectModelProvider::containing_form_object`.
        //
        // `containing_form` (paint order) and `containing_form_object`
        // (`ObjId`) are the two halves of one question, and this verb needs the
        // second: `unshare_form`'s signature is `(page_index, form: ObjId)`. Its
        // doc comment carries the argument for why an `ObjId` cannot serve the
        // *selection* act and a paint-order index cannot serve this one.
        //
        // **OUTERMOST, and passing the innermost would be a live defect.**
        // `FormLeaf::containment` is *"outermost first"*, so position 0 is the
        // form the PAGE invokes and the last entry is the form the object sits
        // directly inside. `unshare_form` refuses a nested invocation by name —
        // `FormNestedInAnotherForm` — because re-binding one means editing the
        // parent, whose blast radius depends on the document's nesting
        // structure. Handing it `parent()` would therefore produce a worded
        // refusal on every nested drawing, for an operand nobody chose.
        //
        // # The FIRST leaf, not all of them
        //
        // `format.select_form`'s reason, unchanged: a multi-selection can hold
        // leaves from several forms and there is no single container for such a
        // set. Taking the first in a deterministic order makes the act mean one
        // thing always.
        //
        // ⇒ And it is honest here in a way it would not be for a bulk verb: the
        // granularity of `unshare_form` is **one page, one form**, so "unshare
        // everything selected" is not a call the engine offers. See
        // `pdfcer_gui_objects::actions::xobject`'s header.
        //
        // # Why the arm re-asks what `enabled_when` already asked
        //
        // The file header's rule, applied: greying is a hint and enforces
        // nothing — the context menu, a chord and a future script all arrive
        // here without consulting it — so the arm asks again **and says why**.
        // The sentence is `UnshareRefusal::NothingInAForm`, which deliberately
        // is not `record_inside_form`'s: that one reports a verb refusing
        // BECAUSE the selection is in a form, and this one refuses because it is
        // not. Reusing it would state the exact inverse of what happened.
        // Guarded — it WRITES TO THE DOCUMENT (`EditSession::unshare_form`)
        // and is reachable from Read by the same route as the re-aims above.
        "format.merge_text_runs" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-merge-text-runs-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        // The operand is re-derived from the selection on the press, so a
        // stale menu cannot merge runs the preflight has not just approved.
        "format.merge_text_runs" => {
            if let Status::Open(doc) = &app.status {
                let page = doc.view.page_index;
                let merge = {
                    let targets = doc.page_objects();
                    pdfcer_gui_canvas::runmerge::operand(targets.as_deref(), &doc.selection, page)
                };
                use crate::text::runmerge::RunMergeRefusal;
                match merge {
                    Some(merge) => match merge.refusal {
                        None => actions.push(Action::Vector(
                            crate::app::actions::VectorAction::MergeTextRuns {
                                page,
                                target: merge.target,
                                runs: merge.runs,
                            },
                        )),
                        Some(why) => crate::app::status::decline::record_run_merge(
                            RunMergeRefusal::of_vector(&why),
                        ),
                    },
                    None => {
                        crate::app::status::decline::record_run_merge(RunMergeRefusal::NeedsTwoRuns)
                    }
                }
            }
        }
        "format.split_text_lines" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-split-text-lines-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        // Re-derived on the press, as the merge is.
        "format.split_text_lines" => {
            if let Status::Open(doc) = &app.status {
                match pdfcer_gui_canvas::runsplit::press(doc) {
                    Ok(split) => actions.push(split),
                    Err(why) => crate::app::status::decline::record_run_split(why),
                }
            }
        }
        "format.move_to_layer" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-move-to-layer-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        // The window opens only over a movable selection; otherwise the
        // refusal says why, as the press would.
        "format.move_to_layer" => {
            if let Status::Open(doc) = &app.status {
                match crate::app::actions::layerassign::operand(doc) {
                    Ok(_) => crate::panels::properties::layer::open_window(ctx),
                    Err(why) => crate::app::status::decline::record_layer(why),
                }
            }
        }
        "format.unshare_form" if !app.capabilities().edit_content => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "format-unshare-declined reason=mode-cannot-edit-content".to_owned()
            });
        }
        "format.unshare_form" => {
            if let Status::Open(doc) = &app.status {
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
                    Some(form) => actions.push(crate::app::actions::Action::XObject(
                        crate::app::actions::xobject::XObjectAction::Unshare { page, form },
                    )),
                    // Nothing selected is inside a form, the page's model has
                    // gone, or a leaf carried an empty containment chain (which
                    // the engine documents as impossible). All three mean the
                    // same thing to the operator — this verb had no operand —
                    // and the sentence tells them where to click to make one.
                    None => crate::app::status::decline::record_unshare(
                        crate::text::unshare::UnshareRefusal::NothingInAForm,
                    ),
                }
            }
        }
        "format.properties" => {
            actions.push(crate::app::actions::Action::Command(
                // ui-text-exempt: a registered command id, never displayed
                "file.properties".to_owned(),
            ));
        }
        // The Font group's custom controls. A `HandlerToken` has no room for
        // "Helvetica-Bold", so `app::fontband` parks the change on
        // `PdfcerApp::font_change` and this takes it.
        //
        // **The page and the runs are derived here for all three**, through
        // `app::textoperand::resolve`, and that is the point of routing the custom
        // controls through a command at all. The alternative — the renderer
        // building a whole `Action::TextStyle` because it already has the
        // document in hand — would put the *"which runs does a restyle act
        // on?"* rule in two places, and the copy in the renderer would be the
        // one a chord never reached.
        "format.font" | "format.font_size" | "format.font_colour" => {
            // Taken before the document is borrowed, because `take` needs
            // `&mut app` and the operand read needs `&app.status`.
            let change = app.font_change.take();
            // `None` here is not a defect and raises nothing. It is the
            // ordinary state of a custom control the operator hovered without
            // changing: the ribbon returns a token only when something was
            // invoked, but a token can also arrive from a chord bound to one
            // of the three custom-drawn ids, and a chord cannot park an
            // operand. Silence is the honest answer — there is no value to
            // apply and nothing was refused.
            let Some(change) = change else {
                return;
            };
            let Status::Open(doc) = &app.status else {
                return;
            };
            // The **one** derivation of *which runs a restyle acts on*,
            // asked of `app::textoperand` so that this arm, the five commands'
            // `enabled_when` and both font surfaces cannot disagree. It answers
            // with a live swept range if there is one, and otherwise with the
            // single selected text object resolved through its byte span.
            //
            // **The object rung is why the press costs something here and
            // nowhere else.** Resolving an object operand runs one page
            // extraction with provenance capture — 392 ms on the operator's
            // benchmark sheet — and this is the correct place to pay it: once
            // per gesture, on the frame the operator pressed something. The
            // condition that lit the control asked the cheap half; the draft
            // caches in `app::fontband` and `panels::properties::textobject`
            // answer the per-frame read-back. See `app::textoperand`'s header.
            //
            // `runs` owns the staleness gate for the swept rung — a stale
            // run ordinal restyles the WRONG text, so the check lives with the
            // data rather than with each of its readers.
            //
            // A missing operand raises nothing and says nothing, and that is
            // deliberate rather than an omission: the ribbon control is greyed
            // on `selection.text_runs` in exactly this state, so an operator
            // cannot reach here by clicking. The route that can is a chord, and
            // a chord pressed with nothing selected is the operator asking a
            // question, not making a mistake worth a sentence in the status bar.
            // An I-beam range or the word at the caret is what is meant, as
            // for Bold (`OPERATOR_REQUESTS.md` O308); no draft and no sweep
            // falls through to the object's whole runs.
            if pdfcer_gui_textedit::read(ctx).is_none()
                && crate::app::textoperand::resolve(doc).is_none()
            {
                return;
            }
            super::textformat::restyle(ctx, doc, change, actions);
        }
        // The Markup group. ONE operand shape, and the operand arrives
        // WITH the token rather than being re-derived here.
        //
        // # Why this is the opposite of the Font arm above, deliberately
        //
        // The Font arm re-reads `doc.text_selection` for all five of its ids,
        // and its own note says why: *"which runs does a restyle act on?"* is a
        // **rule**, and a rule stated in the renderer as well as here is a rule
        // that diverges — with the renderer's copy being the one a chord never
        // reaches.
        //
        // This operand is not a rule. It is *the annotation the swatch was
        // showing the colour of*, which `app::markupband` had already read out
        // of the session in order to draw itself. Re-deriving it here would
        // open a window this surface cannot afford: the control reads
        // `doc.selection.annot()` while drawing, the dispatcher would read it
        // again after the frame's input has been applied, and a canvas click in
        // the same frame — deselecting, or selecting a different mark — would
        // send the operator's colour to a mark they were no longer looking at.
        // A restyle applied to the wrong annotation is a wrong document, and
        // `MarkupStyleChange` is not undoable in halves.
        //
        // ⇒ So the arm **verifies** rather than re-derives, which is the honest
        // middle: the parked target must still be what the selection names.
        //
        // `None` raises nothing and is not a defect: it is what a chord
        // bound to one of these ids produces, because a chord cannot park an
        // operand. Silence is the honest answer — there is no value to apply
        // and nothing was refused.
        // `format.line_style` needs no machinery of its own here: it parks a
        // `MarkupEdit` like the rest of the group, so it is the same operand
        // shape reaching the same verb. That is the property `MarkupEdit`'s
        // one-field-per-variant design buys — a new control is an enum variant
        // and an arm of this list, and nothing about the dispatch has to learn
        // what a dash is.
        "format.colour" | "format.fill" | "format.line_width" | "format.opacity"
        | "format.line_style" | "format.arrowheads" => {
            // Taken before the document is borrowed: `take` needs `&mut app`
            // and the check below needs `&app.status`.
            let Some((target, edit)) = app.markup_change.take() else {
                return;
            };
            // `author_markup`, NOT `edit_content` — one predicate per
            // capability, the rule `canvas::keys` states beside its own pair
            // and the Delete arm above repeats. **Review must keep this**:
            // restyling a mark is exactly what Review is for, and a guard
            // reaching for `edit_content` would take the working verb away from
            // the mode that owns it.
            //
            // Re-asked here although `enabled_when` and `shown_when` both
            // carry it, for this file's standing reason: greying is a hint and
            // enforces nothing — a chord consults no condition at all.
            if !app.capabilities().author_markup {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "format-markup-style-declined reason=mode-cannot-author-markup".to_owned()
                });
                return;
            }
            let Status::Open(doc) = &app.status else {
                return;
            };
            // The parked target must still be the selection, and the
            // §12.5.3 lock must still be clear.
            //
            // Both are re-asked rather than trusted, and neither is reachable
            // by clicking: the control was drawn from this very selection one
            // frame ago. What IS reachable is a chord, and a frame in which the
            // canvas moved the selection between the ribbon's draw and this
            // dispatch. The engine refuses a locked annotation by name, so
            // without this the refusal would arrive in
            // `actions::apply`'s `Err` arm and say nothing to the operator —
            // which is the silent-decline class this project was founded on.
            //
            // It declines to the TRACE rather than to the status bar for
            // `format.delete`'s reason above: the sentence for a
            // locked mark is already on screen, in the Properties panel and on
            // the greyed control's own hover
            // (`text::panels::properties::markup_locked`), so inventing a
            // second wording here would be two statements of one refusal.
            let addressed = doc
                .selection
                .annot()
                .is_some_and(|a| a.target == target && !a.target.locked);
            if !addressed {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!(
                        "format-markup-style-declined id={id} reason=selection-moved-or-locked \
                         page={} annot={:?}",
                        target.page, target.id
                    )
                });
                return;
            }
            actions.push(crate::app::actions::Action::SetMarkupStyle {
                page: target.page,
                id: target.id,
                style: edit.into_style(),
            });
        }
        // ui-text-exempt: a panic message, read from a stack trace by whoever
        // adds an id to `handles` and forgets the arm. Never rendered.
        other => unreachable!("dispatch::format was handed `{other}`, which it does not claim"),
    }
}

/// **The ribbon's Delete, asked through the same function as the key.**
fn delete_the_selection(doc: &crate::app::state::OpenDoc, actions: &mut Vec<Action>) {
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
