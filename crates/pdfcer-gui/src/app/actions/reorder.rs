//! # `app::actions::reorder` — the `/Annots` order verbs bound to the funnel
//!
//! The verbs are `pdfcer_gui_formdialogs::actions::reorder`; this binds them to the
//! application's edit funnel.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/actions/reorder.md`.

use pdfcer_annot::annot_change::PageTabs;
use pdfcer_edit_error::EditError;
use pdfcer_gui_formdialogs::actions::reorder as verbs;
use pdfcer_gui_formdialogs::actions::reorder::ArrangeTo;
use pdfcer_gui_funnel::Funnel;
use pdfcer_model::object::ObjId;

use crate::app::state::OpenDoc;

const FUNNEL: Funnel<EditError> = super::funnel::funnel();

pub(super) fn reorder_annotations(doc: &mut OpenDoc, page: usize, order: &[ObjId]) {
    verbs::reorder_annotations(doc, FUNNEL, page, order);
}

pub(super) fn set_page_tabs(doc: &mut OpenDoc, page: usize, tabs: PageTabs) {
    verbs::set_page_tabs(doc, FUNNEL, page, tabs);
}

pub(super) fn arrange(doc: &mut OpenDoc, page: usize, id: ObjId, to: ArrangeTo) {
    verbs::arrange(doc, FUNNEL, page, id, to);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Against a REAL document through the app's funnel: the arithmetic
    // tests beside the verbs are a mirror, and a mirror cannot catch the
    // two halves disagreeing.

    /// The fixture. Three annotations on one page — `/Square`, `/Text`,
    /// `/FreeText` — all indirect, which is what a permutation is expressed
    /// over. `tools/gen-annots-with-everything-fixture.py` carries the argument
    /// for every key in it.
    const FIXTURE: &str = "annots-with-everything.pdf";

    /// The fixture's page-0 annotations, in `/Annots` order, by object id.
    fn ids(doc: &OpenDoc) -> Vec<ObjId> {
        let page = doc.pages.first().expect("the fixture has a page");
        pdfcer_annot::annot::page_annotations(&doc.session.graph(), page.id)
            .iter()
            .filter_map(|annot| annot.id)
            .collect()
    }

    /// **Bring to front puts the mark LAST in the file**, read back from
    /// the document rather than from the plan.
    #[test]
    fn bring_to_front_puts_the_mark_last_in_the_file() {
        let mut doc = crate::app::state::open_local_fixture(FIXTURE);
        let before = ids(&doc);
        assert!(
            before.len() >= 3,
            "the fixture must hold enough annotations for an order to be wrong: {before:?}"
        );
        let first = before[0];
        arrange(&mut doc, 0, first, ArrangeTo::Front);
        let after = ids(&doc);
        assert_eq!(
            after.last(),
            Some(&first),
            "front is the END of /Annots, because §12.5.6 paints in array order"
        );
        assert_eq!(
            after.len(),
            before.len(),
            "a reorder never adds or drops an entry"
        );
        let mut sorted_before = before.clone();
        let mut sorted_after = after.clone();
        sorted_before.sort_unstable_by_key(|id| (id.num, id.generation));
        sorted_after.sort_unstable_by_key(|id| (id.num, id.generation));
        assert_eq!(
            sorted_before, sorted_after,
            "the new order must be a PERMUTATION — the engine refuses anything else by name"
        );
    }

    /// **Send to back puts the mark first**, read back the same way.
    #[test]
    fn send_to_back_puts_the_mark_first_in_the_file() {
        let mut doc = crate::app::state::open_local_fixture(FIXTURE);
        let before = ids(&doc);
        let last = *before.last().expect("the fixture has annotations");
        arrange(&mut doc, 0, last, ArrangeTo::Back);
        let after = ids(&doc);
        assert_eq!(after.first(), Some(&last), "back is the START of /Annots");
    }

    /// **A single step moves exactly one place**, and it is the claim the
    /// brief asked to be honest about: a whole-array verb does not make a
    /// one-place move approximate, it makes it a permutation like any other.
    #[test]
    fn a_single_step_moves_exactly_one_place() {
        let mut doc = crate::app::state::open_local_fixture(FIXTURE);
        let before = ids(&doc);
        let middle = before[1];
        arrange(&mut doc, 0, middle, ArrangeTo::Forward);
        let after = ids(&doc);
        assert_eq!(
            after.iter().position(|id| *id == middle),
            Some(2),
            "Bring forward moves one place, not to the end: {before:?} -> {after:?}"
        );
        // …and the two it stepped over are otherwise undisturbed.
        assert_eq!(after[0], before[0], "nothing below it moved");
        assert_eq!(after[1], before[2], "exactly one entry swapped past it");
    }

    /// **A mark already at the front changes nothing and SAYS so.**
    #[test]
    fn a_mark_already_at_the_front_is_told_so() {
        let mut doc = crate::app::state::open_local_fixture(FIXTURE);
        let before = ids(&doc);
        let last = *before.last().expect("the fixture has annotations");
        let epoch = doc.edit_epoch;
        arrange(&mut doc, 0, last, ArrangeTo::Front);
        assert_eq!(ids(&doc), before, "nothing moved, so nothing changed");
        assert_eq!(
            doc.edit_epoch, epoch,
            "a command that changes nothing must not enter the undo log"
        );
        let said = crate::app::actions::last_edit_disclosure(epoch)
            .expect("a press that did nothing owes a sentence");
        assert!(
            said.notes
                .iter()
                .any(|note| note == crate::text::arrange::already_there(true)),
            "and the sentence must name WHICH end: {:?}",
            said.notes
        );
    }
}
