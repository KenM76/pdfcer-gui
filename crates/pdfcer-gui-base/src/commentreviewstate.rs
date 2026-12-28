//! # `commentreviewstate` — the review-status values other crates carry
//!
//! The filter's status choice and the record verb's payload. Reading,
//! showing and recording a status is `pdfcer_gui_annots::comments::reviewstate`.

use pdfcer_model::object::ObjId;
use pdfcer_vector::annot_review::ReviewState;

/// **What the reviewer has narrowed the status to.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusChoice {
    /// Only comments carrying **no status at all**.
    Unrecorded,
    /// Only comments where some reviewer's current status is this exact
    /// `/State` string.
    Is(String),
}

/// **What `pdfcer_gui::app::actions::Action::RecordReviewState` carries** —
/// the comment to review, and the status to append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordStatus {
    /// The comment being reviewed — the `/IRT` target, and the **root** of the
    /// chain rather than whatever the engine ends up attaching to. See
    /// [`pdfcer_vector::annot_review::ReviewStateAdded::attached_to`]: a second status by
    /// the same author chains onto their first, and the engine does that walk.
    pub id: ObjId,
    /// The status to append — [`ReviewState`], the **closed** set pdfcer
    /// authors, as against the open set it reads.
    pub state: ReviewState,
}
