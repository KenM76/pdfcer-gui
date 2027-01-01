//! # `canvas::dragroute` — which of THREE move verbs one drag reaches
//!
//!
//! ## The seam is a subject, and it is the one this project got wrong
//!
//! One gesture — press inside the thing, drag it — reaches three different
//! engine verbs, and **which one is decided entirely by what is selected**:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/dragroute.md`.

use crate::{annotdrag, moving};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionstate::SelectionState;
use pdfcer_gui_foundation::pagespace::{PageRect, PageVec};
use pdfcer_gui_markuptools::markup::Phase;

/// The previews one move frame produced — at most one is `Some`.
#[derive(Default)]
pub struct Previews {
    /// A content move's canvas-space displacement.
    pub ghost: Option<PageVec>,
    /// Where a dragged markup would land, in canvas space.
    pub annot: Option<PageRect>,
    /// Where every member of a several-item drag would land, in canvas space.
    pub group: Vec<PageRect>,
    /// Where a dragged form-field box would land, in canvas space.
    ///
    /// A fourth field rather than sharing [`Self::annot`], even though the
    /// two are the same shape and can never both be `Some`. The painter reads
    /// each independently, and one rectangle whose meaning depends on which
    /// selection is live is a value the paint loop has to interrogate.
    pub widget: Option<PageRect>,
    /// **The selection's own geometry at its new position**, in page space
    /// (`OPERATOR_REQUESTS.md` O63).
    ///
    /// `None` on every rung `canvas::shapes` cannot draw honestly — a text run,
    /// an image, a form XObject, a page that will not decompose, a selection
    /// past the cap — in which case [`Self::ghost`]'s bounding outline is the
    /// whole answer, exactly as it was before this field existed.
    pub shape: Option<pdfcer_gui_base::shapepreview::ShapePreview>,
    /// The geometry to **hold** on screen after the gesture ends, until the
    /// page raster catches up (`OPERATOR_REQUESTS.md` O63).
    ///
    /// `Some` on exactly one frame per gesture: the one that raised the Action.
    /// [`Self::shape`] is `None` on that frame, so the two never both speak.
    pub hold: Option<pdfcer_gui_base::shapepreview::ShapePreview>,
    /// A ce dimension redrawn at its new placement, in page space.
    pub dimension: Option<Vec<(pdfcer_vector::Point, pdfcer_vector::Point)>>,
    /// The engine's bake of that dimension, drawn in place of
    /// [`Self::dimension`] whenever it can be.
    pub dimension_baked: Option<pdfcer_gui_measure::dimpreview::Baked>,
}

/// Everything one move frame needs that is not the delta.
pub struct Frame<'a> {
    /// The egui context, for the Shift filter.
    pub ctx: &'a egui::Context,
    /// The open document — consulted only by the ce-dimension branch, which
    /// has to scan the dimension model to answer at all.
    pub doc: &'a OpenDoc,
    /// What is selected. **This is what decides the verb.**
    pub selection: &'a SelectionState,
    /// The page on screen.
    pub page_index: usize,
    /// The decomposition, for the content branch. `None` at a rung that does
    /// not need one.
    pub provider: Option<&'a pdfcer_gui_base::objectprovider::ObjectModelProvider>,
    /// Whether Shift is held **this frame**.
    pub shift: bool,
}

/// Route one frame of a move drag to the verb the selection names.
///
/// See the module header for the ordering and for what the absence of the
/// third branch cost.
pub fn moved(
    frame: &Frame<'_>,
    delta: PageVec,
    phase: Phase,
    actions: &mut Vec<Action>,
) -> Previews {
    let &Frame {
        ctx,
        doc,
        selection,
        page_index,
        provider,
        shift,
    } = frame;
    let mut out = Previews::default();
    // SHIFT LOCKS THE MOVE TO ONE AXIS — once, above the fork
    // below, so both verbs get the same constrained delta from one
    // filter. `ui-conventions/drag-moves.md` D5.
    //
    // `shift` is THIS FRAME's modifier, not the press-time flag the
    // gesture machine carries. See `resizing::Frame::constrain` for why
    // those are two different facts that happen to read one key.
    let delta = pdfcer_gui_base::constrain::translate(ctx, shift, delta);
    // Two different verbs share one gesture, and the selection
    // decides which.
    //
    // A content move reaches `move_objects` / `move_nodes`; a ce
    // dimension reaches `place_dimension`, which changes only where the
    // dimension is DRAWN and cannot alter the number it prints. They
    // are the same gesture to the operator - press inside the thing,
    // drag it - and that is why they share `DragKind::Move` rather than
    // getting a mode or a modifier. See `canvas::dimdrag`'s header for
    // why placement, and not translation, is what dragging a dimension
    // means.
    //
    // Mutually exclusive by construction: the two annotation modules
    // answer only for an annotation selection and `moving::eligible`
    // only for content, so the `else` is a statement of that rather
    // than a precedence.
    //
    //
    // `dimdrag` answers for a ce dimension and `None` for everything
    // else -- so before `annotdrag` existed, an annotation selection
    // took this branch, got `None`, and the content branch below was
    // unreachable BY CONSTRUCTION. An operator pressed inside a stamp,
    // dragged it, let go, and nothing happened anywhere. The gesture
    // was consumed rather than declined, which is the worst of the
    // three possible outcomes: it reads as a broken program.
    //
    // => A fork whose branches can BOTH answer "not mine" needs a
    // third arm or an explicit decline. This one had neither for ten
    // days, and no test could see it -- every assertion about
    // annotations asked whether one could be selected, restyled or
    // deleted, and all three were true.
    if let Some(ghosts) = crate::itemgroup::Group::annots(selection)
        .and_then(|g| g.drag(delta, phase, doc.current_page(), actions))
    {
        out.group = ghosts;
    } else if selection.annot().is_some() {
        if let Some(placed) = pdfcer_gui_measure::dimdrag::drag(
            pdfcer_gui_measure::dimdrag::Frame {
                delta: doc
                    .current_page()
                    .and_then(|page| crate::moving::page_delta(delta, page))
                    .map(|d| (d.dx, d.dy)),
                complete: phase == Phase::Complete,
            },
            doc,
            selection,
            actions,
        ) {
            out.dimension = Some(placed.segments);
            out.dimension_baked = placed.baked;
        }
        // Ordered, not exclusive-by-guard, and the order is the
        // safe one: `dimdrag` is the NARROWER claim -- it answers only
        // for `AnnotKind::CeDimension` -- so asking it first and
        // falling through means a kind neither module claims moves
        // nothing rather than being moved by the wrong verb.
        //
        // `annotdrag::eligible` re-checks the kind rather than reading
        // "dimdrag said no", because a module that decided what it
        // handles from another module's refusal would be one rename
        // away from claiming everything.
        if out.dimension.is_none() {
            out.annot = annotdrag::drag(
                &annotdrag::Frame { delta, phase },
                doc.current_page(),
                selection,
                actions,
            );
        }
    // A FORM FIELD's box, and it needs its own top-level arm because a
    // widget is not an annotation selection.
    //
    // `canvas::selection::annot` excludes `/Widget` outright — *"the form field
    // surface owns it; a click there focuses an editor, and two owners of one
    // press is how a field becomes unfillable"* — so a selected widget lives on
    // `doc.selected_field` and the branch above never sees it. Before this arm
    // existed the press fell into the CONTENT branch below, where
    // `moving::eligible` found nothing and the gesture was eaten, which is the
    // same defect the annotation branch had for ten days and is why it was
    // looked for here.
    } else if doc.selected_field.is_some() {
        if let Some(ghosts) = crate::itemgroup::Group::fields(ctx, doc).and_then(|g| {
            let sheet = doc.pages.get(g.page);
            g.drag(delta, phase, sheet, actions)
        }) {
            out.group = ghosts;
        } else {
            out.widget = crate::widgetdrag::drag(
                &crate::widgetdrag::Frame { delta, phase },
                ctx,
                doc,
                actions,
            );
        }
    } else {
        let preview = moving::drag(
            delta,
            phase,
            selection,
            page_index,
            provider,
            doc.current_page(),
            actions,
        );
        out.ghost = preview.ghost;
        // O63: the selection's own geometry, moving with the pointer.
        //
        // Carried through unchanged. `moving::drag` decides whether there is one
        // — it is the only place that knows what the release will commit — and
        // this is a wire, not a decision.
        out.shape = preview.shape;
        // O63's third piece: the geometry to keep drawing after the gesture
        // ends, until the page raster carries the edit. `Some` on exactly one
        // frame per gesture — see `MovePreview::hold`.
        out.hold = preview.hold;
    }
    out
}
