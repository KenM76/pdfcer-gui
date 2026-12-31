//! # `canvas::pressing` — **what a press would land on, and what it would mean**
//!
//! ## Why this is its own file
//!
//! Everything here answers one question — *if the primary button went down at
//! this point, right now, what would happen?* — and nothing here changes
//! anything. `canvas::interact`'s remaining sections advance a gesture, route a
//! click and paint; this one only looks.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/pressing.md`.

use egui::Pos2;
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect};

use crate::gesture::{self, PressMeaning};
use crate::tool::CanvasTool;
use crate::{annotdrag, annotnodes, handledrag, overlay, widgetdrag, zoom};
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::handles;
use pdfcer_gui_base::handles::Grip;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::{selectionidentity::SelectionLevel, selectionstate::SelectionState};

/// What the pointer may grab, and which grips that thing offers.
#[derive(Debug, Clone, Copy)]
pub struct Grabbable {
    /// The frame the grips are laid out in, in screen space, or `None` when
    /// nothing is grabbable.
    ///
    /// **A [`handles::GripFrame`] rather than a `Rect`** —
    /// `OPERATOR_REQUESTS.md` O147. A turned annotation's grips sit on the
    /// turned outline, and this is the one value the painter, the hit test and
    /// the cursor all read — so it is the only place the two frames can be
    /// distinguished without three surfaces re-deciding it independently, which
    /// is the failure H7 exists to prevent.
    ///
    /// Every producer below that has no orientation answers
    /// `GripFrame::Upright`, and every consumer that wants an axis-aligned
    /// extent calls [`handles::GripFrame::bounds`] — so nothing but a turned
    /// annotation takes a new code path.
    pub bounds: Option<handles::GripFrame>,
    /// Which grips it offers, because it has a verb behind each.
    pub offer: handles::GripSet,
    /// **Whether the box is a BOUNDING box or the subject itself** —
    /// `OPERATOR_REQUESTS.md` O72.
    ///
    /// `true` only for the last row of the table below: page **content**,
    /// whose box is `selection.outline_union()` and is therefore mostly empty
    /// space. `false` for a ce dimension, a markup annotation and a form
    /// field's widget, every one of which is a `/Rect` — for those three the
    /// rectangle **is** the object, and a press anywhere inside it genuinely
    /// lands on the thing.
    ///
    /// # What it is for
    ///
    /// The operator: *"Click and hold shouldn't select an object - it should
    /// allow me to draw a box around objects to select."*
    ///
    /// A marquee starts when a press finds no grip. `handles::grip_at` ends
    /// `bounds.contains(pointer).then_some(Grip::Move)`, so while anything is
    /// selected a press **anywhere inside its union bounding box** reads as a
    /// move. Select a title-block border — a hollow rectangle spanning the
    /// sheet — and that alone would put the marquee out of reach on the whole
    /// drawing, because every press is inside the box and none of them is on
    /// the object.
    ///
    /// ⇒ Where this is `true`, [`look`] confirms the press actually lands on
    /// a selected object before honouring `Grip::Move`. Where it is `false`
    /// nothing changes, which is why the flag exists rather than the check
    /// running unconditionally.
    pub content: bool,
    /// **Whether this box DESCRIBES the subject, and may therefore be
    /// stroked** — `OPERATOR_REQUESTS.md` O69.
    ///
    /// The operator: *"If we are at a point where we are showing the nodes in
    /// an editable state there shouldn't be a bounding box around the
    /// objects."*
    ///
    /// `true` for the three `/Rect` kinds — a ce dimension, a markup, a form
    /// field's widget — because their box **is** the object. `true` for page
    /// content at the **Object** rung, where the box is the thing selected.
    /// `false` at the **Part** and **Node** rungs, where the subject is a
    /// subpath or a set of anchors and the box is a bound around something the
    /// operator is working *inside*.
    ///
    /// # Three things it is deliberately NOT
    ///
    /// - **Not [`Self::content`].** That is `true` at every content rung
    ///   including Object, and answers a different question — *is this box
    ///   mostly empty paper?*, which decides whether a press on it is a move
    ///   (O72). No single boolean expresses both.
    /// - **Not a [`SelectionLevel`].** Three of the four rows of
    ///   [`grabbable`]'s table have no rung at all — an annotation is not on
    ///   the content ladder — so a rung field would force this function to
    ///   invent one for a markup.
    /// - **Not `offer.resize` in disguise.** A ce dimension offers no resize
    ///   (`rotate_only`) and a locked annotation offers nothing, and both keep
    ///   their outline. *"Draw the box iff you can scale it"* is not the rule,
    ///   and inferring it would break silently the day an inner rung gains a
    ///   grip.
    ///
    /// It exists here rather than being re-derived in the painter because
    /// [`grabbable`] already computes `at_object_rung`, uses it twice, and
    /// threw it away — and a second spelling of one predicate is the failure
    /// this module's own header condemns.
    pub outline: bool,
}

/// **Which handles a markup annotation of this `/Subtype` offers.**
pub fn markup_grips(subtype: &str) -> handles::GripSet {
    match subtype {
        STICKY_SUBTYPE => handles::GripSet::move_only(),
        // A link is a clickable area: it moves and takes a new size, and a
        // turned one would still be clicked through its upright `/Rect`.
        LINK_SUBTYPE => handles::GripSet::scale_only(),
        _ => handles::GripSet::all(),
    }
}

/// The `/Subtype` of a link.
const LINK_SUBTYPE: &str = "Link"; // ui-text-exempt: a PDF /Subtype name, never displayed

/// The `/Subtype` of a sticky note, whose marker is a fixed size.
const STICKY_SUBTYPE: &str = "Text"; // ui-text-exempt: a PDF /Subtype name, never displayed

/// [`Grabbable::bounds`] on the page, where a resize or a turn is measured: a
/// box a deep zoom makes millions of pixels wide keeps its edges there.
#[must_use]
pub fn page_bounds(
    ctx: &egui::Context,
    doc: &OpenDoc,
    map: &PageMapping,
    selection: &SelectionState,
) -> Option<PageRect> {
    if pdfcer_gui_measure::dimdrag::selected(doc, selection).is_some() {
        return selection.annot().map(|a| a.outline);
    }
    if let Some(bounds) = annotdrag::page_box(selection) {
        return Some(bounds);
    }
    if let Some(bounds) = widgetdrag::grab_box(ctx, doc) {
        return Some(bounds);
    }
    let bounds = overlay::page_grip_box(map, selection)?;
    let on_parts = selection.level() != SelectionLevel::Object;
    let margin = if on_parts {
        crate::anchormarks::ANCHOR_PX
    } else {
        0.0
    };
    Some(bounds.expand(f64::from(margin) / f64::from(map.zoom())))
}

/// What the pointer may grab, given what is selected.
#[must_use]
pub fn grabbable(
    ctx: &egui::Context,
    doc: &OpenDoc,
    map: &PageMapping,
    selection: &SelectionState,
) -> Grabbable {
    if let Some(bounds) =
        pdfcer_gui_measure::dimdrag::grab_box(doc, map, selection).map(handles::GripFrame::Upright)
    {
        // The rotate handle and NOT the eight. A ce dimension's extent is
        // its measurement, so `pdfcer-core` declines a scale by name and says it
        // will keep declining it; a rotation is an isometry, so the measured
        // value is identical either side of it by construction and turning one
        // is a legitimate drafting operation.
        //
        // `dimdrag::grab_box` is the gate, unchanged, and it answers `Some`
        // only for a kind whose *placement* drag can finish — Linear and
        // Perimeter. An **angular** or **circular** dimension therefore gets no
        // box and so no rotate handle either, although `rotate_dimension` would
        // accept one. That is this shell's gap rather than the engine's, and it
        // is inherited deliberately rather than patched around: widening the
        // box here would offer a MOVE gesture on a kind whose move cannot
        // commit, which is the "visible control, silently inert" failure
        // swapped for a different one. Filed as owed, not hidden.
        return Grabbable {
            bounds: Some(bounds),
            offer: handles::GripSet::rotate_only(),
            // A ce dimension's box IS its `/Rect`, not a bound around
            // scattered geometry. See `Grabbable::content`.
            content: false,
            // …and for the same reason it is stroked: the box is the object.
            outline: true,
        };
    }
    if let Some(bounds) = annotdrag::grab_box(map, selection) {
        // Everything. `resize_annotation` scales a markup and
        // `rotate_annotation` turns one, and the second is BETTER behaved
        // than the first rather than worse: a rotation composes into the
        // `/Matrix` a producer already wrote (§12.5.5 step (a)), so it works on
        // a stamp Acrobat made, where a resize has to refuse artwork pdfcer did
        // not draw. There is no distortion question and no confirmation step.
        //
        // `annotdrag::grab_box` answers `None` for a **locked** annotation
        // (§12.5.3 bit 8) and for a ce dimension, so neither reaches this arm —
        // a locked markup is offered no handles at all rather than nine that
        // the file forbids.
        // **…EXCEPT A STICKY NOTE, which is a fixed-size marker** —
        // `OPERATOR_REQUESTS.md` O155.
        //
        // `/Text`'s `/Rect` says WHERE it is, not HOW BIG: §12.5.6.4 makes it
        // behave as `NoZoom/NoRotate`, and §12.5.3 anchors it at the rect's
        // UPPER-LEFT corner — the corner `canvas::clicking` places it from. So
        // a corner drag is a gesture with no meaning and `resize_annotation`
        // refuses it by name, `EditError::ResizeFixedSizeMarker`.
        //
        // ⇒ Eight squares round it would be this project's own named failure,
        // *visible control, silently inert*: a control the operator can see,
        // aim at and drag, whose release the engine can only decline.
        //
        // ⚠ The subtype is read from the ENGINE's own `/Subtype`, carried on
        // the selection, rather than from a list of kinds maintained here. A
        // second copy of "which subtypes are fixed-size" is how the painter and
        // the hit test come to disagree; `GripSet`'s header carries that rule.
        let subtype = selection.annot().map_or("", |a| a.target.subtype.as_str());
        return Grabbable {
            bounds: Some(bounds),
            offer: markup_grips(subtype),
            // A markup annotation's box IS its `/Rect`.
            content: false,
            // The outline is drawn either way. A selected sticky with no
            // outline and no grips is indistinguishable from nothing being
            // selected, which is a worse answer than the inert handles.
            outline: true,
        };
    }
    if let Some(bounds) =
        widgetdrag::grab_box(ctx, doc).map(|r| handles::GripFrame::Upright(map.frame(r)))
    {
        // All nine upright; the rotate handle alone while the box stands at a
        // free angle, which `resize_widget` refuses. `canvas::widgetturn`.
        return Grabbable {
            bounds: Some(bounds),
            offer: pdfcer_gui_forms::canvas::widgetturn::offer(ctx, doc),
            // A widget's box IS its `/Rect`.
            content: false,
            outline: true,
        };
    }
    // ⚠ Every deeper rung gets `GripSet::default()` — no resize, no rotate —
    // while Delete now reaches all three rungs. `DEFECTS.md` D50.
    let at_object_rung = selection.level() == SelectionLevel::Object;
    let bounds = overlay::grip_box(map, selection).map(|b| {
        if at_object_rung {
            b
        } else {
            b.expand(crate::anchormarks::ANCHOR_PX)
        }
    });
    // **…AND NOT IN A MODE THAT CANNOT EDIT CONTENT** — O71.
    //
    // A content selection is reachable in Read: the ordinary pointer picks an
    // IMAGE there so it can be copied out of pdfcer. Everything
    // else about that selection is the same, and the grips must not be — every
    // one of them commits a geometry edit the mode forbids, so offering them
    // would draw eight controls whose drag the funnel then refuses.
    //
    // Read from `egui::Memory` rather than taken as a parameter, because this
    // function has four callers and only two of them hold a `Capabilities`.
    // `pdfcer_gui_base::modecapability::edit_content_now` publishes it for
    // exactly this kind of read — the same shape `canvas::tool` uses for the
    // armed tool, and for the same reason: the alternative is a fifth argument
    // threaded through two call chains to answer one boolean.
    let editable = pdfcer_gui_base::modecapability::edit_content_now(ctx);
    Grabbable {
        bounds: bounds.map(handles::GripFrame::Upright),
        offer: if at_object_rung && editable {
            handles::GripSet::all()
        } else {
            handles::GripSet::default()
        },
        // The one row where the box is a BOUND rather than the subject.
        // `overlay::grip_box` is `selection.outline_union()`, so on a CAD sheet
        // it is mostly empty paper. See `Grabbable::content`.
        content: true,
        // …and the box is stroked only at the OBJECT rung (O69). At the
        // Part and Node rungs the anchors are the picture and the box is
        // clutter drawn on top of them. Note this is the same boolean the two
        // lines above already turn on: the rung decides the grips, the move-box
        // inflation AND the outline, which is one decision with three
        // consequences rather than three decisions.
        outline: at_object_rung,
    }
}

/// **Does the press really land on something that is selected?** —
/// `OPERATOR_REQUESTS.md` O72.
#[allow(clippy::too_many_arguments)]
pub fn body_under(
    ctx: &egui::Context,
    doc: &OpenDoc,
    selection: &SelectionState,
    map: &PageMapping,
    page_index: usize,
    point: Pos2,
    pick: pdfcer_gui_base::pick::PickFilter,
    scope: crate::smartselect::Scope,
) -> bool {
    let page_point = map.to_page(point);
    let Some(hit) = doc.page_objects().and_then(|provider| {
        crate::input::topmost(&*provider, page_index, page_point, map, pick, scope)
    }) else {
        return false;
    };
    if !selection
        .entries()
        .iter()
        .any(|e| e.page == page_index && e.object == hit)
    {
        return false;
    }
    if selection.level() != SelectionLevel::Part || !crate::chunks::boxed(ctx, doc, hit) {
        return true;
    }
    match crate::chunks::under(doc, page_index, hit, page_point, map.tolerance()) {
        Some(part) => selection.selected_parts_on(page_index, hit).contains(&part),
        None => true,
    }
}

/// The pick filter [`body_under`] asks with.
fn pick_for_body() -> pdfcer_gui_base::pick::PickFilter {
    pdfcer_gui_base::pick::PickFilter::all()
}

/// Everything the frame learned by looking at where a press would land.
pub struct Press {
    /// The grip under the press origin, if any. `Grip::Move` for a press
    /// anywhere inside the (possibly inflated) selection box.
    pub grip: Option<Grip>,
    /// The Bézier handle under the press origin, as `(anchor, side)`.
    pub handle: Option<(usize, pdfcer_vector::Handle)>,
    /// Every drawn handle of the selected anchors, in canvas space.
    ///
    /// Carried out as well as used here, because the paint pass wants the same
    /// list and re-deriving it would mean a second `page_objects()` borrow and
    /// a second answer that could differ from this one.
    pub visible_handles: Vec<(usize, pdfcer_vector::Handle, PagePt)>,
    /// What a press means — the drag it would start, and whether a click has a
    /// meaning at all.
    pub meaning: PressMeaning,
}

/// Look at the pointer and answer what a press would do.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn look(
    ctx: &egui::Context,
    doc: &OpenDoc,
    selection: &SelectionState,
    map: &PageMapping,
    page_index: usize,
    screen_pos: Option<Pos2>,
    active_tool: CanvasTool,
    caps: Capabilities,
    pick: pdfcer_gui_base::pick::PickFilter,
) -> Press {
    // At an inner rung the move-hit box is INFLATED by an anchor mark's
    // width, and without it the outermost anchors of every path are undraggable.
    //
    // An anchor mark is centred on its point, so an anchor sitting on the
    // object's bounding box is half outside it — and `grip_at` answers `Move`
    // only for a press *inside* the box. Confining the eight scale grips to the
    // Object rung stopped them CLAIMING that press; this is the other half,
    // which makes the move claim it. The operator's version of the pair is
    // *"I can drag the middle points and not the end ones"*.
    // A selected ce dimension supplies its OWN move box, and it comes
    // first.
    //
    // `overlay::grip_box` derives its answer from the selection's cached
    // content outlines, which `select_annot` clears — an annotation is not
    // content and has nothing decomposed to cache. So over a selected dimension
    // it answers `None`, and without this row the press falls through to a
    // marquee: pressing on the dimension REPLACES the selection the operator
    // was trying to drag.
    //
    // `dimdrag::grab_box` is `Some` only for a dimension a placement drag can
    // actually finish, so no gesture is ever started that could not commit.
    let Grabbable {
        bounds: grip_box,
        offer,
        content,
        // Not read here — this function decides what a press MEANS, and
        // whether a box is stroked is a question for the painter. Named
        // rather than wildcarded so a fifth field has to be ruled on.
        outline: _,
    } = grabbable(ctx, doc, map, selection);
    let origin = ctx.input(|i| i.pointer.press_origin()).or(screen_pos);

    let grip = grip_box
        .zip(origin)
        .and_then(|(frame, p)| handles::grip_at_in(frame, p, offer));

    // **A press on empty paper inside the selection's BOUNDING box is not
    // a press on the selection** — `OPERATOR_REQUESTS.md` O72.
    //
    // The operator: *"Click and hold shouldn't select an object - it should
    // allow me to draw a box around objects to select."*
    //
    // A marquee already exists and is already the default meaning of a press
    // that finds no grip (`gesture::meaning`, `(None, None) => Marquee`). What
    // made it unreachable is one line in `handles::grip_at`:
    // `bounds.contains(pointer).then_some(Grip::Move)`. For page content
    // `bounds` is `selection.outline_union()` — a rectangle around scattered
    // geometry, mostly empty. Select a title-block border once, which on a CAD
    // sheet is a hollow rectangle spanning the drawing, and **every** press on
    // the sheet fell inside that box and became a move. The band could not be
    // started anywhere.
    //
    // ⇒ Where the box is a bound rather than the subject (`Grabbable::content`),
    // confirm the press really lands on something selected before honouring
    // `Grip::Move`. It does not, so the grip falls to `None`, and
    // `press_kind`'s existing `(None, None) => Marquee(Select)` arm runs. No
    // new gesture, no new state, no new arm to audit.
    //
    // # Only `Grip::Move`, never a resize grip and never Rotate
    //
    // Those eight-plus-one are **drawn**. The operator can see them, they sit
    // on the box's edges and corners, and a press on one is unambiguous — so
    // second-guessing it would break a gesture that is working. `Grip::Move`
    // is the only member of the set with no visible affordance of its own: it
    // is "anywhere inside", which is exactly why it is the one that can be
    // claimed by mistake.
    //
    // # And it is the same predicate `presspick::covers` asks
    //
    // Not a similar one. That guard exists to agree with this function, and its
    // own header records what happened the last time the two computed the same
    // answer separately — *"a second opinion computed differently here would
    // disagree with the gesture machine at the margins, and every disagreement
    // is a press that selects when it should have transformed."* So the check
    // lives in one exported function and both callers call it.
    let grip = match grip {
        Some(Grip::Move)
            if content
                && !origin.is_some_and(|p| {
                    body_under(
                        ctx,
                        doc,
                        selection,
                        map,
                        page_index,
                        p,
                        pick_for_body(),
                        // The same scope the click path resolves in — O70.
                        // Asking this question outside the operator's current
                        // container would answer about a different object from
                        // the one their next click will select.
                        crate::smartselect::scope(ctx, page_index),
                    )
                }) =>
        {
            None
        }
        other => other,
    };

    // **THE ANNOTATION UNDER THE ROTATE HANDLE, AND IT IS DERIVED FROM
    // `grip` RATHER THAN FROM A SECOND HIT TEST.**
    //
    // This is the whole guard against *a working gesture aimed at the wrong
    // verb*, which never looks broken from a chair because something moves.
    // `canvas::presspick` is exactly this shape: a `covers()` that asks its own
    // question about where the pointer was, testing the selection's **move
    // box** alone, misses the rotate handle, which sits OUTSIDE that box — so
    // a press on the handle selects the object underneath and the rotate
    // becomes a select-and-move.
    //
    // ⇒ **Nothing here asks a second question.** `grip` above came from
    // `handles::grip_at`, over `grabbable`'s box, with `grabbable`'s `GripSet`
    // — the same function, the same box and the same predicate the painter uses
    // (H7). If the handle was painted, this is `Some`; if it was not, this is
    // `None`. There is no third answer for the two to disagree about.
    //
    // And `grip` reads **`press_origin`**, not the current pointer, because
    // `origin` above does. That is this module's header rule and it is
    // load-bearing here in particular: egui does not call an interaction a drag
    // until the pointer has travelled a threshold, so by the frame it says so
    // the pointer is already ~20 pt from an 8 pt handle. A build that read the
    // live pointer would find `None` on every real rotate drag and the gesture
    // would fall through — to a marquee, which CLEARS the selection the
    // operator was trying to turn.
    //
    // The kind is carried through rather than re-derived downstream, so
    // `gesture::press_kind` routes on a variant the compiler makes it handle:
    // a markup goes to `rotate_annotation` and a ce dimension to
    // `rotate_dimension`, and the engine refuses the first verb a dimension by
    // name. `canvas::selection::annot::AnnotKind`'s header states why that
    // distinction lives in the type.
    let annot_rotate = (grip == Some(Grip::Rotate))
        .then(|| selection.annot())
        .flatten()
        .map(|annot| match annot.target.kind {
            pdfcer_gui_base::annotkind::AnnotKind::Markup => gesture::RotatableAnnot::Markup,
            pdfcer_gui_base::annotkind::AnnotKind::CeDimension => {
                gesture::RotatableAnnot::CeDimension
            }
        });

    // The provider is asked for only at an inner rung — `handledrag::visible`
    // returns empty above it — so the ordinary case pays one `entered_object()`
    // and one `subpath` check.
    let visible_handles = doc
        .page_objects()
        .zip(doc.pages.get(page_index))
        .map(|(provider, page)| handledrag::visible(selection, &provider, page, page_index))
        .unwrap_or_default();

    let handle = origin.and_then(|p| handledrag::at(&visible_handles, map, p));

    // What a press on a selected ce dimension landed on — a corner handle,
    // its body, or nothing.
    //
    // Sampled here with the other two hit tests so that a press has one meaning
    // decided in one place (this module's header), and resolved to a VALUE
    // rather than left as two booleans, so `gesture::press_kind` stays free of
    // geometry.
    //
    // A corner outranks the body, and it must: a handle sits ON the shape, so
    // every press that hits a handle also hits the body. Of the two readings,
    // the one the operator aimed at is the small square they can see.
    //
    // Cheap to ask — it answers `None` immediately unless an annotation is
    // selected and its sidecar record is a draggable kind.
    let dimension = origin.and_then(|p| {
        pdfcer_gui_measure::dimdrag::vertex_at(doc, map, selection, p)
            .map(gesture::DimensionPress::Vertex)
            .or_else(|| {
                pdfcer_gui_measure::dimext::grip_at(doc, map, selection, p)
                    .map(gesture::DimensionPress::Extension)
            })
            .or_else(|| {
                pdfcer_gui_measure::dimlabel::label_at(ctx, doc, map, selection, p)
                    .then_some(gesture::DimensionPress::Label)
            })
            .or_else(|| {
                // Asked of `dimdrag` directly rather than of `grabbable`'s
                // box, because the two answer different questions: `grabbable`
                // says *what may be grabbed* and this says *is the thing under
                // the pointer a ce dimension*. They coincide today and would
                // stop coinciding the moment anything else offered no grips.
                pdfcer_gui_measure::dimdrag::grab_box(doc, map, selection)
                    .filter(|b| b.contains(p))
                    .map(|_| gesture::DimensionPress::Body)
            })
    });

    // Which NODE of a selected markup shape the press landed on — the
    // operator's *"I also can't edit or delete nodes of a markup shape once it
    // is drawn."*
    //
    // Sampled here with the other hit tests so a press has one meaning decided
    // in one place (this module's header), and resolved to a VALUE rather than
    // left as a flag, because `gesture::press_kind` needs the index and must
    // stay free of geometry.
    //
    // It OUTRANKS both flags below, and `press_kind`'s own arm says so: a
    // node anchor sits on the shape, so every press that hits one also hits the
    // body, and a node at a corner is also under a resize grip. Of the three
    // readings the operator aimed at the small square they can see — the same
    // precedence the ce-dimension corner takes over its body twenty lines up.
    //
    // Cheap to ask — it answers `None` immediately unless a markup annotation
    // with editable geometry is selected, and the shapes with editable
    // geometry are `/Polygon`, `/PolyLine`, `/Line` and `/Ink`, whose anchors
    // are one per point of every stroke.
    // The hit test itself is one distance per anchor in screen space, so a
    // dense freehand mark costs a few hundred subtractions per press.
    // A text markup's end grips are answered second; they never coexist with
    // node anchors (`canvas::respan`'s header).
    let markup_node = origin.and_then(|p| {
        annotnodes::node_at(doc, map, selection, p)
            .or_else(|| crate::respan::grip_at(doc, map, selection, p))
    });

    // Whether the press landed inside a selected MARKUP annotation's own box.
    //
    // Sampled here with the other hit tests, resolved to a bool rather than
    // left for `press_kind` to compute, so that function stays free of geometry
    // — this module's stated contract. `annotdrag::grab_box` answers `None`
    // unless the selection is a markup this shell can actually move, so no
    // gesture is started that could not commit.
    let markup_body = origin.is_some_and(|p| {
        // The UPRIGHT bound, on the same argument `handles::grip_at_in`
        // makes about `Grip::Move`: this decides whether the press landed
        // *on the object*, and narrowing it to a turned quad would make a
        // turned mark harder to pick up than an upright one. The eight
        // squares moved into the turned frame; the body did not.
        annotdrag::grab_box(map, selection).is_some_and(|f| f.bounds().contains(p))
            || crate::itemgroup::Group::annots(selection).is_some_and(|g| g.body_at(map, p))
    });

    // Whether the press landed inside the selected FORM FIELD's box.
    //
    // Same shape as `markup_body` above and the same contract:
    // `widgetdrag::grab_box` answers `None` unless a widget is selected and
    // still present in the form, so no gesture is started that could not
    // commit. The target list it consults is cached on `(path, edit_epoch)`,
    // so asking every frame costs a map lookup rather than a form walk.
    // The pick filter's Form fields row off leaves a selected field's box
    // and grips to the press beneath them.
    let fields = pick.allows(pdfcer_gui_base::pick::PickClass::FormField);
    let widget_body = fields
        && origin.is_some_and(|p| {
            widgetdrag::grab_box(ctx, doc).is_some_and(|b| b.contains(map.to_page(p)))
                || crate::itemgroup::Group::fields(ctx, doc).is_some_and(|g| g.body_at(map, p))
        });

    // **A RESIZE GRIP IS NOT INSIDE THE BOX IT RESIZES.**
    //
    // `handles::grip_rects` centres each grip **on** a corner of the anchor
    // box, so half of every corner grip's live area is outside the box by
    // construction — `GRIP_SIZE_PX / 2 + GRIP_GRAB_SLACK_PX` = 6 pt of it — and
    // `handles::grip_bounds` pushes the whole anchor box further out again on a
    // small selection (O57). A press on that outer half answers `Some(Grip::NE)`
    // and `markup_body == false`. ⇒ These two flags exist so that
    // `gesture::press_kind`'s annotation and widget arms key on the **grip**
    // and never on the body.
    //
    // ⚠ Gated on the body alone, such a press falls through to the
    // `caps.edit_content` branch — **false in Review, the mode markup is
    // authored in** — and the gesture is eaten: no resize, no decline, no line
    // in the trace. It presents to the operator as *"an annotation can be
    // ROTATED and cannot be MOVED or RESIZED"*, and the surviving rotation is
    // what makes it hard to read: the rotate handle sits well clear of the box,
    // so it was never reachable through a body test and has its own arm keyed
    // on `grip == Some(Grip::Rotate)`, while the eight scale grips *look* as
    // though they are on the box. ⇒ **A control drawn at the edge of a
    // rectangle is not inside that rectangle**, and any gate that assumes it is
    // will pass every test written from a picture.
    //
    // `press_kind`'s content branch matches on `grip` directly with no body
    // test, so a content resize is not exposed to this at all.
    //
    // The ownership question — *whose* grip is this? — is answered by the same
    // two functions `grabbable` consults, in the same priority order, so a grip
    // cannot be attributed to a box that is not the one `grabbable` measured.
    let markup_grip =
        grip.is_some_and(handles::Grip::is_resize) && annotdrag::grab_box(map, selection).is_some();
    let widget_grip = fields
        && grip.is_some_and(handles::Grip::is_resize)
        && annotdrag::grab_box(map, selection).is_none()
        && widgetdrag::grab_box(ctx, doc).is_some();

    let meaning = gesture::press_kind(
        gesture::Press {
            tool: active_tool,
            grip,
            handle,
            dimension,
            annot_rotate,
            markup_node,
            markup_body,
            markup_grip,
            widget_body,
            widget_grip,
            zoom_armed: zoom::region_zoom_armed(ctx),
            sweeps_text: pick.allows(pdfcer_gui_base::pick::PickClass::Characters),
        },
        caps,
    );
    // An armed Continue path run makes every press a click and never a drag.
    let meaning = if crate::pathextend::active(ctx) {
        gesture::PressMeaning {
            drag: None,
            click: true,
        }
    } else {
        meaning
    };

    // **WHAT THIS PRESS WAS UNDERSTOOD TO BE.**
    //
    // Without this line a press on this canvas is **unobservable**. A failed
    // grip drag presents only as *"the drag committed nothing and declined
    // nothing"*, and nothing says what the press became instead — which leaves
    // the fault to be diagnosed by reading source, and reading source produces
    // confident wrong answers.
    //
    // ⇒ The inputs AND the outcome on one line, because the fault can be in
    // either and only the pair distinguishes them:
    //
    //   * `grip=none`            — the hit test missed: `handles::grip_at_in`,
    //                              or the box it was handed.
    //   * `grip=SE drag=Handle`  — a rung above Resize claimed it. The content
    //                              arm matches `(None, Some(grip))`, so
    //                              `handle` OUTRANKS `grip`, and on a
    //                              rectangle the corner node lies exactly
    //                              where the corner grip is.
    //   * `drag=Resize`          — read correctly; the fault is downstream in
    //                              `canvas::resizing` or the apply arm.
    //
    // `trace_changed`, not `trace`: this runs on every frame the pointer is
    // over the canvas, and an unconditional line would bury the interesting
    // transition under thousands of identical ones.
    //
    // Names, never `{:?}` — see `DragKind::name`.
    pdfcer_gui_base::diag::trace_changed(PRESS_SLOT, || {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "canvas-press grip={} handle={} markup_grip={} widget_grip={} \
             markup_body={} markup_node={} dimension={} annot_rotate={} zoom={} \
             drag={} click={}",
            grip.map_or("none", handles::Grip::name),
            u8::from(handle.is_some()),
            u8::from(markup_grip),
            u8::from(widget_grip),
            u8::from(markup_body),
            u8::from(markup_node.is_some()),
            u8::from(dimension.is_some()),
            u8::from(annot_rotate.is_some()),
            u8::from(zoom::region_zoom_armed(ctx)),
            meaning.drag.map_or("none", gesture::DragKind::name),
            u8::from(meaning.click),
        )
    });

    Press {
        grip,
        handle,
        visible_handles,
        meaning,
    }
}

/// Trace slot for the once-per-change press summary.
const PRESS_SLOT: &str = "canvas-press"; // ui-text-exempt: trace slot name, never displayed

#[cfg(test)]
mod o69_outline_tests {
    use super::*;
    use pdfcer_gui_base::handles::GripSet;

    /// **The four rows of `grabbable`'s table, and what each says about
    /// the outline** — `OPERATOR_REQUESTS.md` O69.
    #[test]
    fn the_outline_flag_is_not_the_content_flag_nor_the_grip_set() {
        // Page content at the OBJECT rung: the box is the subject, it is
        // stroked, and it is also a bound around scattered geometry.
        let object = Grabbable {
            bounds: None,
            offer: GripSet::all(),
            content: true,
            outline: true,
        };
        // Page content at an INNER rung: still a bound, no longer the subject.
        let inner = Grabbable {
            bounds: None,
            offer: GripSet::default(),
            content: true,
            outline: false,
        };
        // A ce dimension: the `/Rect` IS the object, so it is stroked — and it
        // offers no resize. This is the pair that proves `outline` is not
        // `offer.resize` in disguise.
        let dimension = Grabbable {
            bounds: None,
            offer: GripSet::rotate_only(),
            content: false,
            outline: true,
        };

        assert_eq!(
            (object.content, inner.content),
            (true, true),
            "`content` cannot distinguish the rungs — it is true at both"
        );
        assert_ne!(
            object.outline, inner.outline,
            "…and `outline` must, which is why it is a second flag"
        );
        assert!(
            !dimension.offer.resize && dimension.outline,
            "a ce dimension is stroked and offers no resize, so `outline` is not `offer.resize`"
        );
        assert!(
            !dimension.content && dimension.outline,
            "…and it is not `content` either: the two disagree here"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A STICKY NOTE IS OFFERED NO RESIZE GRIPS, AND EVERY OTHER MARKUP
    /// STILL IS** — `OPERATOR_REQUESTS.md` O155.
    #[test]
    fn a_sticky_note_gets_no_resize_grips_and_every_other_markup_still_does() {
        let sticky = markup_grips("Text");
        assert!(
            !sticky.resize,
            "★★★ a sticky note must be offered NO resize grips — its marker is a fixed size, so \
             a corner drag is a gesture with no meaning and the engine refuses it"
        );
        assert!(
            !sticky.rotate,
            "★★ …and no rotate handle either. `NoRotate` is in the same sentence as `NoZoom` in \
             the engine's own doc; `rotate_only` is the natural wrong guess here"
        );

        for other in [
            "Square", "Circle", "Polygon", "PolyLine", "Line", "Ink", "FreeText",
        ] {
            assert!(
                markup_grips(other).resize,
                "★★★ /{other} must keep its eight. A build that answered `move_only` for every \
                 subtype satisfies the two assertions above and silently removes the resize \
                 from every shape he draws"
            );
        }
    }

    /// The subtype is matched EXACTLY, not by prefix or case.
    #[test]
    fn freetext_is_not_caught_by_the_sticky_rule() {
        assert!(markup_grips("FreeText").resize);
        assert!(
            markup_grips("text").resize,
            "the match is case-sensitive, as /Subtype is"
        );
        assert!(!markup_grips("Text").resize);
    }
}
