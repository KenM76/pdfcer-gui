//! # `canvas::selection::annot` — clicking the things pdfcer itself put on the page
//!
//! ## The gap this closes, and how long it was open
//!
//! `FEATURES.md` recorded it on 2026-08-17, under the Format contextual tab:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/selection/annot.md`.
//!
//! ## conventions: click-selects
//!
//! Corpus: `ui-conventions/click-selects.md`.
//!
//! - C1 shape-not-box: a candidate may carry its drawn segments, and where it
//!   does they are what is tested. Added 2026-08-20 on the operator's report;
//!   see [`hit`]'s header for the whole argument.
//! - C2 unfilled-interior: an unfilled square, circle or polygon, a line, a
//!   polyline and ink claim only their drawn ink (`markshape`). A filled shape
//!   and a revision cloud still claim their whole `/Rect`.
//! - C3 topmost-wins: `.rev()` over `/Annots`, which is paint order.
//! - C4 tolerance: none for a rect — the engine bakes the pen half-width into
//!   `/Rect` at authoring time, so a second one would double-count — and the
//!   canvas click tolerance for a segment, which has no width at all. Both
//!   stated at the call site.
//! - C5 segment-not-line: `distance_to_segment` clamps to the ends. Without it a
//!   short dimension line would claim a stripe across the sheet.
//! - C6 miss-deselects: owned by `canvas::interact`, which clears the annotation
//!   selection when a click in a mode that could have hit one did not.
//! - C7 drawn-equals-live: the ink is the target and the `/Rect` is the outline
//!   drawn AFTER selection, which is a different thing from a hover affordance —
//!   nothing here is painted as targetable that is not. If annotation hover
//!   highlighting is ever added it must highlight the shape, not the box.
//! - C8 stated-precedence: `gesture::press_kind` holds the whole order in one
//!   place, and an annotation click sits below every armed tool by construction.

use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, page_vec};
use std::collections::{BTreeMap, BTreeSet};

use pdfcer_annot::annot::page_annotations;
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Page;

use pdfcer_gui_base::canvasmapping::{annot_canvas_rect, oriented_canvas_quad};

use pdfcer_gui_base::annotkind::AnnotKind;

use pdfcer_gui_base::annotselection::AnnotTarget;

use pdfcer_gui_base::annotselection::AnnotSelection;

/// Every annotation on `page_index` that a click may select, topmost last.
/// `off` is the hidden layers: an annotation on one is not drawn, so it is
/// not selectable either.
pub fn selectable_on(
    view: &pdfcer_model::view::DocumentView<'_>,
    page: &Page,
    page_index: usize,
    ce_dimensions: &BTreeSet<ObjId>,
    shapes: &BTreeMap<ObjId, Vec<(PagePt, PagePt)>>,
    off: &BTreeSet<ObjId>,
) -> Vec<Candidate> {
    let mut out = Vec::new();
    for annot in page_annotations(view, page.id) {
        //
        // `hidden()` is `/F` bit 2 alone. `suppressed_on_screen()` is the
        // engine's own screen predicate, `hidden() || no_view()` (§12.5.3,
        // Table 165), and it is what the RENDERER asks before painting.
        //
        // ⇒ Until this line changed, a `/NoView` annotation was **selectable
        // with nothing drawn under the pointer**: an outline appeared around
        // blank paper, handles and all, on a mark the operator cannot see and
        // did not know was there. Found by the note pop-up track, which uses
        // `suppressed_on_screen` correctly and so **disagreed with the
        // selection layer about which annotations exist on screen** — reported
        // rather than fixed at the time because this file belonged to another
        // track that afternoon.
        //
        // The rule is that **the selection layer must ask the same question
        // the painter asked.** Two predicates over the same flags is exactly
        // the shape this project has been bitten by repeatedly: each half is
        // self-consistent, so no test of either half can see the disagreement.
        // Calling the engine's own predicate rather than spelling
        // `hidden() || no_view()` here is what keeps them from drifting again
        // when Table 165 gains a third bit.
        //
        // ⚠ A `/NoView` annotation is **not** invisible to the operator
        // altogether, and that is why this is a correction and not a
        // concealment: it still prints, the Comments panel still lists it, and
        // `pdfcer_gui_statusbar::notes` still counts it. R50's rule holds — *"a page
        // carrying content the operator cannot see is a fact they are entitled
        // to know"*. What it must not be is **clickable on a canvas that is not
        // drawing it.**
        if annot.is_widget() || annot.is_popup || annot.flags.suppressed_on_screen() {
            continue;
        }
        if annot
            .oc
            .is_some_and(|oc| pdfcer_annot::annot::oc_is_hidden(view, oc, off))
        {
            continue;
        }
        let subtype = String::from_utf8_lossy(&annot.subtype).into_owned();
        if matches!(subtype.as_str(), "Movie" | "PrinterMark" | "TrapNet") {
            continue;
        }
        // No id means no verb can name it, so selecting it could only ever
        // lead to a refusal — R83 again, at the earliest point it can be
        // applied. `page_annotations` reports an inline (direct) annotation
        // this way; the Comments panel lists those and says so.
        let Some(id) = annot.id else { continue };
        let Some(rect) = annot.rect else { continue };
        let Some(outline) = annot_canvas_rect([rect.llx, rect.lly, rect.urx, rect.ury], page)
        else {
            continue;
        };
        let kind = if ce_dimensions.contains(&id) {
            AnnotKind::CeDimension
        } else {
            AnnotKind::Markup
        };
        out.push(Candidate {
            target: AnnotTarget {
                page: page_index,
                id,
                kind,
                subtype,
                locked: annot.flags.locked(),
            },
            outline,
            // `filter` rather than `unwrap_or_default`: an EMPTY shape would
            // claim nothing and make the annotation unselectable, which is a
            // worse failure than claiming too much. Absent means "not known",
            // and not-known falls back to the rectangle.
            shape: shapes.get(&id).filter(|s| !s.is_empty()).cloned(),
            // The turned outline, and **only when it is actually turned**.
            //
            // `is_upright` answering `true` collapses to `None` right here
            // rather than at the painter, so every downstream consumer gets one
            // fact — *is there a second frame to honour?* — instead of each one
            // re-deciding what counts as upright. The unturned path is then
            // bit-for-bit the code it has always been, which is why this change
            // cannot regress the 99 % of annotations nobody has rotated.
            oriented: pdfcer_gui_base::annotquad::oriented(view, &annot)
                .filter(|q| !q.is_upright())
                .and_then(|q| oriented_canvas_quad(q.corners, page)),
        });
    }
    out
}

/// The annotation under `point`, or `None`.
#[must_use]
pub fn hit(candidates: &[Candidate], point: PagePt, tolerance: f64) -> Option<AnnotSelection> {
    hit_where(candidates, |c| c.claims(point, tolerance))
}

/// The topmost candidate `claims` accepts, as a selection.
fn hit_where(
    candidates: &[Candidate],
    claims: impl Fn(&Candidate) -> bool,
) -> Option<AnnotSelection> {
    candidates
        .iter()
        .rev()
        .find(|c| claims(c))
        .map(|c| AnnotSelection {
            target: c.target.clone(),
            outline: c.outline,
            oriented: c.oriented,
        })
}

/// One selectable annotation: what it is, the box to draw round it, and — when
/// it is known — the geometry it actually occupies.
#[derive(Debug, Clone)]
pub struct Candidate {
    /// What a verb would name.
    pub target: AnnotTarget,
    /// The `/Rect` in canvas space. **Always the outline that is drawn**, even
    /// when [`Self::shape`] is what decides the click — the operator needs to
    /// see the extent of what they selected, and a marching outline round a
    /// perimeter's ink would be the ink again.
    pub outline: PageRect,
    /// The drawn segments, canvas space, when this annotation's ink is known
    /// precisely. `None` means *not known*, and the rectangle stands.
    ///
    /// Never `Some(vec![])`: an empty shape would claim nothing and make the
    /// annotation unselectable, which is a worse failure than claiming too
    /// much. The builder drops to `None` instead.
    pub shape: Option<Vec<(PagePt, PagePt)>>,
    /// The artwork's four placed corners, canvas space — see
    /// [`AnnotSelection::oriented`], which this becomes on selection.
    ///
    /// **Carried but NOT hit-tested against**, deliberately. Narrowing the
    /// click target to the turned quad would be more precise and would be the
    /// wrong trade: `/Rect` already contains the pen half-width (the engine's
    /// own argument for testing it bare), and a turned mark is exactly the case
    /// where an operator's aim is least reliable. Selection stays generous;
    /// only the *drawing* gets more honest.
    pub oriented: Option<[PagePt; 4]>,
}

impl Candidate {
    /// Does a click at `point` land on this annotation?
    fn claims(&self, point: PagePt, tolerance: f64) -> bool {
        let Some(shape) = self.shape.as_deref() else {
            return self.outline.contains(point);
        };
        // The rectangle still gates the segment scan. It is a cheap reject
        // that cannot change the answer — every segment is inside the `/Rect`
        // by construction — and on a sheet carrying hundreds of dimensions it
        // is the difference between one containment test per annotation and a
        // distance calculation per segment per annotation, on every click.
        //
        // Expanded by the tolerance, because a segment ON the boundary is
        // hittable from just outside it.
        if !self.outline.expand(tolerance).contains(point) {
            return false;
        }
        shape
            .iter()
            .any(|(a, b)| distance_to_segment(point, *a, *b) <= tolerance)
    }
}

/// Shortest distance from `p` to the segment `a`–`b`, in canvas units.
fn distance_to_segment(p: PagePt, a: PagePt, b: PagePt) -> f64 {
    let (abx, aby) = (b.x - a.x, b.y - a.y);
    let len_sq = abx.mul_add(abx, aby * aby);
    if len_sq <= f64::EPSILON {
        return p.distance(a);
    }
    let t = (((p.x - a.x) * abx) + ((p.y - a.y) * aby)) / len_sq;
    let t = t.clamp(0.0, 1.0);
    p.distance(PagePt::new(abx.mul_add(t, a.x), aby.mul_add(t, a.y)))
}

/// Every selectable annotation a select band catches on `page_index`, in
/// paint order: a window band takes those whose outline it contains, a
/// crossing band those it touches. `rect` is in canvas space.
#[must_use]
pub fn in_band(
    doc: &pdfcer_gui_base::opendoc::OpenDoc,
    page_index: usize,
    rect: PageRect,
    crossing: bool,
) -> Vec<AnnotSelection> {
    let Some(page) = doc.pages.get(page_index) else {
        return Vec::new();
    };
    let ce = pdfcer_gui_annots::comments::model::ce_dimension_annots(&doc.session);
    let view = doc.session.view();
    selectable_on(
        &view,
        page,
        page_index,
        &ce,
        &BTreeMap::new(),
        &doc.hidden_layers(),
    )
    .into_iter()
    .filter(|c| {
        if crossing {
            rect.intersects(c.outline)
        } else {
            rect.contains_rect(c.outline)
        }
    })
    .map(|c| AnnotSelection {
        target: c.target,
        outline: c.outline,
        oriented: c.oriented,
    })
    .collect()
}

/// Whether the pick filter and the mode let `target` be selected: its
/// class's row, and for a link Edit, where a link is not followed.
#[must_use]
pub fn pickable(
    pick: &pdfcer_gui_base::pick::PickFilter,
    caps: &pdfcer_gui_base::modecapability::Capabilities,
    target: &AnnotTarget,
) -> bool {
    use pdfcer_gui_base::pick::PickClass;
    let class = PickClass::of_annot_subtype(target.kind, &target.subtype);
    pick.allows(class) && (class != PickClass::Link || caps.edit_content)
}

/// **Which annotation is under `point`** — the whole question, in one call.
#[must_use]
pub fn under_pointer(
    doc: &pdfcer_gui_base::opendoc::OpenDoc,
    page_index: usize,
    point: PagePt,
    map: &pdfcer_gui_base::canvasmapping::PageMapping,
) -> Option<AnnotSelection> {
    let page = doc.pages.get(page_index)?;
    let ce = pdfcer_gui_annots::comments::model::ce_dimension_annots(&doc.session);
    // The ce dimensions' ACTUAL INK, so that a click inside a dimension's
    // bounding box but not on it reaches the drawing underneath. See [`hit`]'s
    // header for the operator's report and the argument; the shapes come from
    // the same segment function the dimension is DRAWN from, so what is
    // clickable and what is visible cannot drift apart.
    let mut shapes = pdfcer_gui_measure::dimdrag::annot_shapes(doc, &ce);
    // Every other markup's drawn ink, so an unfilled box or a line does not
    // claim the paper inside its `/Rect` from a markup underneath it.
    for (id, segments) in super::markshape::markup_shapes(doc, page) {
        shapes.entry(id).or_insert(segments);
    }
    let view = doc.session.view();
    let candidates = selectable_on(&view, page, page_index, &ce, &shapes, &doc.hidden_layers());
    let tolerance = map.tolerance();
    // A ce dimension's value text is part of it: its segments do not cover
    // the text, so the engine's own label box claims a click there too. Baked
    // only for a dimension whose `/Rect` (which holds the text) holds the
    // click, so a click costs one bake at most per dimension under it.
    let on_text = |c: &Candidate| {
        c.target.kind == AnnotKind::CeDimension
            && c.outline.expand(tolerance).contains(point)
            && pdfcer_gui_measure::dimlabel::canvas_quad_of(doc, page, c.target.id).is_some_and(
                |q| {
                    pdfcer_gui_measure::dimlabel::inside(
                        q.map(|corner| map.to_screen(corner)),
                        map.to_screen(point),
                        map.page_vec_to_screen(page_vec(tolerance, 0.0)).x,
                    )
                },
            )
    };
    hit_where(&candidates, |c| c.claims(point, tolerance) || on_text(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(id: u32, kind: AnnotKind) -> AnnotTarget {
        AnnotTarget {
            page: 0,
            id: ObjId::new(id, 0),
            kind,
            subtype: "Square".to_owned(),
            locked: false,
        }
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> PageRect {
        PageRect::from_min_size(PagePt::new(x, y), page_vec(w, h))
    }

    /// **The topmost annotation wins, not the first one found.**
    #[test]
    fn the_last_painted_annotation_takes_the_click() {
        let candidates = vec![
            boxed(target(1, AnnotKind::Markup), rect(0.0, 0.0, 100.0, 100.0)),
            boxed(target(2, AnnotKind::Markup), rect(20.0, 20.0, 40.0, 40.0)),
        ];
        let hit = hit(&candidates, PagePt::new(30.0, 30.0), TOL).expect("the overlap is a hit");
        assert_eq!(hit.target.id, ObjId::new(2, 0), "the topmost must win");

        // …and outside the upper one, the lower one still takes it.
        let hit = hit_outside(&candidates);
        assert_eq!(hit.target.id, ObjId::new(1, 0));
    }

    fn hit_outside(candidates: &[Candidate]) -> AnnotSelection {
        hit(candidates, PagePt::new(5.0, 5.0), TOL).expect("inside the lower one only")
    }

    /// The click tolerance these tests use. Small, and the shape tests are
    /// built to be unambiguous at it rather than to probe its exact value —
    /// a test tuned to a tolerance breaks when the tolerance is retuned, and
    /// says nothing about the rule it was meant to pin.
    const TOL: f64 = 3.0;

    /// A candidate with no known shape: the rectangle is the truth, which is
    /// the right answer for a stamp, a highlight or a sticky note.
    fn boxed(target: AnnotTarget, outline: PageRect) -> Candidate {
        Candidate {
            target,
            outline,
            shape: None,
            oriented: None,
        }
    }

    /// A candidate whose ink is known — a ce dimension.
    fn inked(target: AnnotTarget, outline: PageRect, shape: Vec<(PagePt, PagePt)>) -> Candidate {
        Candidate {
            target,
            outline,
            shape: Some(shape),
            oriented: None,
        }
    }

    /// **The operator's report of 2026-08-20, as one test.**
    #[test]
    fn a_click_in_a_dimensions_empty_space_does_not_select_it() {
        let l_shape = vec![
            (PagePt::new(0.0, 0.0), PagePt::new(0.0, 100.0)),
            (PagePt::new(0.0, 100.0), PagePt::new(100.0, 100.0)),
        ];
        let candidates = vec![inked(
            target(1, AnnotKind::CeDimension),
            rect(0.0, 0.0, 100.0, 100.0),
            l_shape,
        )];

        assert!(
            hit(&candidates, PagePt::new(60.0, 30.0), TOL).is_none(),
            "the middle of the box is empty air and belongs to whatever is behind it"
        );
        assert!(
            hit(&candidates, PagePt::new(1.0, 50.0), TOL).is_some(),
            "…and the ink itself is still hittable"
        );
        assert!(
            hit(&candidates, PagePt::new(50.0, 99.0), TOL).is_some(),
            "…on every segment, not just the first"
        );
    }

    /// The tolerance is what makes a hairline clickable at all, and it is
    /// bounded: a segment is a SEGMENT, not an infinite line.
    #[test]
    fn a_segment_does_not_claim_the_line_it_lies_on() {
        let arm = vec![(PagePt::new(0.0, 50.0), PagePt::new(20.0, 50.0))];
        let candidates = vec![inked(
            target(1, AnnotKind::CeDimension),
            rect(0.0, 0.0, 100.0, 100.0),
            arm,
        )];
        assert!(
            hit(&candidates, PagePt::new(10.0, 50.0), TOL).is_some(),
            "on it"
        );
        assert!(
            hit(&candidates, PagePt::new(80.0, 50.0), TOL).is_none(),
            "level with it, far past its end — a different thing entirely"
        );
    }

    /// A shape-less candidate still behaves exactly as it did. A stamp's
    /// rectangle IS the stamp, and nothing about this change may make one
    /// harder to click.
    #[test]
    fn an_annotation_with_no_known_shape_still_uses_its_rectangle() {
        let candidates = vec![boxed(
            target(1, AnnotKind::Markup),
            rect(0.0, 0.0, 100.0, 100.0),
        )];
        assert!(hit(&candidates, PagePt::new(50.0, 50.0), TOL).is_some());
    }

    /// A click on blank paper selects nothing.
    #[test]
    fn a_click_outside_every_annotation_is_not_a_hit() {
        let candidates = vec![boxed(
            target(1, AnnotKind::Markup),
            rect(0.0, 0.0, 10.0, 10.0),
        )];
        assert!(hit(&candidates, PagePt::new(50.0, 50.0), TOL).is_none());
        assert!(hit(&[], PagePt::new(0.0, 0.0), TOL).is_none());
    }

    /// The kind survives the hit test.
    #[test]
    fn a_ce_dimension_stays_a_ce_dimension() {
        let candidates = vec![boxed(
            target(7, AnnotKind::CeDimension),
            rect(0.0, 0.0, 50.0, 50.0),
        )];
        let hit = hit(&candidates, PagePt::new(10.0, 10.0), TOL).expect("a hit");
        assert_eq!(hit.target.kind, AnnotKind::CeDimension);
    }
    /// **The selection layer asks the SAME question the painter asked.**
    #[test]
    fn an_annotation_the_canvas_does_not_draw_cannot_be_clicked() {
        use pdfcer_annot::annot::AnnotFlags;
        use pdfcer_model::object::{Dict, Name, Object};

        // The three states, spelled from the engine's own bit constants so a
        // renumbering cannot leave this test asserting about the wrong flag.
        let plain = AnnotFlags(0);
        let hidden = AnnotFlags(AnnotFlags::HIDDEN);
        let no_view = AnnotFlags(AnnotFlags::NO_VIEW);

        // The positive control. Without it, a filter that rejected EVERYTHING
        // would satisfy the two assertions below and this test would be a
        // statement about nothing.
        assert!(
            !plain.suppressed_on_screen(),
            "an ordinary annotation must remain selectable, or this test is \
             asserting that the canvas selects nothing at all"
        );

        assert!(
            hidden.suppressed_on_screen(),
            "Hidden was already excluded and must stay excluded"
        );
        assert!(
            no_view.suppressed_on_screen(),
            "NoView is drawn by nothing, so a click on it would put an outline \
             and handles around blank paper — this is the case `hidden()` alone \
             let through"
        );

        // And the identity that keeps the two layers from drifting apart
        // again: the predicate this file filters on IS the predicate the
        // painter filters on. Asserted as an equality of derivations rather
        // than by repeating the expression, so a third bit added to Table 165
        // moves both at once.
        for flags in [plain, hidden, no_view] {
            assert_eq!(
                flags.suppressed_on_screen(),
                flags.hidden() || flags.no_view(),
                "the screen predicate must stay the engine's, not a copy"
            );
        }

        // **AND THE CALL SITE, which is the half that actually catches a
        // regression here.** Everything above is a contract test on
        // `AnnotFlags`, and every line of it passes on a build where
        // `selectable_on` still filters on `hidden()` alone — which is exactly
        // the vacuous shape this project keeps meeting. So drive the real
        // function over a real `/Annots` list.
        //
        // Hand-built graph rather than a fixture, for `notepopup::model`'s
        // stated reason: the subject is **one flag**, and a fixture would make
        // the assertion depend on a file, a page tree and an `/Annots` walk —
        // three things that can fail for reasons this assertion is not about.
        // There is also no fixture in either corpus carrying `/NoView`, which
        // is the deeper reason the defect survived.
        let square = |num: u32, flags: u32| {
            let mut d = Dict::new();
            d.insert(Name::from(b"Type"), Object::Name(Name::from(b"Annot")));
            d.insert(Name::from(b"Subtype"), Object::Name(Name::from(b"Square")));
            d.insert(Name::from(b"F"), Object::Integer(i64::from(flags)));
            d.insert(
                Name::from(b"Rect"),
                Object::Array(vec![
                    Object::Integer(10),
                    Object::Integer(10),
                    Object::Integer(60),
                    Object::Integer(60),
                ]),
            );
            (ObjId::new(num, 0), Object::Dict(d))
        };

        let page_id = ObjId::new(1, 0);
        let mut page_dict = Dict::new();
        page_dict.insert(Name::from(b"Type"), Object::Name(Name::from(b"Page")));
        page_dict.insert(
            Name::from(b"Annots"),
            Object::Array(vec![
                Object::Reference(ObjId::new(2, 0)),
                Object::Reference(ObjId::new(3, 0)),
            ]),
        );

        let graph = Loose(vec![
            (page_id, Object::Dict(page_dict)),
            square(2, 0),                   // ordinary
            square(3, AnnotFlags::NO_VIEW), // drawn by nothing
        ]);
        let page = Page::with_boxes(
            page_id,
            pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, 612.0, 792.0),
            pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, 612.0, 792.0),
            0,
        );

        let view = pdfcer_model::view::DocumentView::new(
            &graph,
            &[],
            pdfcer_model::PdfVersion { major: 1, minor: 7 },
        );
        let ids: Vec<u32> = selectable_on(
            &view,
            &page,
            0,
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeSet::new(),
        )
        .into_iter()
        .map(|c| c.target.id.num)
        .collect();

        assert_eq!(
            ids,
            vec![2],
            "the ordinary square must be selectable and the /NoView one must \
             not — a click on it would put an outline and handles around blank \
             paper. Got {ids:?}"
        );
    }

    /// A graph of loose objects, for the call-site half of the test above.
    struct Loose(Vec<(ObjId, pdfcer_model::object::Object)>);

    impl pdfcer_model::graph::ObjectGraph for Loose {
        fn value(&self, id: ObjId) -> Option<&pdfcer_model::object::Object> {
            self.0.iter().find(|(o, _)| *o == id).map(|(_, v)| v)
        }
        fn trailer_entry(&self, _key: &[u8]) -> Option<&pdfcer_model::object::Object> {
            None
        }
    }

    /// An annotation on a hidden layer is not drawn, so it is not offered.
    #[test]
    fn an_annotation_on_a_hidden_layer_is_not_selectable() {
        let path = pdfcer_gui_base::opendoc::fixtures::engine_fixture("layers/ocmd-membership.pdf");
        let doc = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
        let pages = pdfcer_model::page_tree::pages(&doc).expect("a page tree");
        let view = doc.view();
        let count = |off: &BTreeSet<ObjId>| {
            selectable_on(&view, &pages[0], 0, &BTreeSet::new(), &BTreeMap::new(), off).len()
        };
        let all: BTreeSet<ObjId> = pdfcer_core::layers::read_layers(&view)
            .layers
            .iter()
            .map(|l| l.id)
            .collect();
        let shown = count(&BTreeSet::new());
        assert!(
            shown > 0,
            "the fixture must offer something, or this is vacuous"
        );
        assert!(
            count(&all) < shown,
            "hiding every layer must withdraw annotations"
        );
    }
}
