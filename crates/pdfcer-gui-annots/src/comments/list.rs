//! The scrolling list of comment rows, and what the rows raised during one draw.

use pdfcer_model::object::ObjId;

use super::model::CommentRow;
use super::note::NoteDraft;
use super::{RowSink, reviewstate, row};
use pdfcer_gui_base::annotaction::AnnotAction;

/// The per-frame answers every row reads.
pub(crate) struct ListCtx<'a> {
    pub(crate) statuses: &'a reviewstate::Statuses,
    pub(crate) selected: Option<ObjId>,
    pub(crate) authoring: bool,
    pub(crate) deletable: bool,
    pub(crate) unreviewed: bool,
    pub(crate) epoch: u64,
}

/// What the rows raised and published during one frame's draw.
#[derive(Default)]
pub(crate) struct Outcome {
    /// Collected during the draw and applied after it — the actions-not-
    /// mutations discipline at its smallest, and the same shape
    /// `crate::panels::bookmarks` uses. One `Option`, not a `Vec`: two rows
    /// cannot be clicked in one frame, and a `Vec` would invite a future reader
    /// to push two navigations that would fight.
    pub(crate) go: Option<(usize, Option<ObjId>)>,
    /// The document verb one row raised, if any. One `Option` for the same
    /// reason `go` is one: two rows cannot be pressed in a single frame, and a
    /// `Vec` would invite a future reader to queue two edits that would each
    /// bump the epoch under the other.
    pub(crate) verb: Option<AnnotAction>,
    /// Whether the *Add note* region has been published this frame. See
    /// [`super::REGION_EDIT`]: one name, one row, and the first row is the only
    /// deterministic choice.
    pub(crate) published: bool,
    /// The status a row asked to RECORD, and whether the Record-status region
    /// has been published this frame. Two more scalars for `RowSink`'s reason:
    /// two rows cannot be pressed in one frame, and a `Vec` would invite a
    /// future reader to queue two edits that would each bump the epoch under the
    /// other. Kept beside `verb` rather than inside `RowSink` so this feature
    /// adds nothing to that struct — see `reviewstate::RowStatusCtx`.
    pub(crate) status_verb: Option<(ObjId, pdfcer_vector::annot_review::ReviewState)>,
    pub(crate) status_published: bool,
    /// The same, for the *Reply* control. See `RowSink::reply_published` for
    /// why it is a second flag rather than a second use of the first.
    pub(crate) reply_published: bool,
    /// Tallied through `RowSink` and published to the panel's own state after
    /// the draw — see `CommentsUi::writing_controls_drawn`.
    pub(crate) writing_controls_drawn: u32,
}

/// Draw the filtered rows; returns the selection the list is now scrolled to.
pub(crate) fn show(
    ui: &mut egui::Ui,
    rows: &[CommentRow],
    cx: &ListCtx<'_>,
    already: Option<ObjId>,
    draft: &mut NoteDraft,
    out: &mut Outcome,
) -> Option<ObjId> {
    let mut scrolled_to = already;
    egui::ScrollArea::vertical()
        .id_salt("comment-rows")
        .show(ui, |ui| {
            // The FILTERED rows. `last` is derived from the same vector the
            // loop walks, which is what stops a separator being drawn after
            // the final row when a filter has shortened the list — the kind of
            // off-by-one that looks like a rendering fault.
            let last = rows.len().saturating_sub(1);
            for (i, comment) in rows.iter().enumerate() {
                let is_selected = comment.id.is_some() && comment.id == cx.selected;
                // `push_id` per row, because two rows of the same subtype on
                // the same page would otherwise give their **Go to** buttons
                // the same egui id — which shows up as the wrong button
                // responding to a hover, the same collision
                // `crate::panels::bookmarks` keys its indent against.
                let response = ui
                    .push_id(i, |ui| one(ui, comment, cx, draft, out, is_selected))
                    .response;
                // Scrolled to on the frame the selection MOVES, and not while
                // it stands.
                //
                // `scroll_to_me` every frame would pin the list under the
                // operator's own scrollbar: they could not look at any other row
                // while a shape was selected on the canvas, which is a surface
                // fighting its user. `CommentsUi::scrolled_to` is what makes
                // this once-per-change rather than once-per-frame.
                if is_selected && already != cx.selected {
                    response.scroll_to_me(Some(egui::Align::Center));
                    scrolled_to = cx.selected;
                }
                if i != last {
                    ui.separator();
                }
            }
        });
    scrolled_to
}

/// One comment row and its review status, inside the row's own egui id.
fn one(
    ui: &mut egui::Ui,
    comment: &CommentRow,
    cx: &ListCtx<'_>,
    draft: &mut NoteDraft,
    out: &mut Outcome,
    is_selected: bool,
) {
    row(
        ui,
        comment,
        &mut RowSink {
            go: &mut out.go,
            verb: &mut out.verb,
            published: &mut out.published,
            reply_published: &mut out.reply_published,
            deletable: cx.deletable,
            deletable_stance: cx.authoring,
            writing_controls_drawn: &mut out.writing_controls_drawn,
        },
        draft,
        cx.epoch,
        is_selected,
    );
    // The review status, drawn INSIDE the same `push_id`
    // so its chooser gets the row's own egui id — two rows
    // of the same subtype on the same page would otherwise
    // share one, which shows up as the wrong menu opening.
    //
    // Below the comment rather than above it: a status is a
    // disclosure ABOUT the comment, and the panel's rule
    // that disclosures come first is about caveats that
    // change what you conclude from a LIST, not about ones
    // that qualify a single row.
    reviewstate::row_status(
        ui,
        comment,
        cx.statuses,
        reviewstate::RowStatusCtx {
            authoring: cx.authoring,
            unreviewed_asked: cx.unreviewed,
            published: &mut out.status_published,
            controls_drawn: &mut out.writing_controls_drawn,
            verb: &mut out.status_verb,
        },
    );
}
