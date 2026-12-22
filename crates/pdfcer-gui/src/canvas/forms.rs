//! # `canvas::forms` — filling a form **where it is drawn**
//!
//! The field model, the focus and the editors are `pdfcer_gui_forms::canvas`,
//! re-exported here. This module is the canvas's per-frame layer over them:
//! which tool and mode let a click fill or select, the field wash, spotlight
//! and authoring boxes, the signature tags, and the click and cursor read from
//! the pages this frame drew.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/canvas.md`.

pub use pdfcer_gui_forms::canvas::{
    Reveal, advance, boxes, click_at, editor, escape_spent, live_draft, placed, ring_takes_space,
    set_reveal, settle,
};

/// A button's rollover and down looks under the pointer.
pub(crate) mod looks;
/// The Edit-mode half: which field is selected, what its outline looks like,
/// and what a click means when a click is not a request to type. Split out
/// under R2; see its header for why the seam is real and not a cut.
mod selecting;
mod sigadjust;
mod sigtags;

/// Re-exported so the path `canvas::forms::right_click_hits_a_field` — which
/// `canvas::rightclick` and `panels::properties::formfield` both cite by name
/// — survived the R2 split unchanged.
pub use selecting::{band_select, right_click_hits_a_field};

use egui::Ui;

use crate::app::actions::Action;
use crate::app::actions::forms::FieldAction;
use crate::app::state::OpenDoc;
use crate::canvas::strip::{DrawnPage, PageView};
use crate::canvas::tool::CanvasTool;
use boxes::{BoxKind, WidgetBox, hit};

/// What the frame lets [`overlay`] do.
#[derive(Clone, Copy)]
pub(super) struct Gates {
    /// The armed tool.
    pub tool: CanvasTool,
    /// The mode edits content (Edit): a click selects a field rather than
    /// filling it.
    pub authoring: bool,
    /// The pick filter's Form fields row is on.
    pub fields: bool,
}

/// **The one entry point.** Read the click, draw the focused field's editor,
/// and raise whatever the operator asked for.
pub(super) fn overlay(
    ui: &mut Ui,
    doc: &OpenDoc,
    pages: &[PageView],
    drawn: &[DrawnPage],
    gates: Gates,
    actions: &mut Vec<Action>,
) {
    // Cleared FIRST, before any early return, so a flag set on a frame where
    // the canvas then stopped drawing cannot be read by a later frame's
    // Escape. The alternative — clearing it where it is read — leaves it set
    // on exactly the frames nobody reads it.
    let ctx = ui.ctx().clone();
    pdfcer_gui_forms::canvas::forget_escape(&ctx);
    let Gates {
        tool,
        authoring,
        fields,
    } = gates;

    // The pick filter's Form fields row off: no field is selected, filled or
    // drawn as a target, and a selected one is let go so no grip stays inert.
    if !fields {
        settle(&ctx, doc, actions);
        if doc.selected_field.is_some() {
            crate::diag::trace(|| "form-field-selected none".to_owned());
            actions.push(FieldAction::Select(None).into());
        }
        return;
    }

    // **IN EDIT MODE A CLICK SELECTS THE FIELD; ELSEWHERE IT FILLS IT.**
    //
    // The operator: *"when I click on an existing form field on the page its
    // properties should come up in our side pane for editing its
    // properties."*
    //
    // The split is by mode rather than by a modifier, and that is the
    // conventional model rather than an invention: every program that both
    // fills and authors forms — Acrobat above all — separates the two into
    // distinct activities, because the same click cannot both type a value and
    // select the box to rename it. pdfcer already has the vocabulary for that
    // separation and it is the mode selector, whose whole job is *what will
    // this program let me do*. Read and Review fill; Edit authors.
    //
    // What it costs, stated rather than hidden: **filling on the page is
    // not available in Edit mode.** That is the correct trade and it is
    // reversible in one line if it proves wrong, but it is a real change — an
    // operator who was filling a form in Edit mode drops to Review to go on
    // doing it, and every field remains fillable in the Forms panel in every
    // mode. The alternative — a modifier key — would make the commonest
    // gesture on this surface depend on a key nobody discovers.
    //
    // Note it is asked BEFORE `offer`. Selection is not filling and must not
    // inherit filling's gates: `fill_refusal()` is `Some` for a certified
    // document, where the operator may still legitimately want to look at what
    // a field IS. What it does share is `annotations_visible`, because a
    // hidden widget is one nobody can see to click.
    if authoring && !types_into_fields(tool) {
        settle(&ctx, doc, actions);
        if doc.annotations_visible() {
            let placed = placed(&ctx, doc);
            selecting::seeded_select(doc, &placed.targets, actions);
            selecting::select_click(&ctx, doc, pages, drawn, &placed.targets, actions);
            selecting::select_cursor(&ctx, pages, &placed.targets);
            // **DRAW THE BOXES THEMSELVES** — O209, *"when I am in edit
            // mode I can't see these boxes."*
            //
            // He is right and the cause was here: the wash that makes a form
            // field findable was drawn below this branch's `return`, so it
            // reached every mode *except* the one whose whole job is finding a
            // box in order to move or resize it. An authoring surface that
            // hides its own subject is not usable however well the selection
            // works underneath.
            //
            // `targets`, not `boxes`, and unconditional rather than gated on
            // the display option — `form_marks::authoring_boxes` carries both
            // arguments and why each is not the filling surface's answer.
            crate::canvas::form_marks::authoring_boxes(ui, pages, &placed.targets);
            // DRAW THE SELECTION. `OPERATOR_REQUESTS.md` **O53**.
            //
            // Nothing painted a selected form field. The click landed, the
            // action was raised, `doc.selected_field` was set, the Properties
            // panel filled in -- and **the canvas showed no change at all**.
            //
            // That is the largest part of his *"I can't select it on the
            // canvas to move or resize"*: a selection with no visible outline
            // is not a selection an operator can believe in, whatever the state
            // underneath says. They click, see nothing, and conclude the click
            // did not work -- which is the correct conclusion from the evidence
            // available to them.
            //
            // => A selection is a claim the program makes to the operator. If
            // it is not drawn, the claim was never made, and every capability
            // that depends on it is unreachable however well it works.
            //
            // The grips come with it, which is H7: `pressing::grabbable`
            // hands `widgetturn::offer`'s set for this selection, so the grips
            // are hit-tested whether or not they are painted -- and an
            // invisible target that steals a press is worse than a visible
            // control that does nothing.
            selecting::selection_overlay(&ctx, ui.visuals(), doc, pages, &placed.targets);
        }
        return;
    }

    if !offer(doc, tool) {
        // Whatever was focused, it is not focusable now: a certification
        // signature, a hidden annotation layer or another tool. Commit rather
        // than discard — see `settle`.
        settle(&ctx, doc, actions);
        return;
    }

    let placed = placed(&ctx, doc);
    looks::track(&ctx, doc, pages);
    let list = &placed.boxes;
    // FIRST, so the editor drawn below is the one Tab has just arrived at.
    // Asked before the empty-list return, so a press claimed on the frame an
    // undo removed the last field is consumed rather than left parked for a
    // later frame to act on.
    advance(&ctx, doc, list, actions);
    if list.is_empty() {
        sigtags::overlay(
            ui,
            pages,
            drawn,
            &placed.unsigned,
            &doc.hand_signed,
            actions,
        );
        let sheets = &doc.pages;
        sigadjust::overlay(
            ui,
            sheets,
            pages,
            drawn,
            &placed.unsigned,
            &doc.hand_signed,
            actions,
        );
        return;
    }

    // **THE FIELD WASH** — `OPERATOR_REQUESTS.md` O96, *"an option to shade
    // the form fields like acrobat does."*
    //
    // FIRST in this function, so every other overlay this module draws — the
    // focused editor, the selection outline, the grips — lands on top of it. A
    // wash painted last would sit over the caret and the text the operator is
    // typing, which is the one thing that must stay legible.
    //
    // Drawn here rather than by the page rasterizer, and that is what keeps
    // it inside rule 4: it is over the finished texture, so it reaches no
    // print, no export, no Save and no `render-page`.
    //
    // Gated on the preference only. `offer` above has already established
    // that this mode fills forms, that annotations are visible and that the
    // document is not certified — so a field that is not fillable here is a
    // field this function has already returned before reaching.
    crate::canvas::form_marks::shade(ui, doc, pages, list);

    // **THE SPOTLIGHT** — `OPERATOR_REQUESTS.md` O98. The field the Forms
    // panel is pointing at, outlined so the operator can see which box on the
    // page they are filling.
    //
    // After the wash and before everything else: it must sit *on* the shade
    // rather than under it, and *under* the focused editor's own caret and
    // text, which are what must stay legible.
    //
    // `crate::panel::spotlight` carries why this is a cursor rather
    // than a mark on the content, and quotes the panel header that named this
    // gap — and named it permitted — long before it was built.
    crate::canvas::form_marks::spotlight(ui, pages, list);
    // The red tags on unsigned signature boxes (O266). Their click is taken
    // here, before the fill click, though the two lists never overlap.
    let signing = sigtags::overlay(
        ui,
        pages,
        drawn,
        &placed.unsigned,
        &doc.hand_signed,
        actions,
    ) | sigadjust::overlay(
        ui,
        &doc.pages,
        pages,
        drawn,
        &placed.unsigned,
        &doc.hand_signed,
        actions,
    );

    // The focused field's editor FIRST, so that a click on another field is
    // seen by the editor it is leaving (as a focus loss, hence a commit)
    // before it is read as a request to focus something else.
    let maps: Vec<_> = pages.iter().map(|v| (v.page, v.map)).collect();
    let claimed = editor(ui, doc, &maps, list, actions);
    // …then the click, which may be the one that just closed that editor.
    if !claimed && !signing {
        click(&ctx, doc, (pages, drawn), list, actions);
    }
    cursor(&ctx, pages, list);
}

/// Whether this frame offers form filling at all — the two document-wide
/// gates, asked once. See the module header §5.
pub(crate) fn offer(doc: &OpenDoc, tool: CanvasTool) -> bool {
    offered_in(tool) && doc.annotations_visible() && doc.session.fill_refusal().is_none()
}

/// Whether the canvas draws signature tags this frame — the signing strip's
/// condition, so the strip never counts boxes the page will not let you click.
pub(crate) fn offers_signing(doc: &OpenDoc, tool: CanvasTool) -> bool {
    offer(doc, tool)
}

/// Whether this tool offers form filling at all.
#[must_use]
pub fn offered_in(tool: CanvasTool) -> bool {
    matches!(tool, CanvasTool::Select) || types_into_fields(tool)
}

/// Whether this tool is a text tool, whose click on a field fills it even
/// where the Select tool would select the field for authoring.
#[must_use]
pub fn types_into_fields(tool: CanvasTool) -> bool {
    matches!(
        tool,
        CanvasTool::Text | CanvasTool::TextEdit(crate::canvas::textedit::TextEditKind::Edit)
    )
}

/// Read a primary click on a page this frame drew, and hand it to the field
/// layer with its page-space point.
fn click(
    ctx: &egui::Context,
    doc: &OpenDoc,
    (pages, drawn): (&[PageView], &[DrawnPage]),
    list: &[WidgetBox],
    actions: &mut Vec<Action>,
) {
    let Some(pos) = ctx.pointer_interact_pos() else {
        return;
    };
    let Some(page) = drawn
        .iter()
        .find(|d| d.response.clicked_by(egui::PointerButton::Primary))
        .map(|d| d.page)
    else {
        return;
    };
    let Some(map) = pages.iter().find(|v| v.page == page).map(|v| v.map) else {
        return;
    };
    click_at(ctx, doc, (page, map.to_page(pos)), list, actions);
}

/// Set the pointer's shape over a fillable widget.
fn cursor(ctx: &egui::Context, pages: &[PageView], list: &[WidgetBox]) {
    let Some(pos) = ctx.pointer_latest_pos() else {
        return;
    };
    for view in pages {
        if !view.map.image_rect().contains(pos) {
            continue;
        }
        if let Some(widget_box) = hit(list, view.page, view.map.to_page(pos)) {
            ctx.set_cursor_icon(match widget_box.kind {
                BoxKind::Text { .. } => egui::CursorIcon::Text,
                _ => egui::CursorIcon::PointingHand,
            });
            return;
        }
    }
}

/// See `canvas/forms/tool_tests.rs` — a separate file under **R2**.
#[cfg(test)]
mod tool_tests;
