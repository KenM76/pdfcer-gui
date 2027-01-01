//! # `clipboard` — cut, copy, the two pastes, and duplicate
//!
//! The clipboard commands act on one of three operands — swept text, a form
//! field, or the selected annotations and page content — and this module is the
//! fork that decides which of them a keystroke is about. Every decline is said
//! on the bar and traced; nothing here changes the document except through the
//! actions it raises.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-clipverbs/clipboard.md`.

use crate::ospaste::pages::Paged;
use crate::{ospaste, snapshotclip};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::text::clipboard::ModeRefusal;
use pdfcer_gui_forms::fieldclip::PasteAs;
use pdfcer_gui_objectclip::clipboard::Clipped;

/// **Whether this module owns `id`.**
#[must_use]
pub fn handles(id: &str) -> bool {
    matches!(
        id,
        "edit.cut"
            | "edit.copy"
            | "edit.copy_as_vector"
            | "edit.cut_as_vector"
            | "edit.copy_snapshot_outlines"
            | "edit.copy_snapshot_text"
            | "edit.paste"
            | "edit.paste_duplicate"
            // Never touches the clipboard; it is here for the operand fork.
            | "edit.duplicate"
            // Another program's picture as a stamp: `ospaste::paste_stamp`.
            | "markup.paste_image_stamp"
    ) || ospaste::pages::handles(id)
}

/// Route one clipboard command. The answer is a new document for the caller to
/// open, from `file.new_from_clipboard` alone; every other command is done.
pub fn dispatch(
    status: &mut Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) -> Paged {
    match id {
        "edit.copy" | "edit.cut" => copy_or_cut(status, caps, ctx, id, actions),
        "edit.copy_as_vector" => {
            copy_as_vector(status, false);
        }
        "edit.cut_as_vector" => cut_as_vector(status, caps, id, actions),
        "edit.copy_snapshot_outlines" => {
            snapshotclip::copy_as(
                status,
                pdfcer_gui_prefs::prefs::snapshot::SnapshotForm::Outlines,
            );
        }
        "edit.copy_snapshot_text" => {
            snapshotclip::copy_as(
                status,
                pdfcer_gui_prefs::prefs::snapshot::SnapshotForm::KeepText,
            );
        }
        "edit.paste" => {
            let at = ctx.pointer_latest_pos();
            paste(status, caps, ctx, id, PasteAs::NewField, at, actions);
        }
        "edit.paste_duplicate" => {
            let at = ctx.pointer_latest_pos();
            paste(status, caps, ctx, id, PasteAs::Duplicate, at, actions);
        }
        "edit.duplicate" => duplicate(status, caps, id, actions),
        "markup.paste_image_stamp" => ospaste::paste_stamp(status, caps, ctx, id, actions),
        _ => return ospaste::pages::dispatch(status, caps, id, actions),
    }
    Paged::Done
}

/// **`edit.duplicate`** — a second copy of everything selected, offset,
/// **without using the clipboard**. `Ctrl+D`.
fn duplicate(status: &mut Status, caps: Capabilities, id: &str, actions: &mut Vec<Action>) {
    let Status::Open(doc) = status else {
        return;
    };
    let epoch = doc.edit_epoch;
    // A field is page content, so it takes the content gate, as its paste does.
    if doc.selected_field.is_some() {
        if !caps.edit_content {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("command-declined id={id} reason=mode-cannot-add-field")
            });
            pdfcer_gui_decline::record_mode_refusal(ModeRefusal::DuplicateField);
        } else if let Err(refusal) = pdfcer_gui_objectclip::fieldclip::duplicate(doc, actions) {
            pdfcer_gui_base::editdisclosure::record_note(
                epoch,
                pdfcer_gui_base::text::fieldclip::refusal(&refusal),
            );
        }
        return;
    }
    // Each half of the selection takes its own mode gate, as its paste does.
    let markup = doc.selection.annot().is_some();
    let content = !doc.selection.entries().is_empty();
    let refusal = if markup && !caps.author_markup {
        Some(("markup", ModeRefusal::DuplicateMarkup))
    } else if content && !caps.edit_content {
        Some(("content", ModeRefusal::DuplicateContent))
    } else {
        None
    };
    if let Some((what, why)) = refusal {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=mode-cannot-add-{what}")
        });
        pdfcer_gui_decline::record_mode_refusal(why);
        return;
    }
    let outcome = pdfcer_gui_objectclip::duplicate::duplicate(doc, actions);
    report_take(
        doc,
        pdfcer_gui_clipboard::text::clipboard::Took::Duplicated,
        outcome,
    );
}

/// `Ctrl+C` and `Ctrl+X`, through the operand fork: a laid snapshot box (Copy
/// only), swept text, a form field, then the selection.
fn copy_or_cut(
    status: &mut Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) {
    if id == "edit.copy" && snapshotclip::owns_copy(status) {
        snapshotclip::copy(status);
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let cutting = id == "edit.cut";
    // Cut is declined over swept text too: page text cannot be cut, and
    // cutting the object under it instead would be the wrong object.
    if pdfcer_gui_objectclip::clipboard::text_owns_the_chord(ctx, doc) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=text-owns-the-clipboard")
        });
        return;
    }
    if doc.selected_field.is_some() {
        copy_or_cut_field(doc, caps, ctx, id, actions);
        return;
    }
    // Copying is not authoring, so only a cut asks the mode.
    if cutting && !may_cut_selection(doc, caps, id) {
        return;
    }
    // Parts of a placed drawing go through the engine's form-scoped copy.
    let outcome = if let Some((page, leaves)) = pdfcer_gui_objectclip::formclip::leaves_only(doc) {
        if cutting {
            pdfcer_gui_objectclip::formclip::cut(ctx, doc, page, leaves, actions)
        } else {
            pdfcer_gui_objectclip::formclip::copy(ctx, doc, page, &leaves)
        }
    } else if cutting {
        pdfcer_gui_objectclip::clipboard::cut(ctx, doc, actions)
    } else {
        pdfcer_gui_objectclip::clipboard::copy(ctx, doc)
    };
    report_copy(doc, outcome);
}

/// Copy or cut the selected form field. A cut takes the content gate, as the
/// Delete key does: a field is part of the document, not a comment on it.
fn copy_or_cut_field(
    doc: &OpenDoc,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) {
    let cutting = id == "edit.cut";
    if cutting && !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=mode-cannot-remove-field")
        });
        pdfcer_gui_decline::record_mode_refusal(ModeRefusal::CutField);
        return;
    }
    let outcome = if cutting {
        pdfcer_gui_objectclip::fieldclip::cut(ctx, doc, actions).map(|_| ())
    } else {
        pdfcer_gui_objectclip::fieldclip::copy(ctx, doc).map(|_| ())
    };
    if let Err(refusal) = outcome {
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_base::text::fieldclip::refusal(&refusal),
        );
    }
}

/// Whether the mode may remove what is selected, saying so when it may not.
///
/// The gate follows what is selected, not the command: one gate for both would
/// let Review cut a line off a drawing.
fn may_cut_selection(doc: &OpenDoc, caps: Capabilities, id: &str) -> bool {
    let content = doc.selection.annot().is_none() && !doc.selection.is_empty();
    let allowed = if content {
        caps.edit_content
    } else {
        caps.author_markup
    };
    if !allowed {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "command-declined id={id} reason=mode-cannot-remove-{}",
                if content { "content" } else { "markup" }
            )
        });
        pdfcer_gui_decline::record_mode_refusal(if content {
            ModeRefusal::CutContent
        } else {
            ModeRefusal::CutMarkup
        });
    }
    allowed
}

/// Say what a copy or cut of the selection did not take, and whether it took
/// anything.
pub fn report_copy(
    doc: &OpenDoc,
    outcome: Result<Clipped, pdfcer_gui_base::refusals::clipboard::Refusal>,
) -> bool {
    report_take(
        doc,
        pdfcer_gui_clipboard::text::clipboard::Took::Copied,
        outcome,
    )
}

/// Say what a lift of the selection did not take, led by the gesture `took`,
/// and whether it took anything.
fn report_take(
    doc: &OpenDoc,
    took: pdfcer_gui_clipboard::text::clipboard::Took,
    outcome: Result<Clipped, pdfcer_gui_base::refusals::clipboard::Refusal>,
) -> bool {
    match outcome {
        Err(refusal) => {
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch,
                pdfcer_gui_clipboard::text::clipboard::refusal(refusal),
            );
            false
        }
        // A partial copy looks the same as a whole one, so it is said here, on
        // the status row and never on the pasted mark, which must draw exactly
        // as a saved one will.
        Ok(Clipped::Selection {
            left_behind,
            thin,
            in_form_left,
            ..
        }) if !left_behind.is_empty() || thin > 0 || in_form_left > 0 => {
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch,
                pdfcer_gui_clipboard::text::clipboard::partial(
                    took,
                    &left_behind,
                    thin,
                    in_form_left,
                ),
            );
            true
        }
        Ok(_) => true,
    }
}

/// Paste at `at`, a point in this window, for a selection another window
/// dropped here. `None` pastes at the viewport's centre.
pub fn paste_at(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    at: Option<egui::Pos2>,
    actions: &mut Vec<Action>,
) {
    paste(
        status,
        caps,
        ctx,
        "edit.paste",
        PasteAs::NewField,
        at,
        actions,
    );
}

/// `Ctrl+V` and `Ctrl+Shift+V`, landing at `pointer`, a point in this window.
///
/// `edit.paste_duplicate` over anything but a form field is the ordinary
/// paste: only a field has a second sense to duplicate into.
fn paste(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    mode: PasteAs,
    pointer: Option<egui::Pos2>,
    actions: &mut Vec<Action>,
) {
    let Status::Open(doc) = status else {
        return;
    };
    let local = pdfcer_gui_objectclip::clipboard::read(ctx);
    let clipped = pdfcer_gui_objectclip::clipshared::adopt(ctx, local.is_some()).or(local);
    if let Some(incoming) = ospaste::newer(ctx, clipped.is_some()) {
        ospaste::paste(status, caps, ctx, id, incoming, actions);
        return;
    }
    // Newer OS text or a picture wins over an attached file (above); an
    // attached file has no place on a page and is pasted from its panel.
    if pdfcer_gui_panels::attachments::clip::declines_page_paste(clipped.as_ref(), doc.edit_epoch) {
        return;
    }
    let (allowed, refusal) = paste_gate(clipped.as_ref(), caps);
    if !allowed {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=mode-cannot-paste-here")
        });
        pdfcer_gui_decline::record_mode_refusal(refusal);
        return;
    }

    let page = doc.view.page_index;
    // Computed once for every kind of clip, so all of them land in one place:
    // on the sheet the pointer is over, or at the view's centre when it is off
    // the canvas. `None`, before the canvas has drawn, falls back to an offset.
    let target = pdfcer_gui_canvas::zoom::last_frame(ctx).and_then(|f| {
        let canvas = f
            .map
            .to_page(pdfcer_gui_canvas::zoom::held_screen_point(pointer, &f));
        pdfcer_gui_base::viewer::canvas_to_pdf_space(canvas, doc.pages.get(f.page)?)
    });
    if matches!(clipped, Some(Clipped::FormField(_))) {
        paste_field(doc, ctx, mode, target, actions);
        return;
    }
    if let Err(refusal) = pdfcer_gui_objectclip::clipboard::paste(ctx, page, target, actions) {
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_clipboard::text::clipboard::refusal(refusal),
        );
    }
}

/// Whether the mode may paste `clipped`, and the refusal when it may not.
///
/// The gate follows what is on the clipboard, a paste having no operand on the
/// page. A mixed clip takes the stricter gate, being pasted as one act.
fn paste_gate(clipped: Option<&Clipped>, caps: Capabilities) -> (bool, ModeRefusal) {
    match clipped {
        Some(Clipped::Selection { count, .. }) if *count > 0 => {
            (caps.edit_content, ModeRefusal::PasteContent)
        }
        Some(Clipped::FormField(_)) => (caps.edit_content, ModeRefusal::PasteField),
        // An empty clipboard is refused by the mode too, where copying
        // something first would not help.
        _ => (caps.author_markup, ModeRefusal::PasteMarkup),
    }
}

/// Plant the copied form field, saying first when it brings a script: a field
/// in a calculation looks the same on the page as one that is not.
fn paste_field(
    doc: &OpenDoc,
    ctx: &egui::Context,
    mode: PasteAs,
    target: Option<pdfcer_gui_foundation::pagespace::PagePt>,
    actions: &mut Vec<Action>,
) {
    if pdfcer_gui_objectclip::fieldclip::carries_actions(ctx) == Some(true) {
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_base::text::fieldclip::brings_a_script().to_owned(),
        );
    }
    let page = doc.view.page_index;
    if let Err(refusal) =
        pdfcer_gui_objectclip::fieldclip::paste(ctx, doc, page, mode, target, actions)
    {
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_base::text::fieldclip::refusal(&refusal),
        );
    }
}

/// **`edit.copy_as_vector`** — put the page, or the selection on it, on the
/// operating system's clipboard as **editable geometry**.
/// Returns whether the selection, rather than the page, was placed. `cut`
/// picks the status sentence: the cut's, which says one Ctrl+Z restores it.
fn copy_as_vector(status: &Status, cut: bool) -> bool {
    let Status::Open(doc) = status else {
        return false;
    };
    let epoch = doc.edit_epoch;
    match pdfcer_gui_clipboard::place::copy_out(doc) {
        Ok(placed) => {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed. The FORMAT
                // NAMES go here and not on the status row: they are wire
                // identifiers a developer greps for, and an operator can act on
                // none of them.
                format!(
                    "clipboard-copy-out selection={} formats={}",
                    placed.selection,
                    placed.formats.join(",")
                )
            });
            let note = if cut && placed.selection {
                pdfcer_gui_clipboard::text::clipboard::cut_as_vector(placed.formats.len())
            } else {
                pdfcer_gui_clipboard::text::clipboard::copied_as_vector(
                    placed.selection,
                    placed.formats.len(),
                )
            };
            pdfcer_gui_base::editdisclosure::record_note(epoch, note);
            placed.selection
        }
        Err(refusal) => {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("clipboard-copy-out-refused reason={refusal:?}")
            });
            pdfcer_gui_base::editdisclosure::record_note(
                epoch,
                pdfcer_gui_clipboard::text::clipboard::copy_out_refusal(&refusal),
            );
            false
        }
    }
}

/// **`edit.cut_as_vector`** — [`copy_as_vector`] of the selected page
/// objects, then their delete, one undo step. Nothing is removed unless the
/// selection itself was placed.
fn cut_as_vector(status: &Status, caps: Capabilities, id: &str, actions: &mut Vec<Action>) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=mode-cannot-remove-content")
        });
        pdfcer_gui_decline::record_mode_refusal(ModeRefusal::CutContent);
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let page = doc.view.page_index;
    let objects = doc.selection.object_indices_on(page);
    if objects.is_empty() {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=no-objects-selected")
        });
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_clipboard::text::clipboard::cut_as_vector_needs_objects().to_owned(),
        );
        return;
    }
    if !copy_as_vector(status, true) {
        return;
    }
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("clipboard-cut-out page={page} objects={}", objects.len())
    });
    actions
        .push(pdfcer_gui_base::subactions::VectorAction::DeleteSelection { page, objects }.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids this module claims, and nothing adjacent.
    #[test]
    fn handles_the_six_and_not_the_registered_absence() {
        for id in [
            "edit.cut",
            "edit.copy",
            "edit.copy_as_vector",
            "edit.paste",
            "edit.paste_duplicate",
            "edit.duplicate",
        ] {
            assert!(handles(id), "{id} must route here");
        }
        assert!(
            !handles("edit.paste_in_place"),
            "a registered ABSENCE must not be claimed by a prefix rule"
        );
        assert!(!handles("file.copy_page_text"), "that is textcopy's");
        assert!(!handles("edit.delete"));
    }
}
