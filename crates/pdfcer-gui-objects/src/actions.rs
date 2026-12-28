//! # `actions` — the verbs that change the marks on a page
//!
//! Geometry (move, delete, transform, paste, node edits), grouping, restack,
//! run split and merge, placed pictures and page content, and unsharing a
//! form. Each verb is one undoable command run through the application's edit
//! funnel, reached through [`Host`]; the application keeps only the routing
//! from its `Action` and a `const` [`Host`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objects/actions/vector.md`.

use pdfcer_annot::markup_note::MarkupNote;
use pdfcer_core::optimize::OptimizeError;
use pdfcer_core::text_edit::FormatError;
use pdfcer_edit_error::EditError;
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::shapepreview::ShapePreview;
use pdfcer_gui_funnel::Funnel;
use pdfcer_model::object::ObjId;
use pdfcer_vector::PageObjects;

use crate::provider::ObjectModelProvider;

mod deleteparts;
pub mod group;
mod groupform;
mod pagecontent;
pub mod picture;
mod restack;
mod runsplit;
pub mod strokestyle;
pub mod vector;
pub mod xobject;

/// The layer a new mark lands on, and the status sentence that says so.
pub struct DrawLayer {
    pub id: ObjId,
    pub receipt: String,
}

/// `(model, objects, leaves) -> (kept leaves, carried count)`.
pub type UncarriedFn = fn(&PageObjects, &[usize], Vec<usize>) -> (Vec<usize>, usize);

/// What the application lends these verbs.
///
/// The funnels run each edit as one undoable command (cancel the render,
/// bump the epoch, trace `{label} page= n=` or `{label}-refused`) and record
/// a decline; the rest are application pieces this crate cannot reach.
#[derive(Clone, Copy)]
pub struct Host {
    pub edit: Funnel<EditError>,
    pub optimize: Funnel<OptimizeError>,
    pub format: Funnel<FormatError>,
    /// The deleted objects' footprint, held on screen until the page re-renders.
    pub erased: fn(&ObjectModelProvider, &[usize]) -> Option<ShapePreview>,
    /// Drop the form parts a selected whole object already carries:
    /// `(kept, carried)`.
    pub uncarried: UncarriedFn,
    /// The active draw layer for a new mark; `Err` when it is hidden and the
    /// add was declined (already traced and recorded).
    pub draw_layer: fn(&OpenDoc, &str) -> Result<Option<DrawLayer>, ()>,
    /// The note a new stamp carries, signed by `author`.
    pub signed_note: fn(&str, Option<&str>) -> MarkupNote,
}

impl Host {
    /// Record why a verb changed nothing.
    fn decline(&self, why: Declined) {
        (self.edit.decline)(why);
    }
}

fn layer_id(layer: Option<&DrawLayer>) -> Option<ObjId> {
    layer.map(|l| l.id)
}
