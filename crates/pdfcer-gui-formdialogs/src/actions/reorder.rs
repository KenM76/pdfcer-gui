//! # `actions::reorder` — putting a page's annotations in a new order
//!
//! The `/Annots` order verbs: the Tab-order reorder, `/Tabs`, and Arrange.
//! `OPERATOR_REQUESTS.md` O99.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions/reorder.md`.

use pdfcer_edit_error::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;
use pdfcer_model::object::ObjId;

/// **Put a page's annotations in a new order** — `OPERATOR_REQUESTS.md` O99.
pub fn reorder_annotations(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    order: &[pdfcer_model::object::ObjId],
) {
    funnel.run(doc, "reorder-annotations", page, 1, |session| {
        session
            .annotations_mut()
            .reorder_annotations(page, order)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    //
                    // `moved=` beside `entries=`, because a reorder that moved
                    // nothing and a reorder that moved everything produce the same
                    // `entries` and want opposite readings.
                    format!(
                        "reorder-annotations-applied page={page} entries={} moved={} \
                     non_widgets={} pinned={} copied={}",
                        outcome.entries,
                        outcome.moved,
                        outcome.non_widgets_moved,
                        outcome.pinned,
                        outcome.array_copied
                    )
                });
                let mut notes = Vec::new();
                if outcome.non_widgets_moved > 0 {
                    notes.push(crate::text::forms::reorder_moved_non_widgets(
                        outcome.non_widgets_moved,
                    ));
                }
                if outcome.pinned > 0 {
                    notes.push(crate::text::forms::reorder_pinned(outcome.pinned));
                }
                if outcome.array_copied {
                    notes.push(crate::text::forms::reorder_copied_shared_array().to_owned());
                }
                notes
            })
    });
}

// ===========================================================================
// Z-ORDER — the operator's half of the same array
// ===========================================================================

/// Write or remove page `page`'s `/Tabs`. The engine's refusals reach the
/// status line through `vector_edit`; an unchanged value records nothing.
pub fn set_page_tabs(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    tabs: pdfcer_annot::annot_change::PageTabs,
) {
    let chosen = pdfcer_gui_forms::panel::tab_order::choice_name(&tabs);
    funnel.run(doc, "set-page-tabs", page, 1, |session| {
        session
            .page_ops_mut()
            .set_page_tabs(page, tabs.clone())
            .map(|before| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "page-tabs-set page={page} before={} after={}",
                        pdfcer_gui_forms::panel::tab_order::tabs_name(&before),
                        pdfcer_gui_forms::panel::tab_order::tabs_name(&tabs)
                    )
                });
                vec![crate::text::forms::page_tabs_set(page + 1, &chosen)]
            })
    });
}

pub use pdfcer_gui_base::subactions::ArrangeTo;

/// **Put one markup annotation at a new depth in its page's paint order.**
pub fn arrange(
    doc: &mut OpenDoc,
    funnel: Funnel<EditError>,
    page: usize,
    id: ObjId,
    to: ArrangeTo,
) {
    let Some(order) = plan(doc, page, id, to) else {
        return;
    };
    funnel.run(doc, "arrange-annotation", page, 1, |session| {
        session
            .annotations_mut()
            .reorder_annotations(page, &order)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    //
                    // `widgets=` beside `non_widgets=`, because this caller's
                    // disclosure is the difference and a reader of the trace should
                    // not have to do the subtraction to check it.
                    format!(
                        "arrange-annotation-applied page={page} to={to:?} entries={} moved={} \
                     widgets={} non_widgets={} pinned={} trap_net={} copied={}",
                        outcome.entries,
                        outcome.moved,
                        outcome.moved.saturating_sub(outcome.non_widgets_moved),
                        outcome.non_widgets_moved,
                        outcome.pinned,
                        outcome.trap_net_pinned,
                        outcome.array_copied
                    )
                });
                let mut notes = Vec::new();
                // FIRST, because it is the one that says the command may not have
                // done what the operator asked. `record_notes` joins them behind one
                // lead-in and *"the first sentence is the one an operator reads if
                // they read only one"*.
                if outcome.pinned > 0 {
                    notes.push(crate::text::arrange::pinned(outcome.pinned));
                }
                if outcome.trap_net_pinned {
                    notes.push(crate::text::arrange::trap_net_stays_last().to_owned());
                }
                let widgets_moved = outcome.moved.saturating_sub(outcome.non_widgets_moved);
                if widgets_moved > 0 {
                    notes.push(crate::text::arrange::tab_order_changed(widgets_moved));
                }
                if outcome.array_copied {
                    notes.push(crate::text::arrange::copied_shared_list().to_owned());
                }
                notes
            })
    });
}

/// The list to hand the engine, or `None` when there is nothing to do and the
/// reason has already been said.
///
fn plan(doc: &OpenDoc, page: usize, id: ObjId, to: ArrangeTo) -> Option<Vec<ObjId>> {
    let page_ref = doc.pages.get(page)?;
    let all = pdfcer_annot::annot::page_annotations(&doc.session.graph(), page_ref.id);

    // The two lists the permutation is built from. `page_annotations` skips null
    // and non-dictionary entries, so its positions and the raw array's diverge —
    // which is exactly why the engine takes ids and checks them rather than
    // trusting an index, and why nothing here counts positions in the file.
    let mut movable: Vec<ObjId> = Vec::with_capacity(all.len());
    let mut layers: Vec<Layer> = Vec::with_capacity(all.len());
    let mut trap_nets: Vec<ObjId> = Vec::new();
    for annot in &all {
        let Some(annot_id) = annot.id else {
            // No id, so nothing can name it: omitting it IS the request to pin
            // it. Counted by the engine and disclosed by the caller.
            continue;
        };
        if annot.subtype == b"TrapNet" {
            trap_nets.push(annot_id);
        } else {
            movable.push(annot_id);
            layers.push(Layer {
                drawn: !annot.is_popup && !annot.flags.suppressed_on_screen(),
                rect: annot.rect.map(|r| [r.llx, r.lly, r.urx, r.ury]),
            });
        }
    }

    let Some(from) = movable.iter().position(|entry| *entry == id) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("arrange-annotation-declined page={page} reason=not-listed-on-this-page")
        });
        return None;
    };

    let target = target_of(&layers, from, to);
    if target == from {
        // A command that changes nothing must SAY so. The engine would report
        // `moved == 0` and that is *"a success with nothing to say"* for a drag
        // that ended where it started — but this operator pressed a labelled
        // button on purpose, and a press that neither moves anything nor says
        // anything is indistinguishable from a broken control. Answered before
        // the engine is called, so no command is recorded and no epoch moves.
        pdfcer_gui_base::editdisclosure::record_note(
            doc.edit_epoch,
            crate::text::arrange::already_there(to.toward_front()).to_owned(),
        );
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("arrange-annotation-declined page={page} to={to:?} reason=already-there")
        });
        return None;
    }

    let entry = movable.remove(from);
    movable.insert(target, entry);
    // The trap network goes back on the end, where §12.5.6.21 requires it.
    movable.extend(trap_nets);
    Some(movable)
}

/// One stacking entry as a step sees it: whether the canvas paints it, and its
/// `/Rect` as `[llx, lly, urx, ury]`.
#[derive(Debug, Clone, Copy)]
struct Layer {
    drawn: bool,
    rect: Option<[f64; 4]>,
}

/// Where the entry at `from` lands. Front and Back are the ends of the list. A
/// step passes the nearest painted entry it overlaps, or the nearest painted
/// entry when it overlaps none, so it always changes what the operator sees: a
/// popup or a hidden entry beside it is passed over with it, never stepped
/// past alone. `from` when there is nothing painted that way.
fn target_of(layers: &[Layer], from: usize, to: ArrangeTo) -> usize {
    let forward = match to {
        ArrangeTo::Front => return layers.len().saturating_sub(1),
        ArrangeTo::Back => return 0,
        ArrangeTo::Forward => true,
        ArrangeTo::Backward => false,
    };
    let me = layers.get(from).and_then(|l| l.rect);
    let overlaps = |l: &Layer| match (me, l.rect) {
        (Some(a), Some(b)) => a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3],
        _ => false,
    };
    let toward: Vec<usize> = if forward {
        (from + 1..layers.len()).collect()
    } else {
        (0..from).rev().collect()
    };
    let painted = || toward.iter().copied().filter(|&i| layers[i].drawn);
    painted()
        .find(|&i| overlaps(&layers[i]))
        .or_else(|| painted().next())
        .unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Front is the END of the array.**
    #[test]
    fn front_is_the_end_of_the_array() {
        assert!(ArrangeTo::Front.toward_front());
        assert!(ArrangeTo::Forward.toward_front());
        assert!(!ArrangeTo::Back.toward_front());
        assert!(!ArrangeTo::Backward.toward_front());
    }

    /// **The four destinations are four different requests.**
    #[test]
    fn the_four_destinations_are_distinct() {
        let all = [
            ArrangeTo::Front,
            ArrangeTo::Forward,
            ArrangeTo::Backward,
            ArrangeTo::Back,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    fn plain(n: usize) -> Vec<Layer> {
        vec![
            Layer {
                drawn: true,
                rect: None
            };
            n
        ]
    }

    fn at(x: f64, drawn: bool) -> Layer {
        Layer {
            drawn,
            rect: Some([x, 0.0, x + 10.0, 10.0]),
        }
    }

    /// **The ends of the array are the ends of the stack**, and a step is
    /// one place among painted entries.
    #[test]
    fn the_ends_of_the_array_are_the_ends_of_the_stack() {
        let l = plain(5);
        assert_eq!(target_of(&l, 2, ArrangeTo::Front), 4, "front is LAST");
        assert_eq!(target_of(&l, 2, ArrangeTo::Back), 0, "back is FIRST");
        assert_eq!(target_of(&l, 2, ArrangeTo::Forward), 3);
        assert_eq!(target_of(&l, 2, ArrangeTo::Backward), 1);
    }

    /// **Neither end runs off the array.**
    #[test]
    fn a_step_past_either_end_stays_where_it_is() {
        let l = plain(5);
        assert_eq!(target_of(&l, 4, ArrangeTo::Forward), 4);
        assert_eq!(target_of(&l, 0, ArrangeTo::Backward), 0);
        assert_eq!(target_of(&l, 4, ArrangeTo::Front), 4);
        assert_eq!(target_of(&l, 0, ArrangeTo::Back), 0);
        assert_eq!(target_of(&plain(1), 0, ArrangeTo::Front), 0);
        assert_eq!(target_of(&[], 0, ArrangeTo::Front), 0);
    }

    /// **A step passes a popup with it rather than stopping on it.**
    #[test]
    fn a_step_passes_over_what_is_not_painted() {
        let l = [at(0.0, true), at(0.0, false), at(0.0, true)];
        assert_eq!(target_of(&l, 0, ArrangeTo::Forward), 2);
        assert_eq!(target_of(&l, 2, ArrangeTo::Backward), 0);
        let only_hidden = [at(0.0, true), at(0.0, false)];
        assert_eq!(target_of(&only_hidden, 0, ArrangeTo::Forward), 0);
    }

    /// **A step passes the nearest markup it overlaps**, so the press changes
    /// the picture, not just the file.
    #[test]
    fn a_step_passes_the_nearest_overlapping_markup() {
        let l = [at(0.0, true), at(100.0, true), at(5.0, true)];
        assert_eq!(target_of(&l, 0, ArrangeTo::Forward), 2);
        assert_eq!(target_of(&l, 2, ArrangeTo::Backward), 0);
        let apart = [at(0.0, true), at(100.0, true), at(200.0, true)];
        assert_eq!(target_of(&apart, 0, ArrangeTo::Forward), 1);
    }

    /// The fixture `crates/pdfcer-gui`'s Arrange tests also open.
    const FIXTURE: &str = "annots-with-everything.pdf";

    /// **A mark that is not on the page it claims is refused, not guessed at.**
    #[test]
    fn an_id_this_page_does_not_list_plans_nothing() {
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture(FIXTURE);
        assert!(
            plan(&doc, 0, ObjId::new(9999, 0), ArrangeTo::Front).is_none(),
            "an id the page does not list cannot be permuted into it"
        );
    }
}
