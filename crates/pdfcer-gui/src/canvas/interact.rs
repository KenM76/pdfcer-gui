//! # canvas::interact — what the operator just did, and what happens as a result
//!
//! The **interaction** half of the canvas. [`super`] is the composition half:
//! it settles *where everything goes* — the scroll area, the strip of page
//! rectangles, the fit against this frame's viewport, the one screen⟷page map
//! — and hands the settled facts here in a single [`Frame`]. This file answers
//! the other question, and only that one: **what did the operator just do, and
//! what happens as a result?**
//!
//! Design and rationale: `docs/modules/pdfcer-gui/canvas/interact.md`.

use egui::{Key, PointerButton, Rect};
use egui_shell::HandlerToken;
use pdfcer_gui_forms::actions::FieldAction;

use crate::canvas::clicking;
use crate::canvas::gesture::{GestureOutcome, MarqueeIntent, Phase, PointerFrame};
use crate::canvas::input::{load_gesture, store_gesture};
use crate::canvas::tool::CanvasTool;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::canvastarget::CanvasTargetProvider;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::pick::PickFilter;
use pdfcer_gui_chrome::menuhost::MenuHost;

// The sibling modules this file wires together, imported as modules rather than
// as items so that every call below reads exactly as it did when it lived in
// `mod.rs` — `overlay::grip_box`, `zoom::arm_anchor`, `keys::canvas_keys` — and
// so the doc links above and below resolve to the same places they always did.
use super::{CANVAS_MARGIN, keys, markup, strip, textsel, tool, zoom};

/// The three facts about *this frame's canvas* that [`interact`] needs, and
/// that every part of it must agree on.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frame<'a> {
    /// The frame's ONE screen ⟷ canvas map, **for the page being acted on**.
    ///
    /// Every gesture, every hit test and every selection outline goes through
    /// this one. Phase 4 did not add a second: a strip shows several pages, but
    /// input is about exactly one of them, and which one is settled before this
    /// struct is built (see [`show`](super::show)).
    pub(super) map: PageMapping,
    /// One map per page this frame drew, for the **Find wash** — the single
    /// thing that is legitimately about pages other than the one being acted
    /// on, because a search describes the whole document and its hits have to
    /// land on the pages they are on.
    ///
    /// Exactly one entry under
    /// [`PageDisplay::Single`](pdfcer_gui_prefs::pagedisplay::PageDisplay::Single), and
    /// it is the same page `map` describes.
    pub(super) pages: &'a [strip::PageView],
    /// The scroll viewport, which is both the painter's clip rect and the
    /// region "is the pointer over the canvas?" is asked against.
    pub(super) clip: Rect,
    /// What the primary button means this frame.
    pub(super) tool: CanvasTool,
    /// **What the active mode lets this frame do to the document.**
    ///
    /// Beside `tool` rather than anywhere else because the two answer the same
    /// question from opposite ends: `tool` is what the operator armed, `caps`
    /// is what the mode they are in permits, and `gesture::press_kind` is the
    /// one function that reads both and decides what a press means. Sampled
    /// once per frame by [`show`](super::show), for the same reason `tool` is —
    /// a gesture means what it meant when it started, and a mode change
    /// mid-drag is handled by cancelling the drag, not by re-reading it here.
    pub(super) caps: Capabilities,
    /// **What the operator is allowing clicks to land on** — the
    /// selection filter (`OPERATOR_REQUESTS.md` O17).
    ///
    /// The fourth member of the sampled-once-per-frame set, and it belongs
    /// with `tool`, `caps` and `pen` for the same reason they belong with
    /// each other: `tool` is what the operator armed, `caps` is what the
    /// mode permits, `pen` is what it will look like, and this is what is
    /// worth pointing at. All four are read at the top of the frame, so a
    /// gesture means what it meant when it started.
    ///
    /// It composes with `caps` as an `AND` in one direction only: switching
    /// a class on here can never grant a capability the mode withholds.
    /// [`pdfcer_gui_base::pick`]'s header carries the argument for why those
    /// are two questions with two owners rather than one flag.
    pub(super) pick: PickFilter,
    /// **The operator's configured maximum zoom**, as a percentage — O24.
    ///
    /// The fifth member of the sampled-once-per-frame set, here for the same
    /// reason as the other four: a marquee-zoom's ceiling must be the one that
    /// was in force when the gesture started, not one re-read mid-drag.
    pub(super) max_zoom_percent: f32,
    /// The colour and width the next markup will be authored with.
    ///
    /// Beside `caps` and `tool` because it belongs to the same triple: `tool`
    /// is *what* the operator armed, `caps` is *whether* the mode permits it,
    /// and `pen` is *what it will look like*. All three are sampled once per
    /// frame and for the same reason — a gesture means what it meant when it
    /// started, so an operator who changes the pen mid-drag gets the pen they
    /// had when they pressed, not a stroke whose colour changed under them.
    ///
    /// It reaches the **preview** as well as the commit, which is the property
    /// that makes it worth threading rather than reading at commit time: the
    /// band drawn while dragging is the pen's real width at this magnification
    /// and the pen's real colour, so what the operator sees is what lands.
    pub(super) pen: pdfcer_gui_annots::markup::pen::Pen,
}

/// Read the frame's canvas gestures and keys, update the selection, draw it,
/// and return how many entries are selected (for the trace line) together
/// with any context-menu commands the operator invoked.
pub(super) fn interact(
    ui: &mut egui::Ui,
    doc: &mut OpenDoc,
    response: &egui::Response,
    frame_ctx: &Frame,
    host: Option<&MenuHost<'_>>,
    find: &pdfcer_gui_textedit::find::FindState,
    actions: &mut Vec<Action>,
) -> (usize, Vec<HandlerToken>) {
    // Destructured through the reference, so `map` stays a borrow — it is
    // handed on to the overlay and the probe, both of which take one.
    let Frame {
        map,
        pages,
        clip,
        tool: active_tool,
        caps,
        pick,
        max_zoom_percent,
        pen,
    } = frame_ctx;
    let (clip, active_tool, caps, pen) = (*clip, *active_tool, *caps, *pen);
    let ctx = ui.ctx().clone();
    let page_index = doc.view.page_index;

    // Out of the document for the duration of the frame's gesture — see this
    // function's docs. The `&mut doc` borrow ends on this line, which is what
    // lets the decomposition below be borrowed out of `doc` at all.
    //
    // Notice what is NOT here: no document token is compared, because none
    // exists. A selection belongs to the `OpenDoc` it is a field of, so a
    // different document is a different `OpenDoc` carrying its own empty one.
    // A page change is not a document change and neither is an edit — both
    // re-resolve at step 7. See `selection`'s invariant 3.
    let mut selection = std::mem::take(&mut doc.selection);
    // …and the **text** selection, out for the same duration and for exactly
    // the same borrow reason: the page's extraction is a `Ref` borrowed out of
    // this same `OpenDoc` (`OpenDoc::page_text`), so the value cannot be
    // mutated in place while the thing it is resolved against is being read.
    // Taken by value, put back at the bottom, and — like the object selection —
    // a frame that panicked between the two leaves an empty one rather than a
    // half-updated one.
    let mut text_selection = std::mem::take(&mut doc.text_selection);
    let mut gestures = load_gesture(&ctx);

    // ---- 1. the pointer, converted once ------------------------------
    //
    // `interact_pointer_pos` first: during a drag it keeps reporting even
    // after the pointer has left the widget, which is exactly the case a
    // rubber-band dragged off the page depends on. `pointer_latest_pos` is
    // the hover fallback, which is what the grip cursor needs.
    let screen_pos = response
        .interact_pointer_pos()
        .or_else(|| ctx.pointer_latest_pos());
    crate::canvas::inkhover::frame(
        &ctx,
        doc,
        page_index,
        response.hover_pos().map(|p| map.to_page(p)),
        map.page_vec_to_screen(egui::Vec2::X).x,
    );
    let shift = ctx.input(|i| i.modifiers.shift);
    // Ctrl, read beside Shift — `OPERATOR_REQUESTS.md` O104. It means "take
    // this OUT of the selection", for a click and for a band; the argument for
    // that spelling lives with the mechanism, in `canvas::marquee::Combine`.
    //
    // `modifiers.command`, not `.ctrl`: on Windows they are the same key and on
    // macOS `command` carries this meaning, which is what the rest of the crate
    // already reads.
    let ctrl = ctx.input(|i| i.modifiers.command);
    // Escape is read whatever the tool is: a hand-tool frame still has to be
    // able to abandon a drag the previous tool left in flight, and it is still
    // the ladder's key when there is no drag. See this function's header.
    // typing-guard-exempt: this is `does a WIDGET hold Escape`, not `is anybody
    // composing`. A canvas draft must still let Escape reach the gesture ladder,
    // which is what abandons the draft — see `canvas::keys`' entry guard.
    let cancel = !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(Key::Escape));
    let frame = if active_tool.pans_with_primary() {
        PointerFrame {
            cancel,
            ..PointerFrame::default()
        }
    } else {
        PointerFrame {
            // `..._by(PointerButton::Primary)` throughout: the bare forms are
            // button-agnostic, and the middle button is the pan. See `gesture`.
            drag_started: response.drag_started_by(PointerButton::Primary),
            dragging: response.dragged_by(PointerButton::Primary),
            drag_stopped: response.drag_stopped_by(PointerButton::Primary),
            clicked: response.clicked_by(PointerButton::Primary),
            double_clicked: response.double_clicked_by(PointerButton::Primary),
            // The third click of a triple — a text selection's "take the whole
            // line" gesture. egui counts clicks and reports `is_double()` and
            // `is_triple()` as `count == 2` and `count == 3`, so this and the
            // line above are mutually exclusive on any one release and nothing
            // downstream has to order them.
            triple_clicked: response.triple_clicked_by(PointerButton::Primary),
            pos: screen_pos.map(|p| map.to_page(p)),
            // Where the button actually went down, through the frame's ONE
            // map. Without it every drag begins wherever the pointer had got to
            // by the frame egui called it a drag — measured at 94 page points
            // on an A1 sheet. See `gesture::PointerFrame::press_origin`.
            press_origin: ctx
                .input(|i| i.pointer.press_origin())
                .map(|p| map.to_page(p)),
            shift,
            // Escape reaches the gesture machine BEFORE it reaches the ladder,
            // so a drag in flight can abandon itself. The machine consumes the
            // key only if there was a drag to abandon, and says so by returning
            // `Cancelled` — which is what step 6 passes on to `canvas_keys`.
            cancel,
        }
    };

    // ---- 2. what a press would land on -------------------------------
    //
    //
    // Its header carries the **precedence** — handle, then anchor, then grip,
    // then the selection body — and the three separate defects that taught it.
    // That rule is the single most bug-prone thing on this canvas and it now
    // lives in one place with its own reasoning beside it.
    // **1b. A press on an unselected object selects it.**
    //
    // Moved to `canvas::presspick` under R2 on 2026-08-27, and it is a real
    // seam rather than a convenient cut: `canvas::pressing`'s header opens with
    // *"changes nothing"*, and this step changes the selection. Putting a
    // mutation inside the module whose contract is that it only looks would
    // have made that contract false the day someone relied on it.
    //
    // Its header carries the operator's report, the four gestures it must not
    // disturb, and why this is nine statements rather than a new `DragKind`.
    crate::canvas::presspick::at_press(
        &ctx,
        response,
        doc,
        &mut selection,
        map,
        page_index,
        active_tool,
        caps,
        *pick,
        // The click's own modifier: a press that replaced the selection would
        // leave the click's toggle to take the object straight back out.
        shift || ctrl,
    );

    let press = crate::canvas::pressing::look(
        &ctx,
        doc,
        &selection,
        map,
        page_index,
        screen_pos,
        active_tool,
        caps,
        *pick,
    );
    let hovered_grip = press.grip;
    let press_kind = press.meaning;

    // ---- 3. advance the gesture --------------------------------------
    //
    // 3a. The freehand trail's whole lifetime, in one line — and it is read
    // **before** the machine advances, which is the load-bearing half.
    //
    // `canvas::markup::ink` keeps the pointer trail of an in-flight `/Ink` drag
    // in `egui::Memory`, and it deliberately does **not** clear it on an event.
    // A drag ends four ways — released, Escaped, interrupted by focus loss,
    // interrupted by the space bar borrowing the hand — and only the first two
    // are events anything could hook; the other two would leave a stale trail
    // that the operator's next stroke would begin by joining onto.
    //
    // So the trail is DERIVED from the gesture machine's own answer, exactly as
    // `canvas::tool` derives the space-bar hand rather than storing it: it exists
    // while `active()` says a freehand markup drag is in flight, and there is no
    // restore step to miss.
    //
    // **Before `update`, not after, and the difference is the whole stroke.**
    // `update` clears its own `drag` on the frame it reports `Complete`, so an
    // `active()` read *afterwards* answers `None` on exactly the frame the
    // release arrives — the trail would be discarded a few lines before the arm
    // that commits it, and every stroke would author the two points egui happened
    // to report on that last frame. **Measured on the real binary before the
    // ordering was fixed: `markup-commit kind=Ink raw=2 kept=2` for a drag the
    // harness walked in eight increments.** Read first, the answer is the state
    // the *previous* frame left, which is what "is a stroke in progress?" means.
    //
    // It costs one `Id` lookup on frames where no trail exists, which is every
    // frame nobody is drawing on. See `markup::ink` §2.
    markup::ink::sync(&ctx, gestures.active());

    let outcome = gestures.update(frame, press_kind);

    // ---- 4. the decomposition, only if something this frame does needs one -
    //
    // **THE QUESTION IS NOT ASKED HERE ANY MORE**, and moving it out was
    // the fix rather than a tidy-up. What stood on these lines was a
    // hand-maintained `matches!` over `GestureOutcome`, and that list had been
    // the defect **four times** — `Resize`, `Handle` and `DimensionVertex` each
    // shipped needing the model and not asking for it, and then the **Delete
    // key** did, which no list of gesture outcomes could ever have covered
    // because a keystroke is not a gesture. `canvas::modelneed` owns the
    // question now: its gesture half is an exhaustive match (a new variant is a
    // compile error), its keyboard half is the term this file could not
    // express, and its header carries all four incidents and the 531 ms
    // measurement that decided how narrow the keyboard term should be.
    //
    //
    // Not "if a resolve needs one" — see step 6 for why the resolve's build
    // has to happen after the keys rather than before them.
    //
    // ⚠ The Delete term is read with `key_pressed`, which does NOT consume, so
    // `keys::canvas_keys` below still sees the same keystroke. Reading it here
    // asks a question about the frame; it does not answer it.
    let (delete_pressed, secondary_clicked) = (
        ctx.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)),
        response.secondary_clicked(),
    );
    let arrow_pressed = ctx.input(|i| {
        [
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
        ]
        .into_iter()
        .any(|key| i.key_pressed(key))
    });
    let needs_targets = crate::canvas::modelneed::Need {
        outcome: &outcome,
        secondary_clicked,
        measure_armed: active_tool.measure_kind().is_some(),
        delete_pressed,
        arrow_pressed,
        tab_claimed: pdfcer_gui_forms::tabnav::pending(
            &ctx,
            pdfcer_gui_forms::tabnav::Scope::Object,
        ),
        selection: &selection,
    }
    .wanted();
    // Drop a held preview that has stopped being live — the raster caught up,
    // the edit was refused, or the backstop fired.
    //
    // Placed ABOVE the provider borrow deliberately, and it is not a style
    // choice: `page_objects()` returns a `Ref` that lives until `drop(targets)`
    // a few hundred lines below, and nothing may take `&mut doc` while it is
    // held. Every mutation of the document in this function is either above
    // this borrow or below that drop, and the two O63 calls follow the same
    // rule — `hold_preview` waits until after it.
    doc.retire_held_preview();
    let mut targets = if needs_targets {
        doc.page_objects()
    } else {
        None
    };

    //
    let mut pv = crate::canvas::previews::Slots::default();
    // The one preview value that does NOT live in `pv`, because it does not
    // belong to this frame: it is handed to the document to keep on screen
    // until the raster catches up. Parked here and applied after
    // `drop(targets)`, since taking `&mut doc` inside the match is impossible
    // while the provider `Ref` is alive.
    let mut hold_after_drop: Option<crate::canvas::shapes::ShapePreview> = None;
    let mut snapshot_after_drop = None;
    // **R9's other half: a shape with no nodes says so.** `Pass 255.0`.
    //
    // A rectangle, an ellipse and a text mark draw no node anchors (a freehand
    // mark did too, until `pdfcer-core` `Pass 278.0` gave it point verbs),
    // which is what R9 requires of an unavailable capability — and is also
    // exactly what a build that forgot to draw them renders. The operator cannot tell
    // those apart by looking, so the absence is stated in words at the moment
    // they ask for it: the frame after they arm the Points tool. It fires once
    // per (shape, tool) change and not per frame; `annotnodes` owns that guard
    // and its header carries the argument.
    crate::canvas::annotnodes::explain_unreshapable(&ctx, doc, &selection, actions);
    match outcome {
        // A click is EITHER a measure pick or a selection, never both.
        //
        // The branch is on the armed tool rather than on a capability, and the
        // two are mutually exclusive by construction: there is one armed tool
        // per frame, so there is no ordering here for a future reader to get
        // wrong and no state in which a click both places a dimension and
        // replaces the selection.
        GestureOutcome::Click {
            point,
            shift,
            double,
            triple,
        } => clicking::click(
            clicking::Frame {
                ctx: &ctx,
                doc,
                page_index,
                map,
                targets: targets.as_deref(),
                active_tool,
                caps,
                pick: *pick,
                pen,
                point,
                shift: shift || ctrl,
                double,
                triple,
                delete_point: ctrl && ctx.input(|i| i.modifiers.alt),
            },
            &mut selection,
            &mut text_selection,
            actions,
        ),
        GestureOutcome::Marquee {
            rect,
            crossing,
            shift,
            intent: MarqueeIntent::Select,
            phase: Phase::Complete,
        } => {
            let combine = crate::canvas::marquee::mode(shift, ctrl);
            crate::canvas::marquee::on_release(
                &ctx,
                doc,
                targets.as_deref().map(|t| t as &dyn CanvasTargetProvider),
                page_index,
                crate::canvas::marquee::Band {
                    rect,
                    crossing,
                    combine,
                },
                &mut selection,
            );
            crate::canvas::annotband::band_select(
                doc,
                &caps,
                pick,
                page_index,
                (rect, crossing),
                combine,
                &mut selection,
            );
            crate::canvas::forms::band_select(
                &ctx,
                doc,
                &caps,
                pick.allows(pdfcer_gui_base::pick::PickClass::FormField),
                crate::canvas::forms::types_into_fields(active_tool),
                page_index,
                (rect, crossing),
                (crate::canvas::marquee::merge(combine), combine.label()),
                actions,
            );
        }
        // The same rubber band, released with the other intent. **The
        // selection is not touched** — not cleared, not replaced, not even
        // read: a navigation gesture that rearranged the selection would break
        // the invariant this whole stage is accountable for, and the way to not
        // break it is to have no line of code here that could. `zoom_to_rect`
        // takes the band in canvas space, which is the space it already
        // arrived in.
        //
        // Disarmed on release, not on press: the one-shot has to survive the
        // whole drag, or an Escape-cancelled zoom marquee would leave the
        // operator with a disarmed tool and nothing to show for it.
        GestureOutcome::Marquee {
            rect,
            intent: MarqueeIntent::Zoom,
            phase: Phase::Complete,
            ..
        } => {
            zoom::disarm_region_zoom(&ctx);
            // Deferred to step 7b for one structural reason: `targets` is a
            // `Ref` borrowed out of `doc`, and arming an anchor needs `&mut
            // doc`. The same constraint the `drop(targets)` below exists for,
            // and the same answer the marquee and the ghost already use —
            // decide here, act once the borrow has ended.
            pv.zoom_region = Some(rect);
        }
        GestureOutcome::Marquee {
            rect,
            phase: Phase::InFlight,
            ..
        } => pv.marquee = Some(rect),
        // The move. `moving::drag` owns every rule — which verb the rung
        // reaches, whether the operands qualify, the canvas→page delta — and
        // returns the ghost's canvas-space offset when, and only when, the
        // release would commit. Nothing about the move is decided here, on
        // purpose: this arm is wiring, and the rules are unit-tested without a
        // window in `moving`.
        // The move, routed. Three verbs share this one gesture and the
        // selection decides which — `canvas::dragroute` is that decision and
        // carries the whole argument, including what the ABSENCE of its third
        // branch cost: an annotation drag that was consumed and discarded for
        // ten days, because the fork's two branches could both answer "not
        // mine" and the gesture had nowhere to go.
        //
        // Released over another pdfcer-gui window: the selection is copied
        // there, and nothing moves here.
        GestureOutcome::Move {
            phase: Phase::Complete,
            ..
        } if pdfcer_gui_siblings::selectiondrop::selection_released(&ctx, shift) => {}
        GestureOutcome::Move { delta, phase } => {
            let previews = crate::canvas::dragroute::moved(
                &crate::canvas::dragroute::Frame {
                    ctx: &ctx,
                    doc,
                    selection: &selection,
                    page_index,
                    provider: targets.as_deref(),
                    shift,
                },
                delta,
                phase,
                actions,
            );
            pv.ghost = previews.ghost;
            pv.shape = previews.shape;
            // O63's third piece. On the release frame `moving::drag` hands
            // back the geometry it just committed; the document keeps it on
            // screen until the raster carries the edit, so the object does not
            // appear to snap back to where it started.
            //
            // Stored on the DOCUMENT rather than in a frame value, because it
            // has to survive frames — that is the entire point of it.
            hold_after_drop = previews.hold;
            pv.annot_ghost = previews.annot.or(previews.widget);
            pv.group = previews.group;
            pv.dimension = previews.dimension;
            pv.dimension_baked = previews.dimension_baked;
        }
        // The markup band. `markup::drag` owns every rule — the canvas→page
        // conversion, the degenerate-drag refusal, which endpoints stay raw —
        // and hands back a band only when the release would commit, which is
        // the same honesty contract the move ghost is held to. Nothing about a
        // markup is decided here: this arm is wiring, and the rules are
        // unit-tested without a window in `markup`. Note what it does NOT need:
        // a decomposition. A markup hit-tests nothing, which is why this
        // outcome is absent from `needs_targets` above.
        // The text sweep. `textsel::drag` owns every rule — the canvas→PDF
        // hop, the range between the two ends, the line-grouped boxes and the
        // string, all from one pass — and hands back a whole
        // `TextSelection` or `None`. Nothing about a text selection is decided
        // here: this arm is wiring, and the rules are unit-tested against a real
        // extraction in `canvas::textsel`.
        //
        // **Both phases are applied**, where the markup band above applies only
        // its release. That is the difference between authoring and selecting: a
        // markup's in-flight band is a *preview* of something not yet written,
        // while a text selection's in-flight state IS the selection — it has to
        // grow under the pointer, because watching it grow is how the operator
        // knows where to let go. Nothing is committed at either phase; see
        // `canvas::textsel`'s header §6.
        //
        GestureOutcome::TextSelect { from, to, phase } => {
            text_selection = textsel::sweep(doc, page_index, from, to, phase);
        }
        // Two gesture modules behind one outcome, split on the family rather
        // than on a list of kinds.
        //
        // `markup::band::drag` owns the two-point rule — the canvas→page
        // conversion, the degenerate-drag refusal, which endpoints stay raw —
        // and `markup::ink::drag` owns the trail, its simplification and a
        // preview that draws the simplified polyline rather than the raw input.
        // Both hand back a preview only when the release would commit, which is
        // the honesty contract the move ghost is held to.
        //
        // The branch reads `kind.is_freehand()` rather than
        // `kind == MarkupKind::Ink` for the reason `MarkupKind`'s family
        // predicates exist: each module guards its own entry point with the same
        // question, so a routing change and a guard cannot drift apart. The two
        // guards are asserted from both ends —
        // `band::a_non_band_kind_is_refused_by_the_band_gesture` and
        // `ink::a_non_freehand_kind_is_refused_by_the_freehand_gesture`.
        //
        GestureOutcome::Markup {
            kind,
            from,
            to,
            phase,
        } => {
            // Shift snaps an arrow's direction from its tail; the preview and
            // the commit both read this `to`.
            let to = if kind == pdfcer_gui_annots::markup::MarkupKind::Arrow {
                pdfcer_gui_base::constrain::direction(&ctx, shift, from, to)
            } else {
                to
            };
            let previews = markup::route::drag(
                pdfcer_gui_annots::markup::route::Drag {
                    ctx: &ctx,
                    kind,
                    pen,
                    doc,
                    page_index,
                    from,
                    to,
                    phase,
                },
                actions,
            );
            pv.band = previews.band;
            pv.ink_trail = previews.trail;
            pv.text_marks = previews.text_marks;
        }
        // A text-annotation band. It draws exactly as a markup band does and
        // COMMITS NOTHING — on `Phase::Complete` it raises the request that
        // opens the dialog, and the words decide whether anything is authored.
        //
        // The band reuses `markup::band::preview_rect` rather than growing its
        // own painter, so a text box's rubber band and a rectangle's are the
        // same pixels from the same code. What differs is only what release
        // means, which is the whole reason the two have separate variants.
        GestureOutcome::TextAnnot {
            kind,
            from,
            to,
            phase,
        } => {
            // A plain RECTANGLE band, whatever the kind. `Preview` carries a
            // `MarkupKind` because that is what decides the shape drawn, and
            // both dragged text kinds occupy a rectangle — so this is not a
            // borrowed constant, it is the correct answer.
            // A press inside the box being typed in is the caret's
            // (`textedit::keys::pointer`), not a new box.
            let in_draft = crate::canvas::textedit::freetext::live(&ctx, active_tool)
                && pdfcer_gui_textedit::hit::owns_canvas(&ctx, from);
            if !in_draft {
                pv.band = Some(crate::canvas::textedit::freetext::band(kind, from, to));
                // A drag begun elsewhere finishes the box being typed in.
                if crate::canvas::textedit::freetext::live(&ctx, active_tool) {
                    pdfcer_gui_textedit::settle(&ctx, actions);
                }
            }
            if phase == crate::canvas::gesture::Phase::Complete && !in_draft {
                // `endpoints` — the SAME canvas-to-page conversion the markup
                // band uses, already public. A second conversion here is how a
                // preview and an authored box come to disagree about where the
                // operator dragged.
                if let Some(page) = doc.current_page()
                    && let Some((start, end)) =
                        pdfcer_gui_annots::markup::band::endpoints(from, to, page)
                {
                    let rect = pdfcer_model::page_tree::Rect {
                        llx: start.0.min(end.0),
                        lly: start.1.min(end.1),
                        urx: start.0.max(end.0),
                        ury: start.1.max(end.1),
                    };
                    if kind == pdfcer_gui_base::wordmarkup::TextAnnotKind::Callout {
                        pdfcer_gui_textedit::freetext::begin_callout(
                            &ctx, page_index, page, start, end, actions,
                        );
                    } else if pdfcer_gui_textedit::freetext::typed_in_place(kind, page) {
                        pdfcer_gui_textedit::freetext::begin(&ctx, page_index, rect, None);
                    } else {
                        actions.push(Action::BeginTextAnnot {
                            page: page_index,
                            kind,
                            rect,
                        });
                    }
                }
            }
        }
        // A FORM CONTROL's rectangle, and it behaves exactly as the
        // text-annotation band above: the same band pixels, and a release that
        // AUTHORS NOTHING.
        //
        // That last property is the feature rather than an implementation
        // detail. Nothing exists in the document until the operator presses OK
        // in the dialog, which is what makes Escape free and what stops a
        // mis-drag leaving a stray field behind — and a stray form field is
        // worse than a stray rectangle, because it is invisible on a printed
        // page and swallows every keystroke aimed near it.
        //
        // The rect is normalised HERE, once, at the point it becomes a page
        // rect — the same rule the text-annotation arm states — so the band the
        // operator watched and the control that is authored cannot disagree
        // about which corner was the anchor.
        // O66 — the band, and the answer on release. Both bodies live in
        // `canvas::placing`, which is where the reasoning is; R2 leaves this
        // file six lines and they are spent on routing.
        GestureOutcome::Place {
            from, to, phase, ..
        } => {
            pv.band = Some(crate::canvas::placing::band(from, to));
            crate::canvas::placing::band_released(&ctx, doc, from, to, phase);
        }
        GestureOutcome::Snapshot { from, to, phase } => {
            pv.band = crate::canvas::snapshot::band(&ctx, doc, map, from, to);
            snapshot_after_drop = Some((from, to, phase));
        }
        GestureOutcome::FormField {
            kind,
            from,
            to,
            phase,
        } => {
            pv.band = Some(pdfcer_gui_annots::markup::band::Preview {
                kind: kind.drag_shape(),
                from,
                to,
            });
            if phase == crate::canvas::gesture::Phase::Complete
                && let Some(page) = doc.current_page()
                && let Some((start, end)) =
                    pdfcer_gui_annots::markup::band::endpoints(from, to, page)
            {
                actions.push(
                    FieldAction::Begin {
                        page: page_index,
                        kind,
                        rect: pdfcer_model::page_tree::Rect {
                            llx: start.0.min(end.0),
                            lly: start.1.min(end.1),
                            urx: start.0.max(end.0),
                            ury: start.1.max(end.1),
                        },
                    }
                    .into(),
                );
            }
        }
        //
        // The comment that stood here read *"a resize drag is CONSUMED and
        // commits nothing … `pdfcer-core` has no scale verb, so there is nothing
        // to commit and nothing to preview either"*. The first clause is still
        // true — re-derived against the engine's source rather than taken from
        // this note — and the conclusion no longer follows: **scaling a path is
        // moving every one of its nodes**, and `move_nodes` takes a slice, so a
        // whole resize is one command and one undo entry. See
        // `canvas::resizing`.
        //
        // Consuming the drag is still load-bearing and is now a consequence
        // rather than the point: without it the drag would fall through to a
        // marquee, so aiming at a grip would replace the selection the operator
        // was trying to act on.
        // THE NINTH GRIP. `ui-conventions/handles.md` H2, and the third word
        // of the operator's *"reposition, resize, or rotate"*.
        //
        // Everything about the gesture is `canvas::rotating`'s: the bearing
        // between two rays from the selection's centre, the 15° snap under
        // Shift, the wrap that stops a drag past 180° spinning a whole turn, and
        // the single negation at the page crossing. This arm is wiring.
        //
        // It needs the decomposition for the same reason `Resize` and
        // `Handle` do — the commit addresses paint-order indices and this shell
        // will not send unverified ones to a verb that rewrites bytes — so
        // `DimensionVertex`'s note in `needs_targets` applies to it too, and it
        // is in that list.
        GestureOutcome::Rotate { from, at, phase } => {
            let widget = selection
                .annot()
                .is_none()
                .then(|| pdfcer_gui_forms::canvas::widgetturn::target(&ctx, doc))
                .flatten();
            pv.rotate_ghost = crate::canvas::rotating::drag(
                &ctx,
                crate::canvas::rotating::Frame {
                    from,
                    at,
                    phase,
                    // `grabbable`, NOT `overlay::grip_box` — the one line
                    // the annotation rotation hangs on; `canvas::rotating`'s
                    // header is the argument.
                    bounds: crate::canvas::pressing::grabbable(&ctx, doc, map, &selection)
                        .bounds
                        .map(pdfcer_gui_base::handles::GripFrame::bounds),
                    page_index,
                    constrain: shift,
                    map: Some(map),
                    page: doc.current_page(),
                    // Resolved HERE so a dimension with no sidecar record
                    // declines in words rather than in silence.
                    dimension: pdfcer_gui_measure::dimdrag::selected(doc, &selection)
                        .map(|(id, _)| id),
                    widget: widget.as_deref(),
                },
                &selection,
                actions,
            );
        }
        // A TEXT BOX being dragged out. `ui-conventions` has no row for
        // this because it is not a convention question — it is the file
        // format's: a PDF has no paragraph, so multi-line text needs a width to
        // wrap against, and a width is a rectangle the operator draws.
        //
        // The band is `markup::band::preview_rect`, reused rather than given its
        // own painter, for the reason the text-annotation band gives about the
        // same reuse: a rubber band is a rubber band, and two sets of pixels for
        // one gesture would be two things to keep level.
        //
        // On `Complete` it **opens a draft and authors nothing** — which is the
        // whole difference from a markup band, and why `canvas::textedit` gets
        // the box rather than `apply` getting an action.
        GestureOutcome::TextBox { from, to, phase } => {
            let kind = active_tool.text_edit_kind();
            let sweep = pdfcer_gui_textedit::sweep::over_text;
            if !sweep(&ctx, doc, page_index, kind, from, actions) {
                pv.band = Some(pdfcer_gui_annots::markup::band::Preview {
                    kind: pdfcer_gui_annots::markup::MarkupKind::Rectangle,
                    from,
                    to,
                });
                if phase == crate::canvas::gesture::Phase::Complete
                    && let Some(page) = doc.current_page()
                    && let Some(ends) = pdfcer_gui_annots::markup::band::endpoints(from, to, page)
                {
                    pdfcer_gui_textedit::begin_box(
                        &ctx,
                        page_index,
                        kind.unwrap_or(pdfcer_gui_textedit::TextEditKind::Add),
                        from,
                        ends,
                    );
                }
            }
        }
        GestureOutcome::Resize { grip, delta, phase } => {
            pdfcer_gui_base::diag::trace_changed(RESIZE_ARM_SLOT, || {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed.
                    "canvas-resize-arm grip={} dx={:.1} dy={:.1} phase={}",
                    grip.name(),
                    delta.x,
                    delta.y,
                    match phase {
                        crate::canvas::gesture::Phase::InFlight => "InFlight",
                        crate::canvas::gesture::Phase::Complete => "Complete",
                    }
                )
            });
            pv.resize_ghost = crate::canvas::resizing::drag(
                crate::canvas::resizing::Frame {
                    // Read live from `egui::Memory`, at the frame the commit
                    // happens. See `canvas::scaling` for why they are a
                    // per-drag modifier rather than a preference.
                    modifiers: pdfcer_gui_base::scaling::read(&ctx),
                    grip,
                    delta,
                    phase,
                    bounds: crate::canvas::pressing::grabbable(&ctx, doc, map, &selection)
                        .bounds
                        .map(pdfcer_gui_base::handles::GripFrame::bounds),
                    page_index,
                    constrain: pdfcer_gui_base::constrain::resize(&ctx, grip.is_corner(), shift),
                    map: Some(map),
                    page: doc.current_page(),
                    selected_field: doc.selected_field.as_ref(),
                },
                &selection,
                targets.as_deref(),
                actions,
            )
            .map(|f| (grip, f));
        }
        // A NODE DRAG, ROUTED — two subjects, two engine verb families, and
        // `canvas::vertexroute` is where they part. It applies Shift and Alt
        // once above its own fork (`drag-moves` D5, D6) and its header carries
        // the whole argument; this file is wiring, which is the seam
        // `canvas::dragroute` already draws one gesture along.
        GestureOutcome::DimensionVertex {
            index,
            from,
            at,
            phase,
        }
        | GestureOutcome::MarkupVertex {
            index,
            from,
            at,
            phase,
        } => {
            let subject = if matches!(outcome, GestureOutcome::MarkupVertex { .. }) {
                crate::canvas::vertexroute::Subject::Markup
            } else {
                crate::canvas::vertexroute::Subject::CeDimension
            };
            let routed = crate::canvas::vertexroute::dragged(
                crate::canvas::vertexroute::Frame {
                    ctx: &ctx,
                    subject,
                    index,
                    from,
                    at,
                    phase,
                    doc,
                    selection: &selection,
                    targets: targets.as_deref().map(|t| t as &dyn CanvasTargetProvider),
                    map,
                    shift,
                },
                actions,
            );
            pv.dimension = routed.dimension;
            pv.markup_nodes = routed.markup;
            pv.vertex_snap = routed.snap;
        }
        GestureOutcome::DimensionExtension {
            end,
            from,
            at,
            phase,
        } => {
            if let Some(placed) = pdfcer_gui_measure::dimext::drag(
                pdfcer_gui_measure::dimext::Frame {
                    ctx: &ctx,
                    end,
                    from,
                    at,
                    complete: phase == crate::canvas::gesture::Phase::Complete,
                    doc,
                    selection: &selection,
                },
                actions,
            ) {
                pv.dimension = Some(placed.segments);
                pv.dimension_baked = placed.baked;
            }
        }
        GestureOutcome::Handle {
            node,
            handle,
            at,
            phase,
        } => {
            // SHIFT LOCKS A CONTROL POINT TO ITS ANCHOR'S AXIS — the
            // reference point is the ANCHOR, not the press, and that is the one
            // place the four constrained drags differ. A handle's meaning is
            // the tangent it defines, so the line that matters runs through the
            // on-curve point; Illustrator and a drawing program both lock it there.
            //
            // A `None` anchor leaves the drag UNCONSTRAINED rather than
            // refusing it, and announces nothing — the operator asked to move a
            // handle, and declining the whole gesture because a modifier could
            // not be honoured is a worse answer than honouring the gesture
            // without it. See `handledrag::anchor` for why it is looked up only
            // when Shift is down.
            let origin = shift
                .then(|| doc.pages.get(page_index).zip(targets.as_deref()))
                .flatten()
                .and_then(|(page, provider)| {
                    crate::canvas::handledrag::anchor(&selection, provider, page, node)
                });
            let at = match origin {
                Some(origin) => pdfcer_gui_base::constrain::reposition(&ctx, true, origin, at),
                None => at,
            };
            pv.handle = crate::canvas::handledrag::drag(
                crate::canvas::handledrag::Frame {
                    node,
                    handle,
                    at,
                    phase,
                    page_index,
                    map: Some(map),
                    page: doc.pages.get(page_index),
                },
                &selection,
                targets.as_deref(),
                actions,
            )
            .map(|p| (node, handle, p));
        }
        // `Cancelled` draws nothing, commits nothing, and its only remaining
        // effect is to keep Escape away from the ladder at step 6.
        GestureOutcome::Cancelled | GestureOutcome::Idle => {}
    }

    // ---- 5b. the right-click ---------------------------------------------
    //
    let tokens = super::rightclick::attach(super::rightclick::Click {
        response,
        ctx: &ctx,
        doc,
        caps: &caps,
        selection: &mut selection,
        targets: targets.as_deref(),
        screen_pos,
        map,
        page_index,
        secondary_clicked,
        host,
        pick: *pick,
    });

    // ---- 6. keys, BEFORE the resolve -----------------------------------
    //
    // Escape ascends a rung, which changes which box each entry outlines —
    // the part's, or the object's. Running the keys after the resolve would
    // leave the outline one frame behind the rung, visible as the part's box
    // lingering for a frame after the operator stepped out of it.
    //
    // `Cancelled` at step 3 means Escape was spent abandoning a drag, and one
    // press may have one effect: the ladder must not also ascend, or an
    // operator who cancels a move drag finds they have left the rung they were
    // working in as well.
    // ---- 6a. the text selection's own two keys ---------------------------
    //
    // Ctrl+A and Ctrl+C, before `canvas_keys` and separate from it. Every rule
    // about them — why they are not in `canvas_keys`, why they are gated on the
    // press predicate, and why the chord is read before the extraction is
    // fetched — is in `textsel::keys`, with the 392 ms measurement that earned
    // the last of them.
    textsel::keys(
        &ctx,
        doc,
        page_index,
        active_tool,
        caps,
        &mut text_selection,
    );

    // Before the canvas keys, so a run's Backspace is not also a Delete.
    crate::canvas::markup::vertex::keys(&ctx, actions, pen);
    crate::canvas::pathextend::keys(&ctx, actions);
    keys::canvas_keys(
        keys::Keys {
            ctx: &ctx,
            page_index,
            // The object ring's stops are filtered by it, for the reason on
            // `keys::Keys::pick`. Dereferenced from the frame's borrow, which
            // is the same value the click path reads this frame.
            pick: *pick,
            caps,
            // The third surface Delete has to know about, and the one it
            // could not see. See the field's own doc on `keys::Keys`.
            selected_field: doc.selected_field.as_ref(),
            field_set: &doc.field_set,
            annot_delete_refused: pdfcer_gui_properties::annotdelete::refuses(doc, &selection),
            field_delete_refused: pdfcer_gui_properties::formfield::refuses_delete(doc),
            escape_consumed: matches!(outcome, GestureOutcome::Cancelled),
            targets: targets.as_deref(), // ★★ the drag's own borrow, never a second decompose
            edit_epoch: doc.edit_epoch,  // for a refusal's sentence; both argued on `keys::Keys`
            // Whether this frame ASKED, which is a different fact from
            // whether it GOT one — see `keys::Keys::model_attempted` for the
            // two-row table, and `canvas::modelneed` for what decides it.
            // Passing `targets.is_some()` here would collapse the two causes
            // back together and disarm the tripwire.
            model_attempted: needs_targets,
            // The page dictionary, for the arrow-key nudge's one crossing
            // into PDF space. A `&Page`, not the document — the same parameter
            // `annotdrag::drag` takes and for its stated reason. See
            // `keys::Keys::page`.
            page: doc.pages.get(page_index),
            field_page: doc
                .selected_field
                .as_ref()
                .and_then(|f| doc.pages.get(f.page)),
            pen,
        },
        &mut selection,
        &mut text_selection,
        actions,
    );

    // ---- 7. re-resolve -------------------------------------------------
    //
    // A decomposition is attempted whenever a resolve is due, and `resolve`
    // records the key either way. Both halves matter and the pairing is easy
    // to get wrong:
    //
    // * passing `None` when no decomposition was ATTEMPTED would clear the
    //   outlines and then record the key, so they would never come back —
    //   a selection that is still selected and no longer drawn;
    // * not recording the key on a failed attempt would re-decompose an
    //   undecodable page on every single frame.
    // `!needs_targets` rather than `targets.is_none()`: a build that was
    // already attempted and failed must not be attempted a second time in the
    // same frame.
    if !needs_targets && selection.needs_resolve(page_index, doc.edit_epoch) {
        targets = doc.page_objects();
    }
    selection.resolve(
        targets.as_ref().map(|t| &**t as &dyn CanvasTargetProvider),
        page_index,
        doc.edit_epoch,
    );
    //
    // Beside `resolve` rather than anywhere else, because they answer the same
    // question about two subjects and are due on the same condition. Until this
    // line existed, every verb that changed an annotation's `/Rect` left the
    // outline and all nine handles behind at the mark's previous position until
    // the operator clicked away and back; `SelectionState::annot_resolved_for`
    // carries the measurement that found it.
    //
    // It takes the session graph rather than the decomposition: an
    // annotation is not page content and `targets` has nothing to say about
    // one. That is also why an undecodable page — `targets == None` — still
    // refreshes the annotation correctly.
    selection.resolve_annot(
        &doc.session.view(),
        doc.current_page(),
        page_index,
        doc.edit_epoch,
    );
    // Both measure affordances, resolved in one call while the
    // decomposition is still borrowed.
    //
    // They were forty lines of this function until R2 asked for four back.
    // Moving them together rather than one at a time is deliberate: they share
    // the constraint that made them fiddly — the `Ref` is dropped before
    // anything paints, so both queries must happen HERE — and a reader who
    // finds one should find the other beside it. See `measure::resolve::frame`.
    let measure_hover = pdfcer_gui_measure::measure::resolve::frame(
        &ctx,
        doc,
        page_index,
        active_tool.measure_kind(),
        screen_pos.map(|p| map.to_page(p)),
        targets.as_deref().map(|t| t as &dyn CanvasTargetProvider),
        map,
    );

    // The decomposition is a `Ref` into `doc`, and `Ref` implements `Drop` —
    // so its borrow does NOT end at its last use, and the store at the bottom
    // of this function needs `&mut doc`. Dropped explicitly rather than by
    // shuffling the code into a block, because the ordering is a real
    // constraint worth naming: nothing below this line may read the
    // decomposition.
    drop(targets);
    // O63's third piece, applied at the first point in this function where
    // `&mut doc` is available again. See `hold_after_drop`'s declaration.
    if let Some(hold) = hold_after_drop {
        doc.hold_preview(hold);
    }
    if let Some((from, to, phase)) = snapshot_after_drop {
        crate::canvas::snapshot::dragged(&ctx, doc, map, from, to, phase);
    }

    // ---- 7b. the released zoom marquee ----------------------------------
    //
    // Here rather than in its arm because arming an anchor writes to `doc` and
    // the decomposition's `Ref` has only just been released. The outcome is
    // reported by `zoom` on the diagnostic channel; there is nothing for this
    // frame to do with it, because a region zoom that hit the raster ceiling
    // still zooms — to the ceiling, centred on the region — and the status
    // bar's readout states the scale that was actually pinned. See
    // [`zoom::ZoomOutcome::ceiling_changed_the_answer`].
    if let Some(rect) = pv.zoom_region {
        let _ = zoom::zoom_to_rect(&ctx, doc, rect, CANVAS_MARGIN, *max_zoom_percent, actions);
    }

    // ---- 7c. a bookmark's destination ------------------------------------
    //
    // One call, because the whole subject lives in `canvas::destination` —
    // including why it drains through the same framing the zoom marquee uses
    // and why it is a one-shot.
    crate::canvas::destination::arrive(&ctx, doc, *max_zoom_percent, actions);

    // ---- 8. draw --------------------------------------------------------
    //
    crate::canvas::painting::draw(
        ui,
        &ctx,
        doc,
        pages,
        &crate::canvas::painting::Frame {
            page_index,
            clip,
            map,
            selection: &selection,
            marquee: pv.marquee,
            ghost: pv.ghost,
            shape_preview: pv.shape.as_ref(),
            annot_ghost: pv.annot_ghost,
            group: &pv.group,
            resize_ghost: pv.resize_ghost,
            handle_drag: pv.handle,
            dimension_preview: pv.dimension.as_deref(),
            dimension_baked: pv.dimension_baked.as_ref(),
            markup_node_preview: pv.markup_nodes.as_deref(),
            vertex_snap: pv.vertex_snap,
            rotate_ghost: pv.rotate_ghost,
            band: pv.band,
            text_marks: pv.text_marks.clone(),
            ink_trail: pv.ink_trail,
            active_tool,
            pen,
            screen_pos,
            find,
            text_selection: text_selection.as_ref(),
            measure_hover,
        },
    );

    if active_tool.text_edit_kind().is_some()
        || crate::canvas::textedit::freetext::live(&ctx, active_tool)
    {
        // typing-guard-exempt: SELF-REFERENTIAL. This asks whether a widget is
        // stealing the keyboard FROM the canvas draft, and the draft is the
        // thing asking — `composing()` here would include the draft itself and
        // be permanently false, so the caret would never take a keystroke.
        let owns_keyboard = !ctx.text_edit_focused();
        let _ = pdfcer_gui_textedit::keys::typing(ui, &ctx, doc, owns_keyboard, actions);
        pdfcer_gui_textedit::refused::notice(&ctx, doc, actions);
        // Evidence for *"it doesn't type anything in the box when I type and
        // nothing gets added"* — the operator, 2026-08-18. Four facts, each
        // killing a different hypothesis: `draft=false` (the click stored
        // none), `owns_keyboard=false` (a `TextEdit` has focus, so `typing`
        // reads no events), `text_events=0` (egui delivered none — the keys
        // are not reaching this window), `len` not rising (read and stored,
        // insert not landing).
        //
        // Why a trace rather than a test: the driven check for text editing
        // seeds the draft through `PDFCER_DIAG_TYPE`, the one path that BYPASSES
        // the event loop, so it passes on a build where real typing is dead.
        // Until a check types for real, this line is what tells them apart.
        pdfcer_gui_base::diag::trace_on_change("text-edit-typing", || {
            let draft = pdfcer_gui_textedit::read(&ctx);
            let text_events = ctx.input(|i| {
                i.events
                    .iter()
                    .filter(|e| matches!(e, egui::Event::Text(t) if !t.is_empty()))
                    .count()
            });
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                // The ANCHOR, added 2026-08-21. `kind` is the armed TOOL and
                // the anchor is what the caret is actually on, and the two can
                // disagree: an `Add` tool whose click landed on a run edits it,
                // and a dragged box is an `Add` tool with a rectangle. The
                // multi-line work needed to tell those apart from a trace and
                // could not, which cost an investigation.
                "kind={:?} anchor={} draft={} owns_keyboard={owns_keyboard} text_events={text_events} len={}",
                active_tool.text_edit_kind(),
                draft.as_ref().map_or("none", |d| match d.anchor {
                    pdfcer_gui_textedit::Anchor::Run { .. } => "run",
                    pdfcer_gui_textedit::Anchor::Origin { .. } => "origin",
                    pdfcer_gui_textedit::Anchor::Box { .. } => "box",
                    pdfcer_gui_textedit::Anchor::Block { .. } => "block",
                    pdfcer_gui_textedit::Anchor::FreeText { .. } => "text-box",
                }),
                draft.is_some(),
                draft.map_or(0, |d| d.text.chars().count()),
            )
        });
    }

    // The cursor — the whole precedence in one pure function, in `tool`,
    // where the first rung of it already lived. See [`tool::cursor_for`]; this
    // is only the gathering of the four facts that are knowable nowhere but
    // here. `clip` is the scroll VIEWPORT rather than the page's rect, because
    // the hand pans the grey surround as readily as the paper.
    let pointer_down = ctx.input(|i| i.pointer.primary_down() || i.pointer.middle_down());
    let over_canvas = ctx.pointer_latest_pos().is_some_and(|p| clip.contains(p));
    let icon = tool::cursor_for(
        active_tool,
        gestures.active(),
        hovered_grip.filter(|_| response.hovered()),
        pointer_down,
        over_canvas,
    );
    let icon = crate::canvas::snapshot::cursor(&ctx, doc, map, active_tool).or(icon);
    if let Some(icon) = icon {
        ctx.set_cursor_icon(icon);
    }

    // …and where that answer is a CROSSHAIR, supply our own bitmap.
    //
    // The operator, 2026-08-18: *"The crosshairs when over the canvas are white
    // making it hard to see them."* Nothing in this crate drew them — the
    // platform's stock crosshair is monochrome and its colour belongs to the
    // operator's pointer scheme, which no application can read. So pdfcer stops
    // asking for it and hands the OS a two-tone bitmap instead; the full
    // argument, including why it is not inverted and why the two tones are not
    // theme colours, is in `canvas::cursor`'s header.
    //
    // The icon is still set above and is the **fallback**: `egui-winit` drops
    // to `cursor_icon` on any integration or platform that cannot take a
    // bitmap, so the stock crosshair remains the answer where ours cannot be.
    //
    // Only set here, never cleared here. `app::frame` clears it once per frame
    // before anything draws — see the note there for why a canvas-local clear
    // would miss the frames that matter. `cursor::apply` also emits the one
    // trace line this feature has, because a cursor is the one thing in this
    // application a screenshot cannot contain: Windows composites the pointer
    // separately, so `ui-verify`'s window capture returns an image with no
    // cursor in it at any price.
    // …and where that answer is an I-BEAM, turn it to match the text under
    // the pointer.
    //
    // The operator, 2026-08-26: *"In Adobe when I hover over it the I cursor
    // re-orients itself to match the text orientation […] as it is now the I
    // cursor doesn't reorient."* Acrobat is right — the I-beam's meaning is
    // *"text flows this way"*, and over a 90° title-block stamp an upright one
    // says it about the wrong axis. `canvas::cursor::Tilt` carries the argument
    // and the reason this shell can do it at all where most applications
    // cannot.
    //
    // **The cost question answers itself here, and that is why the tilt is
    // applied at this point and not in `tool::cursor_for`.** Turning the beam
    // needs the page's EXTRACTION — 355 ms on the benchmark sheet the first
    // time, cached on `(page, edit epoch)` thereafter — and `arm.rs` records at
    // length why this canvas refuses to hit-test the extraction on hover in
    // general: it would be paid on every reading canvas, which is most of them.
    //
    // That objection does not reach this line, because `icon` is only ever
    // `Text` in the two situations where the extraction is wanted anyway:
    //
    //   * the **Text or Caret tool is armed**, which is the operator saying
    //     outright that the next press is about text, and whose very next press
    //     builds the extraction regardless; or
    //   * a **text sweep is already in flight**, in which case it is built.
    //
    // A reader in Read mode who never touches text never reaches here, gets no
    // extraction, and pays nothing — which is exactly the property `arm.rs`
    // protects.
    let shape = icon
        .and_then(pdfcer_gui_chrome::cursor::Shape::of)
        .map(|shape| {
            let pdfcer_gui_chrome::cursor::Shape::Ibeam(_) = shape else {
                return shape;
            };
            let tilt = screen_pos
                .filter(|p| clip.contains(*p))
                .and_then(|p| {
                    let page = doc.pages.get(page_index)?;
                    let page_text = doc.page_text()?;
                    let text_ctx =
                        textsel::PageContext::new(&page_text, page, page_index, doc.edit_epoch);
                    textsel::tilt_at(&text_ctx, map.to_page(p))
                })
                .map_or(pdfcer_gui_chrome::cursor::Tilt::UPRIGHT, |degrees| {
                    pdfcer_gui_chrome::cursor::Tilt::nearest(degrees)
                });
            pdfcer_gui_chrome::cursor::Shape::Ibeam(tilt)
        });
    pdfcer_gui_chrome::cursor::apply(&ctx, shape);

    let count = selection.len();
    // Back onto the document, by value. Moved rather than cloned: a marquee
    // over a dense sheet can select thousands of entries, and cloning that per
    // frame at 60 Hz would be a real cost for no reason.
    doc.selection = selection;
    // …and the text selection, on the same argument twice over: it carries the
    // copied string, which for a select-all over a dense sheet is the whole
    // page's text.
    doc.text_selection = text_selection;
    store_gesture(&ctx, gestures);
    (count, tokens)
}

/// Trace slot for the resize arm's entry — see its call site.
const RESIZE_ARM_SLOT: &str = "canvas-resize-arm"; // ui-text-exempt: trace slot name, never displayed
