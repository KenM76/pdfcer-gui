//! # `canvas::handledrag` — **dragging a Bézier handle**, the last of Phase 1
//!
//! ## What this closes, and the row that was wrong about it
//!
//! `pdfcer`'s `gui` column ticked *"edit a Bézier handle"* `[x]`. Their sweep of
//! 2026-08-19 corrected it to `⬜ nothing`: one of six rows that were true of
//! the **old** in-repo shell and became false, untouched, when the column's
//! referent moved to this build.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/handledrag.md`.
//!
//! ## conventions: drag-moves
//!
//! Corpus: `ui-conventions/drag-moves.md`.
//!
//! - D1 live-preview: the dragged handle moves with the pointer, and the
//!   decomposition still holds its old position — so without this the handle
//!   would sit still while the operator dragged it.
//! - D2 derived-from-commit: the preview is the position the release writes.
//! - D3 escape-cancels: the gesture machine drops it before anything is written.
//! - D4 one-undo-entry: `move_handle` is one engine command.
//! - D5 modifiers-constrain: **Shift locks the handle to its ANCHOR's axis** —
//!   not to the press's, which is what makes a clean horizontal or vertical
//!   tangent and is why [`anchor`] exists. Alt to break or restore a smooth
//!   node's symmetry is absent, recorded as a gap rather than waived.
//! - D6 snapping: **GAP** — a handle does not snap.
//! - D7 no-op-is-not-an-edit: a release where the press landed raises no
//!   action.
//! - D8 grab-point: preserved. The handle moves by the pointer's travel since
//!   the press, so grabbing it off-centre does not move it.
//! - D9 disclosure: WAIVED — moving a control point changes no measured value
//!   pdfcer authored.

use pdfcer_gui_foundation::pagespace::{PagePt, PageVec, page_pt};
use pdfcer_vector::{Handle, Point};

use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::objectprovider::ObjectModelProvider;
use pdfcer_gui_base::selectionstate::SelectionState;
use pdfcer_gui_base::{appaction::Action, subactions::VectorAction};
use pdfcer_gui_markuptools::markup::Phase;

/// How close, in screen pixels, a press must be to a handle's centre to grab
/// it.
pub const GRAB_PX: f32 = 8.0;

/// The handles of every selected anchor, in canvas space.
#[must_use]
pub fn visible(
    selection: &SelectionState,
    provider: &ObjectModelProvider,
    page: &pdfcer_model::page_tree::Page,
    page_index: usize,
) -> Vec<(usize, Handle, PagePt)> {
    let Some(entered) = selection.entered_object() else {
        return Vec::new();
    };
    if entered.page != page_index {
        return Vec::new();
    }
    let Some(subpath) = entered.subpath else {
        return Vec::new();
    };
    //
    // This resolved a page paint-order index and returned empty for anything
    // inside a form XObject, with the right reason at the time: the handles are
    // grab targets for a verb that writes the PAGE's content stream, and
    // offering one for a gesture that must then refuse is the placeholder R9
    // forbids.
    //
    // `pdfcer-core` Pass 188.0 shipped `move_handle_in_form`, and
    // `provider::geometry` answers where a leaf's controls are — so the grab
    // target now leads somewhere.
    let mut out = Vec::new();
    for node in selection.selected_nodes_on(page_index, entered.object) {
        for (side, point) in provider.node_handles_of(entered.object, subpath, node) {
            if let Some(canvas) =
                pdfcer_gui_base::viewer::pdf_space_to_canvas(page_pt(point.x, point.y), page)
            {
                out.push((node, side, canvas));
            }
        }
    }
    out
}

/// The handle under a screen-space press, if any.
#[must_use]
pub fn at(
    handles: &[(usize, Handle, PagePt)],
    map: &PageMapping,
    press: egui::Pos2,
) -> Option<(usize, Handle)> {
    handles
        .iter()
        .map(|(node, side, canvas)| (*node, *side, map.to_screen(*canvas).distance(press)))
        .filter(|(_, _, d)| *d <= GRAB_PX)
        // The NEAREST, not the first. The incoming and outgoing handles of one
        // anchor can be within a few pixels of each other on a shallow curve,
        // and "whichever came first in the list" would make which one the
        // operator got depend on the decomposition order — a coin toss they
        // cannot see and cannot learn.
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(node, side, _)| (node, side))
}

/// What a handle drag needs from the frame, gathered by the caller.
pub struct Frame<'a> {
    /// Where a Shift lock is announced.
    pub ctx: &'a egui::Context,
    /// Whether Shift locks the handle to its anchor's axis.
    pub shift: bool,
    /// The anchor whose handle is moving, object-scoped.
    pub node: usize,
    /// Arriving or leaving.
    pub handle: Handle,
    /// Where the press landed, in canvas space.
    pub from: PagePt,
    /// Where the pointer is, in canvas space.
    pub at: PagePt,
    /// Draw, or commit.
    pub phase: Phase,
    /// The page the drag is on.
    pub page_index: usize,
    /// The page, for the canvas ⟷ PDF conversions.
    pub page: Option<&'a pdfcer_model::page_tree::Page>,
}

/// Where the handle goes, in canvas space and in the file's: its committed
/// position plus the pointer's travel, then locked to its anchor's axis under
/// Shift. The file's point is the original one plus the travel, not the drawn
/// one converted back.
///
/// `None` when the handle is no longer on the page, which refuses the drag:
/// the pointer's own position is not a substitute. An anchor that cannot be
/// found only drops the lock.
fn landing(
    frame: &Frame<'_>,
    selection: &SelectionState,
    provider: &ObjectModelProvider,
    page: &pdfcer_model::page_tree::Page,
) -> Option<(PagePt, Point)> {
    let (_, _, was) = visible(selection, provider, page, frame.page_index)
        .into_iter()
        .find(|(node, side, _)| (*node, *side) == (frame.node, frame.handle))?;
    let entered = selection.entered_object()?;
    let (_, old) = provider
        .node_handles_of(entered.object, entered.subpath?, frame.node)
        .into_iter()
        .find(|(side, _)| *side == frame.handle)?;
    let free = was + (frame.at - frame.from);
    let to = match anchor(selection, provider, page, frame.node) {
        Some(origin) if frame.shift => {
            pdfcer_gui_base::constrain::reposition(frame.ctx, true, origin, free)
        }
        _ => free,
    };
    Some((
        to,
        pdfcer_gui_measure::dimdrag::carried(old, to - was, page)?,
    ))
}

/// Run a handle drag, raising [`VectorAction::MoveHandle.into()`] on release.
/// Returns the handle's canvas position to draw while the drag is in flight.
pub fn drag(
    frame: Frame<'_>,
    selection: &SelectionState,
    provider: Option<&ObjectModelProvider>,
    actions: &mut Vec<Action>,
) -> Option<PagePt> {
    let page = frame.page?;
    let entered = selection.entered_object()?;
    let (shown, to) = landing(&frame, selection, provider?, page)?;
    if frame.phase != Phase::Complete {
        return Some(shown);
    }
    if frame.at == frame.from {
        return None;
    }
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "handle-commit node={} side={:?} in_form={} to=[{:.9} {:.9}]",
            frame.node,
            frame.handle,
            entered.object.is_leaf(),
            to.x,
            to.y
        )
    });
    // Two verbs, one gesture — `OPERATOR_REQUESTS.md` O70. The address
    // space decides which, and it is asked here rather than inside the action
    // because the two carry different index types and only this point knows
    // which one it is holding.
    let action = match (
        entered.object.leaf_index(),
        entered.object.page_object_index(),
    ) {
        (Some(leaf), _) => VectorAction::MoveHandleInForm {
            page: frame.page_index,
            leaf,
            node: frame.node,
            handle: frame.handle,
            to,
        },
        (None, Some(object)) => VectorAction::MoveHandle {
            page: frame.page_index,
            object,
            node: frame.node,
            handle: frame.handle,
            to,
        },
        // Structurally unreachable — a `TargetId` is one or the other — and
        // refused rather than defaulted, because either default would address
        // the wrong list.
        (None, None) => return None,
    };
    actions.push(action.into());
    None
}

/// **The on-curve anchor a handle belongs to, in canvas space.**
#[must_use]
pub fn anchor(
    selection: &SelectionState,
    provider: &ObjectModelProvider,
    page: &pdfcer_model::page_tree::Page,
    node: usize,
) -> Option<PagePt> {
    let entered = selection.entered_object()?;
    let subpath = entered.subpath?;
    // `None` for a leaf — see the module's note on why the ladder stops.
    let object = entered.object.page_object_index()?;
    let point = provider
        .subpath_node_points(object, subpath)
        .into_iter()
        .find(|(index, _)| *index == node)
        .map(|(_, p)| p)?;
    pdfcer_gui_base::viewer::pdf_space_to_canvas(page_pt(point.x, point.y), page)
}

/// The tether from an anchor to one of its handles, as a screen-space pair.
#[must_use]
pub fn tether(anchor: PagePt, handle: PagePt) -> (PagePt, PageVec) {
    (anchor, handle - anchor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> PageMapping {
        PageMapping::new(
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(600.0, 800.0)),
            (600.0, 800.0),
            1.0,
        )
    }

    #[test]
    fn a_press_on_a_handle_finds_it() {
        let hs = vec![(3, Handle::Outgoing, PagePt::new(100.0, 100.0))];
        let m = map();
        assert_eq!(
            at(&hs, &m, egui::pos2(102.0, 101.0)),
            Some((3, Handle::Outgoing))
        );
    }

    #[test]
    fn a_press_beyond_the_grab_radius_finds_nothing() {
        let hs = vec![(3, Handle::Outgoing, PagePt::new(100.0, 100.0))];
        let m = map();
        assert!(at(&hs, &m, egui::pos2(100.0 + GRAB_PX + 2.0, 100.0)).is_none());
    }

    /// **The nearest handle wins, not the first.**
    #[test]
    fn the_nearest_of_two_close_handles_wins() {
        let hs = vec![
            (3, Handle::Incoming, PagePt::new(100.0, 100.0)),
            (3, Handle::Outgoing, PagePt::new(104.0, 100.0)),
        ];
        let m = map();
        assert_eq!(
            at(&hs, &m, egui::pos2(105.0, 100.0)),
            Some((3, Handle::Outgoing)),
            "a press nearer the outgoing handle must not pick the incoming one \
             merely because it is listed first"
        );
        assert_eq!(
            at(&hs, &m, egui::pos2(99.0, 100.0)),
            Some((3, Handle::Incoming))
        );
    }

    /// Nothing selected, nothing to grab.
    #[test]
    fn an_empty_handle_list_grabs_nothing() {
        assert!(at(&[], &map(), egui::pos2(0.0, 0.0)).is_none());
    }

    /// The curve fixture with one of its handles' nodes selected.
    struct Curve {
        doc: pdfcer_gui_base::opendoc::OpenDoc,
        selection: SelectionState,
        node: usize,
        handle: Handle,
        /// The handle's own position, in canvas space.
        centre: PagePt,
    }

    fn curve() -> Curve {
        use pdfcer_gui_base::objectprovider::TargetId;
        use pdfcer_gui_base::selectionidentity::ClickHit;
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("polyline-nodes.pdf");
        let found = {
            let provider = doc.page_objects().expect("the page decomposes");
            (0..provider.page_objects().objects.len()).find_map(|object| {
                (0..8).find_map(|subpath| {
                    provider
                        .subpath_node_points(object, subpath)
                        .into_iter()
                        .find(|(node, _)| {
                            let target = TargetId::Object(object as u64);
                            !provider.node_handles_of(target, subpath, *node).is_empty()
                        })
                        .map(|(node, _)| (object, subpath, node))
                })
            })
        };
        let (object, subpath, node) = found.expect("the fixture carries a curve");
        let hit = ClickHit {
            object: Some(TargetId::Object(object as u64)),
            part: Some(subpath),
            node: Some(node),
            ..ClickHit::default()
        };
        let mut selection = SelectionState::default();
        selection.click(0, hit, false, true);
        selection.click(0, hit, false, true);
        let (node, handle, centre) = {
            let provider = doc.page_objects().expect("the page decomposes");
            visible(&selection, &provider, &doc.pages[0], 0)[0]
        };
        Curve {
            doc,
            selection,
            node,
            handle,
            centre,
        }
    }

    /// Drag `curve`'s handle from `from` to `at`.
    fn run(
        curve: &Curve,
        from: PagePt,
        at: PagePt,
        phase: Phase,
        shift: bool,
    ) -> (Option<PagePt>, Vec<Action>) {
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        let provider = curve.doc.page_objects();
        let preview = drag(
            Frame {
                ctx: &ctx,
                shift,
                node: curve.node,
                handle: curve.handle,
                from,
                at,
                phase,
                page_index: 0,
                page: curve.doc.pages.first(),
            },
            &curve.selection,
            provider.as_deref(),
            &mut actions,
        );
        (preview, actions)
    }

    /// The one committed handle position, in canvas space.
    fn committed(curve: &Curve, actions: &[Action]) -> PagePt {
        let [Action::Vector(VectorAction::MoveHandle { to, .. })] = actions else {
            panic!("one handle move, got {actions:?}");
        };
        pdfcer_gui_base::viewer::pdf_space_to_canvas(page_pt(to.x, to.y), &curve.doc.pages[0])
            .expect("on the page")
    }

    /// A drag still in flight commits nothing.
    #[test]
    fn a_drag_in_flight_commits_nothing() {
        let c = curve();
        let (preview, actions) = run(
            &c,
            c.centre,
            c.centre + PageVec::new(5.0, 6.0),
            Phase::InFlight,
            false,
        );
        assert!(preview.is_some());
        assert!(actions.is_empty(), "nothing commits before the release");
    }

    /// **Grabbing a handle off its centre does not move it.**
    #[test]
    fn a_handle_grabbed_off_centre_does_not_jump() {
        let c = curve();
        let press = c.centre + PageVec::new(4.0, -4.5);
        let (preview, _) = run(&c, press, press, Phase::InFlight, false);
        let preview = preview.expect("a preview");
        assert!(
            preview.distance(c.centre) < 1e-3,
            "the handle jumped {} pt on the press",
            preview.distance(c.centre)
        );
    }

    /// The handle moves by the pointer's travel, in the preview and in the
    /// file alike.
    #[test]
    fn a_handle_moves_by_the_pointers_travel() {
        let c = curve();
        let (press, travel) = (c.centre + PageVec::new(4.0, -4.5), PageVec::new(12.0, 7.0));
        let (preview, _) = run(&c, press, press + travel, Phase::InFlight, false);
        let (_, actions) = run(&c, press, press + travel, Phase::Complete, false);
        for at in [preview.expect("a preview"), committed(&c, &actions)] {
            assert!(at.distance(c.centre + travel) < 1e-3, "landed at {at:?}");
        }
    }

    /// A handle released where it was pressed writes nothing.
    #[test]
    fn a_release_without_travel_is_not_an_edit() {
        let c = curve();
        let press = c.centre + PageVec::new(4.0, -4.5);
        for shift in [false, true] {
            let (_, actions) = run(&c, press, press, Phase::Complete, shift);
            assert!(actions.is_empty(), "{actions:?}");
        }
    }

    /// A travel far below a point reaches the file: at the deepest zoom one
    /// pixel is this small.
    #[test]
    fn a_tiny_travel_is_committed_exactly() {
        let c = curve();
        let travel = PageVec::new(3.0e-9, -5.0e-9);
        let (_, actions) = run(&c, c.centre, c.centre + travel, Phase::Complete, false);
        let off = committed(&c, &actions) - (c.centre + travel);
        assert!(off.x.abs() < 1e-12 && off.y.abs() < 1e-12, "off by {off:?}");
    }

    /// Under Shift the tangent is exactly horizontal or vertical: the lock is
    /// applied after the grab offset, so the offset cannot tilt it.
    #[test]
    fn a_shift_lock_passes_through_the_anchor_exactly() {
        let c = curve();
        let anchor = {
            let provider = c.doc.page_objects().expect("the page decomposes");
            anchor(&c.selection, &provider, &c.doc.pages[0], c.node).expect("an anchor")
        };
        let press = c.centre + PageVec::new(4.0, -4.5);
        // Aimed 60 pt along and 9 pt off the anchor's row.
        let at = press + (anchor + PageVec::new(60.0, 9.0) - c.centre);
        let (preview, _) = run(&c, press, at, Phase::InFlight, true);
        let preview = preview.expect("a preview");
        assert!(
            (preview.y - anchor.y).abs() < 1e-4,
            "tilted: {preview:?} from {anchor:?}"
        );
        assert!((preview.x - anchor.x - 60.0).abs() < 1e-3, "{preview:?}");
    }

    /// With the page's objects gone, the drag refuses rather than sending the
    /// handle to the pointer.
    #[test]
    fn a_drag_without_a_model_shows_and_commits_nothing() {
        let c = curve();
        let ctx = egui::Context::default();
        for phase in [Phase::InFlight, Phase::Complete] {
            let mut actions = Vec::new();
            let frame = Frame {
                ctx: &ctx,
                shift: false,
                node: c.node,
                handle: c.handle,
                from: c.centre,
                at: c.centre,
                phase,
                page_index: 0,
                page: c.doc.pages.first(),
            };
            assert_eq!(drag(frame, &c.selection, None, &mut actions), None);
            assert!(actions.is_empty());
        }
    }

    /// The tether runs from the anchor to the handle, in that order.
    #[test]
    fn the_tether_runs_from_the_anchor() {
        let (from, v) = tether(PagePt::new(10.0, 10.0), PagePt::new(40.0, 30.0));
        assert_eq!(from, PagePt::new(10.0, 10.0));
        assert!((v.x - 30.0).abs() < 1e-6 && (v.y - 20.0).abs() < 1e-6);
    }
}

#[cfg(test)]
mod o69_tolerance_tests {
    use super::*;

    /// **An anchor is easier to hit than an object, and exactly as easy
    /// as its own control point** — `OPERATOR_REQUESTS.md` O69.
    #[test]
    fn an_anchor_is_caught_more_easily_than_an_object_and_as_easily_as_a_handle() {
        // Bound through locals rather than compared as literals, so clippy
        // reads them as values rather than as a constant assertion. The
        // property is about the RELATIONSHIP between two constants, which is
        // exactly what a `const` block would hide from a reader looking for
        // why one of them was changed.
        let node = pdfcer_gui_base::canvasmapping::NODE_SCREEN_TOLERANCE_PX;
        let object = pdfcer_gui_base::canvasmapping::SELECT_SCREEN_TOLERANCE_PX;
        let handle = GRAB_PX;
        assert!(
            node > object,
            "an anchor is a small target and must be more forgiving than a whole object"
        );
        assert!(
            (node - handle).abs() < f32::EPSILON,
            "an anchor must be no harder to hit than the control point hanging off it — \
             they were 6 and 8"
        );
    }
}
