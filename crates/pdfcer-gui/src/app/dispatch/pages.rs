//! # `app::dispatch::pages` — the Pages tab's command arms
//!
//! ## The seam
//!
//! `super`'s subject is *"a command id becomes an intent"* across the whole
//! ribbon. This file's is the **Pages tab's** share of it, and the two change
//! for different reasons: a new tab or a new dispatch convention touches the
//! parent, a new page verb touches this.
//!
//! It also mirrors a split that already exists one layer down —
//! `actions::pages` holds the page verbs' *bodies* for the same reason — so a
//! reader following `pages.rotate_left` from the ribbon to the document now
//! meets one named file at each layer instead of two general ones.
//!
//! ## What did NOT move, and why
//!
//! `page_operands` stays on `PdfcerApp` in [`super`]. It is the **operand
//! rule** — *which pages does a Pages command act on?* — and it is read by
//! arms on both sides of this split. Moving it here would put a shared rule
//! inside one of its consumers, which is the shape this project's own
//! `SelectionState::deletable_objects_on` comment refuses: *"a rule stated in
//! two places is a rule that drifts"*, and the drift here is destructive.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/pages.md`.

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::actions::pages::PageAction;
use crate::app::state::Status;

/// Whether this file owns `id`.
#[must_use]
pub(crate) fn handles(id: &str) -> bool {
    matches!(
        id,
        "pages.rotate_left"
            | "pages.rotate_right"
            | "pages.delete"
            | "pages.extract"
            | "pages.split"
            | "pages.move_up"
            | "pages.move_down"
            | "pages.resize"
            | "pages.crop"
            | "pages.bates"
            | "pages.header_footer"
            | "pages.bates_remove"
            | "pages.labels"
    )
}

/// Turn one Pages command into an intent.
pub(super) fn dispatch(app: &mut PdfcerApp, id: &str, actions: &mut Vec<Action>) {
    match id {
        // **Change the paper the picked sheets sit on.**
        //
        // The only arm here that opens a window rather than pushing an
        // `Action`, and it has to: the operator is being asked TWO questions,
        // and the second one is not a choice — it is whether he has understood
        // that a smaller sheet CROPS his drawing rather than shrinking it. See
        // `pdfcer_gui_pages::dialogs::page_size`, whose header carries the measurement.
        //
        // The operand list is resolved by the same `page_operands` every
        // other arm calls, and it is resolved BEFORE `app.dialogs` is borrowed
        // mutably — `page_operands` takes `&self` and returns an owned `Vec`,
        // so that borrow is over by the time the window is built. `status` and
        // `dialogs` are then two disjoint fields, which is the one shape the
        // borrow checker allows here and the reason this is written as field
        // access rather than as a method on `PdfcerApp`.
        "pages.resize" => {
            let Some(pages) = app.page_operands() else {
                return;
            };
            let Status::Open(doc) = &app.status else {
                // Unreachable: `page_operands` already returned `None` for a
                // closed document and traced why. Spelled out rather than
                // `unreachable!()`, because a panic-free binary must not depend
                // on another function's early return staying where it is.
                return;
            };
            app.dialogs.open_page_size(doc, &pages);
        }
        // **Hide the picked sheets' edges.** A window for the same reason as
        // `pages.resize`: four margins are a question, not a toggle.
        "pages.crop" => {
            let Some(pages) = app.page_operands() else {
                return;
            };
            let Status::Open(doc) = &app.status else {
                return;
            };
            app.dialogs.open_page_crop(doc, &pages);
        }
        // **Bates-number the picked sheets.** A window: the numbering is a
        // question, and its preview is the answer checked before committing.
        //
        // Not the shared operand rule: with nothing picked that rule means the
        // current sheet, and a Bates run defaults to the whole document. The
        // rail's pick is offered as the alternative scope.
        "pages.bates" => {
            let Status::Open(doc) = &app.status else {
                return;
            };
            let of = doc.pages.len();
            let picked: Vec<usize> = app
                .panels
                .selected_pages()
                .iter()
                .copied()
                .filter(|p| *p < of)
                .collect();
            app.dialogs.open_bates(&picked, of);
        }
        // **Header & footer.** The Bates scope rule: the whole document unless
        // two or more pages are picked in the rail.
        "pages.header_footer" => {
            let Status::Open(doc) = &app.status else {
                return;
            };
            let of = doc.pages.len();
            let picked: Vec<usize> = app
                .panels
                .selected_pages()
                .iter()
                .copied()
                .filter(|p| *p < of)
                .collect();
            app.dialogs.open_running(&picked, of);
        }
        // **Remove the stamped labels.** The Bates scope rule, with no window:
        // a rail pick of two or more pages, else the whole document.
        "pages.bates_remove" => {
            let Status::Open(doc) = &app.status else {
                return;
            };
            let of = doc.pages.len();
            let picked: Vec<usize> = app
                .panels
                .selected_pages()
                .iter()
                .copied()
                .filter(|p| *p < of)
                .collect();
            let pages = (picked.len() >= 2 && picked.len() < of).then_some(picked);
            actions.push(Action::Page(PageAction::RemoveBates { pages }));
        }
        // **Number pages.** The Bates scope rule, as the window's default range.
        "pages.labels" => {
            let Status::Open(doc) = &app.status else {
                return;
            };
            let of = doc.pages.len();
            let picked: Vec<usize> = app
                .panels
                .selected_pages()
                .iter()
                .copied()
                .filter(|p| *p < of)
                .collect();
            app.dialogs.open_labels(doc, &picked);
        }
        // ===============================================================
        // THE PAGE VERBS — one operand rule, shared by every arm below
        //
        // Each of these is reachable from the Pages tab, the page tile's
        // context menu and, for some, a chord. They must agree about what
        // they act on, which is what the operand rule below is for.
        //
        // # The operand is the panel's multi-select, asked for once
        //
        // `crate::panels::pages::ops::operands` is the single place that
        // rule is written down — the picked sheets when there are any, the
        // current page when there are none — and every arm below calls it.
        // That is `SelectionState::deletable_objects_on`'s precedent, and
        // it exists for the same reason: *two statements of a destructive
        // rule is one too many*.
        //
        // Note which selection is NOT read here.
        // `crate::panels::PanelsState::selected_pages` is the **page**
        // selection; `selection.any` and `doc.selection` are the **object**
        // one. `crate::panels::pages::select`'s header carries the table of
        // how they differ, and the consequence at this site is that no
        // `pages.*` command is gated on `selection.any` and none should be:
        // with nothing picked these act on the current page, which is a
        // defined answer and not a disabled state. No new `enabled_when`
        // condition is needed for a page verb, and adding one would turn a
        // defined answer into a dead control.
        //
        // # The arms route; they do not compute
        //
        // Each builds one `Action` from one pure function and pushes it.
        // The permutation arithmetic, the edge refusals and the operand
        // fallback are all in `ops`, under unit test, because index
        // arithmetic that looks obviously right and is off by one at the
        // boundary is exactly what a `match` limb cannot be reviewed for.
        // ===============================================================
        "pages.rotate_left" | "pages.rotate_right" => {
            // The id IS the operand, exactly as it is for the page-display
            // radio and the markup tools: one arm, one mapping, rather than
            // two arms that can come to disagree about which way round the
            // signs go. `-90` is anticlockwise, which is what `rotate-ccw`
            // draws and what `pdfcer_gui_textedit::text::commands::pages_rotate_left`
            // promises.
            let delta = if id == "pages.rotate_left" { -90 } else { 90 };
            if let Some(pages) = app.page_operands() {
                actions.push(Action::Page(PageAction::RotatePages { pages, delta }));
            }
        }
        "pages.delete" => {
            if let Some(pages) = app.page_operands() {
                actions.push(Action::Page(PageAction::DeletePages { pages }));
            }
        }
        // A window: which pages, their labels, and whether they leave this
        // document are questions. The operands are its starting range.
        "pages.extract" => {
            let Some(pages) = app.page_operands() else {
                return;
            };
            let Status::Open(doc) = &app.status else {
                return;
            };
            app.dialogs.open_extract_pages(doc, &pages);
        }
        // A window: the rule has no honest default. Pages picked in the rail
        // prefill *After pages*; the page on screen is not a pick.
        "pages.split" => {
            let picked: Vec<usize> = app.panels.selected_pages().iter().copied().collect();
            let Status::Open(doc) = &app.status else {
                return;
            };
            app.dialogs.open_split_pages(doc, &picked);
        }
        // **The two move verbs, and the one arm in this family that can
        // decline.**
        //
        // `move_order` returns a permutation or a refusal, and the refusal
        // is deliberate rather than an omission: `EditSession::reorder_pages`
        // would *accept* the identity permutation and return `Ok(())`
        // having recorded nothing, so handing it one would produce a
        // control the operator pressed that changed nothing, said nothing
        // and bumped no epoch. That is the defect class this project is
        // named after, so the engine is never asked a question whose answer
        // is "nothing".
        //
        // **These two refusals are traced and not yet worded**, which is a
        // gap rather than a decision: the surface for a worded decline is
        // `crate::app::status::decline`, and neither refusal has a variant
        // there. They carry *distinct* reason tokens so that closing the gap
        // is a mapping rather than an investigation — `at-the-edge` wants a
        // sentence naming the boundary, `nothing-to-move` one naming the
        // document.
        //
        // The two are traced separately because they are different facts
        // with different remedies — pick a different sheet, or there is
        // nothing to be done — and a reader of a trace from a machine they
        // cannot see should not have to guess which nothing happened. That
        // is the same rule `measure.finish` and `markup.finish` follow in
        // [`super::measure`] and [`super::markupnodes`].
        "pages.move_up" | "pages.move_down" => {
            use crate::panels::pages::ops::{MoveDirection, move_order};
            let direction = if id == "pages.move_up" {
                MoveDirection::Up
            } else {
                MoveDirection::Down
            };
            let Some(pages) = app.page_operands() else {
                return;
            };
            let count = match &app.status {
                Status::Open(doc) => doc.pages.len(),
                // Unreachable: `page_operands` returned `Some`, which it
                // only does for an open document with pages. Answered
                // rather than unwrapped because a panic in a dispatch arm
                // takes the operator's document with it.
                _ => 0,
            };
            match move_order(&pages, count, direction) {
                Ok(order) => actions.push(Action::Page(PageAction::ReorderPages { order })),
                Err(reason) => crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed.
                        "command-declined id={id} reason={} n={}",
                        match reason {
                            crate::panels::pages::ops::MoveRefusal::AtTheEdge => "at-the-edge",
                            crate::panels::pages::ops::MoveRefusal::NothingToMove =>
                                "nothing-to-move",
                        },
                        pages.len()
                    )
                }),
            }
        }
        // ui-text-exempt: a panic message, read from a stack trace by whoever
        // added an id to `handles` and not to this match. Never rendered.
        other => unreachable!("`handles` claimed {other} and this match does not"),
    }
}
