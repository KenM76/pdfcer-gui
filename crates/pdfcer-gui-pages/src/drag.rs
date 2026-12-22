//! Page drags in the Pages panel: where one would land, its caret, and its release.

use super::{PagesUi, SELECTION_MAT_PTS, ops};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::subactions::PageAction;

/// **Where a drag in flight would land**, resolved during the layout pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct DropTarget {
    /// The gap index the pointer is nearest, in [`ops`]' sense: `0` is before
    /// the first sheet, `page_count` is after the last.
    pub(super) gap: usize,
    /// The line to draw, in the scroll area's own coordinate space.
    pub(super) caret: egui::Rect,
    /// Whether releasing here would actually change the order.
    ///
    /// Computed by [`ops::drag_is_a_no_op`] against the operand set — the one
    /// place that rule lives, and the reason it is carried rather than
    /// recomputed at paint time is that the paint pass has no operand set: it
    /// runs after the borrow of `PagesUi` the grid needed.
    pub(super) lands: bool,
}

/// How thick the insertion caret is drawn.
const CARET_PTS: f32 = 2.0;

/// How much of the caret's colour survives when the drop would change nothing.
const CARET_DIMMED: f32 = 0.35;

/// Draw the insertion caret for a drag in flight.
pub(super) fn paint_caret(ui: &egui::Ui, drop: Option<&DropTarget>) {
    let Some(drop) = drop else {
        return;
    };
    let base = egui_shell::theme::Theme::canvas_selection_ink(ui.ctx());
    let colour = if drop.lands {
        base
    } else {
        base.gamma_multiply(CARET_DIMMED)
    };
    // A gap at the panel's edge (one column, or the last tile of a row) puts
    // the line on the clip boundary, where half its stroke is cut away. Pull
    // it inside the clip so the whole stroke shows.
    let inner = ui.clip_rect().shrink(CARET_PTS);
    let x = if inner.width() > 0.0 {
        drop.caret.left().clamp(inner.left(), inner.right())
    } else {
        drop.caret.left()
    };
    let caret = egui::Rect::from_x_y_ranges(x..=x, drop.caret.y_range());
    ui.painter().line_segment(
        [caret.left_top(), caret.left_bottom()],
        egui::Stroke::new(CARET_PTS, colour),
    );
    crate::diag::ui_rect_visible(
        // ui-text-exempt: trace region name, never displayed
        "panel-pages-drop-caret",
        caret.expand(CARET_PTS),
        ui.clip_rect(),
    );
}

/// **End a drag** — read the release, raise the reorder, clear the state.
pub(super) fn settle_drag(
    ui: &egui::Ui,
    doc: &OpenDoc,
    pages: &mut PagesUi,
    drop: Option<&DropTarget>,
    here: &crate::pagedrag::ActiveDocument,
    actions: &mut Vec<Action>,
) {
    let Some(drag) = crate::pagedrag::current(ui.ctx()) else {
        return;
    };
    // The cursor says the panel is carrying something. Set every frame of the
    // drag rather than once at the start: egui resolves the cursor per frame
    // from whatever asked most recently, so a request made at `drag_started`
    // would be overwritten by the next widget the pointer passed over.
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    if !ui
        .ctx()
        .input(|i| i.pointer.button_released(egui::PointerButton::Primary))
    {
        return;
    }
    // Ends the drag AND clears the landing, in one call, which is what stops
    // a landing sentence outliving the gesture that produced it by a frame.
    // See `pagedrag::end`.
    crate::pagedrag::end(ui.ctx());
    let _ = &pages;

    let page_count = doc.pages.len();
    let Some(target) = drop else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "pages-drag-release gap=none reordered=0".to_owned()
        });
        return;
    };

    // **The branch that makes this two features.**
    //
    // Released in the document the pages came from, this is the reorder it has
    // always been — one `reorder_pages`, one undo entry, nothing copied.
    //
    // Released anywhere else, it is a **copy into this document**, and the
    // source is left exactly as it was. `crate::app::actions::crossdoc` §2
    // carries the reason it is a copy rather than a move, which is that a move
    // would be two commands on two undo stacks and no single Ctrl+Z could
    // reverse it.
    if drag.source_slot != here.slot {
        copy_in(ui, drag, target, page_count, actions);
        return;
    }
    reorder(&drag, target, page_count, actions);
}

/// Raise the copy of a drag released in a document other than its source.
fn copy_in(
    ui: &egui::Ui,
    drag: crate::pagedrag::PageDrag,
    target: &DropTarget,
    page_count: usize,
    actions: &mut Vec<Action>,
) {
    let position = crate::pagedrag::insert_position(target.gap, page_count);
    // Sampled HERE, at the release, not at the press. Windows reads the
    // drag modifiers at the drop — which is why Explorer's cursor badge
    // changes under your hand as you press and release the key mid-drag —
    // and it is what lets an operator start a drag, read the caption, and
    // change their mind without letting go.
    let take = crate::pagedrag::wants_move(ui.ctx());
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed
            "pages-drag-release from-slot={} gap={} moving={} copied=1 take={}",
            drag.source_slot,
            target.gap,
            drag.pages.len(),
            u8::from(take),
        )
    });
    actions.push(Action::InsertPagesFromOpenDocument {
        source_slot: drag.source_slot,
        pages: drag.pages,
        position,
        take,
    });
}

/// Raise the reorder of a drag released in the document it came from.
fn reorder(
    drag: &crate::pagedrag::PageDrag,
    target: &DropTarget,
    page_count: usize,
    actions: &mut Vec<Action>,
) {
    match ops::drop_order(&drag.pages, page_count, target.gap) {
        Ok(order) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "pages-drag-release gap={} moving={} reordered=1",
                    target.gap,
                    drag.pages.len()
                )
            });
            actions.push(Action::Page(PageAction::ReorderPages { order }));
        }
        Err(refusal) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "pages-drag-release gap={} moving={} reordered=0 refusal={refusal:?}",
                    target.gap,
                    drag.pages.len()
                )
            });
        }
    }
}

/// Start a drag on `page_index`, capturing the operand set it carries.
pub(super) fn begin(
    ui: &egui::Ui,
    pages: &mut PagesUi,
    page_index: usize,
    current: usize,
    page_count: usize,
    here: &crate::pagedrag::ActiveDocument,
) {
    // A drag begins here, and it begins by settling the OPERAND SET.
    //
    // The same rule the context menu already follows
    // (`PageSelection::right_click`): a gesture's verbs must apply to the tile
    // the operator pointed at. Dragging a page that is not in the selection
    // means *"move this one"*, not *"move those other ones I picked earlier"* —
    // and a drag that silently carried a selection made three minutes ago on a
    // different part of the document would be the most surprising thing this
    // panel could do.
    pages.selection.right_click(page_index);
    // The operand set is CAPTURED HERE, not resolved at release;
    // `crate::pagedrag`'s header carries the argument in full.
    //
    // The one-line form: a drag that crosses into another document
    // springs a tab open on the way, and activating a tab clears this
    // panel's selection. Resolving at release would resolve against the
    // *target's* selection, or against nothing at all.
    let carrying = ops::operands(pages.selection.pages(), current, page_count);
    crate::pagedrag::begin(
        ui.ctx(),
        crate::pagedrag::PageDrag {
            source_slot: here.slot,
            origin: page_index,
            source_label: here.label.clone(),
            pages: carrying,
        },
    );
}

/// The pointer of a page or file drag in flight, and the page drag if it is one.
fn pointer(ui: &egui::Ui) -> Option<(egui::Pos2, Option<crate::pagedrag::PageDrag>)> {
    // **TWO drags reach this block, and they resolve the same geometry.**
    //
    // A page drag from a thumbnail (possibly in another document), and **a FILE
    // dragged in from Explorer** (`OPERATOR_REQUESTS.md` O67). They differ in
    // where the pointer comes from and in whether a gap can be a no-op; they do
    // not differ in what a gap *is*, so they share this code rather than
    // growing a second copy of the nearer-edge rule.
    //
    // The file drag's pointer comes from `pdfcer_gui_base::filedrag` because the
    // toolkit does not have one: `winit` discards the OLE drop point and no
    // mouse-move message arrives during a drag, so `pointer_latest_pos` is
    // stale from before the drag began. Its header carries the citation.
    match crate::pagedrag::current(ui.ctx()) {
        Some(drag) => ui.ctx().pointer_latest_pos().map(|p| (p, Some(drag))),
        // A file drag: still hovering, or landed this frame and not yet
        // claimed. Both use the same point, which is what stops the caret
        // an operator watched from being a promise the drop does not keep.
        None => (pdfcer_gui_base::filedrag::hovering(ui.ctx())
            || pdfcer_gui_base::filedrag::landed(ui.ctx()).is_some())
        .then(|| pdfcer_gui_base::filedrag::aim(ui.ctx()))
        .flatten()
        .map(|p| (p, None)),
    }
}

/// Where a drag over this tile would land, if the pointer is over it.
pub(super) fn resolve(
    ui: &egui::Ui,
    rect: egui::Rect,
    page_index: usize,
    here: &crate::pagedrag::ActiveDocument,
) -> Option<DropTarget> {
    // While a drag is in flight, every tile the pointer is over offers itself
    // as a landing boundary. The nearer vertical edge wins, which is what makes
    // a caret feel like it snaps to a gap rather than to a tile.
    let (pointer, drag) = pointer(ui)?;
    if !rect.expand(SELECTION_MAT_PTS).contains(pointer) {
        return None;
    }
    let after = pointer.x > rect.center().x;
    let gap = if after { page_index + 1 } else { page_index };
    // ONE spelling of the nearer-edge rule above, and one of the
    // no-op rule here. The file drag has no operands of its own in this
    // document, so every gap accepts it.
    let lands = drag.is_none_or(|d| {
        d.source_slot != here.slot || !ops::drag_is_a_no_op(&d.pages.iter().copied().collect(), gap)
    });
    let caret_x = if after { rect.right() } else { rect.left() };
    Some(DropTarget {
        gap,
        // Half the inter-tile spacing beyond the sheet on each side, so the
        // line sits IN the gap rather than on the sheet's own edge, where
        // it would read as a border the page had grown.
        caret: egui::Rect::from_min_max(
            egui::pos2(caret_x, rect.top() - SELECTION_MAT_PTS),
            egui::pos2(caret_x, rect.bottom() + SELECTION_MAT_PTS),
        ),
        // Two different questions, because a drop from ELSEWHERE is a
        // different verb from a drop from here — resolved above, where the
        // pointer is, because the answer depends on which drag this is.
        //
        // Within one document the drag is a reorder, and a reorder onto a
        // boundary inside its own operand run moves nothing —
        // `ops::drag_is_a_no_op` is the one place that rule lives.
        //
        // From another document, or from Explorer, it is a copy, and a
        // copy always lands: every gap is a legal place to put a sheet that
        // is not there yet, including the boundaries either side of a page
        // that happens to share an index with one of the operands. Asking
        // the no-op question of a cross-document drag would dim the caret
        // over exactly the pages the operator was aiming between.
        //
        // The set is built from the drag's own captured operands rather
        // than from `pages.selection`. They agree today — a drag starts by
        // selecting the tile it began on — and they would stop agreeing the
        // moment a drag could cross a document, because activating another
        // tab clears the selection and the caret would go dim over every
        // gap.
        lands,
    })
}
