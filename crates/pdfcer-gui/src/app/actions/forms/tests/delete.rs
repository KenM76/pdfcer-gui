use super::*;
use crate::app::state::OpenDoc;
use crate::app::state::{SelectedField, open_local_fixture};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_forms::actions::delete::*;
use pdfcer_gui_statusbar::decline::recorded_for_test;

/// The `/Sig` field both certified fixtures carry, merged with its widget
/// on page 1. See `tools/gen-certified-fixture.py`.
fn certifier() -> SelectedField {
    SelectedField {
        field: "Certifier".to_owned(),
        widget: 0,
        page: 0,
    }
}

/// **The one fixture that is certified AND nested**, built by
/// `tools/gen-certified-nested-fixture.py`. See
/// [`the_certified_nested_fixture_is_both_certified_and_nested`] for what it
/// has to be, and that script's header for why nothing already on disk was
/// it.
const CERTIFIED_NESTED: &str = "certified-nested-form.pdf";

/// **The fixture contract for `certified-nested-form.pdf`, asserted
/// with the engine rather than by eye.**
#[test]
fn the_certified_nested_fixture_is_both_certified_and_nested() {
    // 1 — it loads. `open_local_fixture` asserts the file is on disk, calls
    //     `Document::load` and parses the page tree; any of the three
    //     failing panics here rather than further down.
    let doc = open_local_fixture(CERTIFIED_NESTED);

    // 2 — the certification refuses restructuring.
    assert!(
        doc.session.forms().deletion_refusal().is_some(),
        "the fixture is not certified, or its `/Perms /DocMDP` is not enforced: \
         `forbids_structural_change()` is `perms_enforced && signatures > 0`, so a \
         missing catalog `/Perms` entry OR a signature dictionary the census cannot \
         see leaves every structural gate open and phase F with nothing to withhold"
    );

    // 3 — and the field-name tree has an interior for it to withhold
    //     controls over. THE half every previous attempt got wrong.
    let view = doc.session.view();
    let form = pdfcer_forms::forms::parse_acroform(&view)
        .expect("the fixture carries an `/AcroForm` with fields");
    let groups: Vec<&str> = form
        .groups
        .iter()
        .map(|node| node.fully_qualified_name.as_str())
        .collect();
    assert_eq!(
        groups,
        ["Personal.Address", "Personal"],
        "★★★ `AcroForm::groups` must be non-empty AND two levels deep. Empty is the \
         failure that produced this fixture: `panels::forms::groups::section` returns \
         before drawing anything when it is, so the driven check finds no arm control \
         and passes having tested nothing. `walk_field` records a node only at its \
         `!child_fields.is_empty() && widget_kids.is_empty()` early return, so a bare \
         widget added to `Personal` or to `Address` would empty this list without \
         changing anything a reader would notice. Order is post-order, deepest first, \
         per core's own note on the field"
    );
    // The cascade the two-level shape exists for: three terminals hang off
    // the root, and one of them is a level shallower than the other two.
    let terminals: Vec<&str> = form
        .fields
        .iter()
        .map(|f| f.fully_qualified_name.as_str())
        .filter(|name| name.starts_with("Personal."))
        .collect();
    assert_eq!(
        terminals,
        [
            "Personal.Address.Zip",
            "Personal.Address.City",
            "Personal.Name"
        ],
        "deleting `Personal` must be a cascade the operator cannot predict — three \
         terminals and a second grouping node nobody named. `Personal.Name` sits one \
         level shallower on purpose: a walk with a single shared depth counter gets \
         exactly one of the two depths wrong, and a uniform tree would let that through"
    );

    // 4 — while FILLING is still permitted, which is what `/P 2` buys and
    //     what makes 2 and 3 a withholding rather than a dead panel.
    assert!(
        doc.session.forms().fill_refusal().is_none(),
        "★ filling is refused too, so the two gates no longer disagree and this fixture \
         cannot tell them apart. `/P 1` is the value that does this — \
         `check_certification_for_fill` refuses only at permission 1 — and a fixture at \
         `/P 1` passes phase F whether or not the shell distinguishes a structural \
         refusal from a total one"
    );
}

/// **A refused delete keeps the selection AND says something.**
#[test]
fn a_refused_widget_delete_keeps_the_selection_and_words_itself() {
    let mut doc = open_local_fixture("certified-comments.pdf");
    doc.selected_field = Some(certifier());
    let before = doc.edit_epoch;

    widget(&mut field_doc(&mut doc), "Certifier", 0);

    assert_eq!(doc.edit_epoch, before, "nothing may have been edited");
    assert_eq!(
        doc.selected_field,
        Some(certifier()),
        "the selection was cleared by a delete that did not happen — the \
         Properties panel's sentence explaining the refusal is drawn from it, \
         so this is the silence destroying its own explanation"
    );
    assert_eq!(
        recorded_for_test(),
        Some(Declined::FieldDeleteRefused),
        "a refusal must be a sentence, never a silence: `vector_edit`'s Err \
         arm writes one trace line and says nothing to the operator"
    );
}

/// **[`field`] has the identical shape, and it was checked rather
/// than assumed.**
#[test]
fn a_refused_field_delete_keeps_the_selection_and_words_itself() {
    let mut doc = open_local_fixture("certified-comments.pdf");
    doc.selected_field = Some(certifier());
    let before = doc.edit_epoch;

    field(&mut field_doc(&mut doc), "Certifier");

    assert_eq!(doc.edit_epoch, before, "nothing may have been edited");
    assert_eq!(doc.selected_field, Some(certifier()));
    assert_eq!(recorded_for_test(), Some(Declined::FieldDeleteRefused));
}

/// **The uncertified twin still deletes**, which is what makes the two
/// tests above evidence rather than a tautology.
#[test]
fn an_uncertified_document_still_deletes_and_then_clears_the_selection() {
    let mut doc = open_local_fixture("threaded-comments.pdf");
    doc.selected_field = Some(certifier());
    let before = doc.edit_epoch;

    widget(&mut field_doc(&mut doc), "Certifier", 0);

    assert_ne!(
        doc.edit_epoch, before,
        "the gate refused on the uncertified twin — an approval signature is \
         not an enforced certification, and a build that refuses here \
         withholds Delete from every signed document"
    );
    assert!(
        doc.selected_field.is_none(),
        "on success the selection must go: the widget it names no longer exists"
    );
}

/// Both boxes of one radio group plus a text field go in one undo step:
/// the second radio box is found after the first renumbers it, and one
/// Undo brings all three back.
#[test]
fn several_boxes_delete_as_one_undo_step() {
    let mut doc = open_local_fixture("all-field-kinds.pdf");
    let pick = |field: &str, widget| SelectedField {
        field: field.to_owned(),
        widget,
        page: 0,
    };
    let names = |doc: &OpenDoc| -> Vec<String> {
        pdfcer_forms::forms::parse_acroform(&doc.session.view())
            .expect("a form")
            .fields
            .iter()
            .map(|f| f.fully_qualified_name.clone())
            .collect()
    };
    let before = names(&doc);
    widgets(
        &mut field_doc(&mut doc),
        &[
            pick("RadioGroup", 0),
            pick("TextOne", 0),
            pick("RadioGroup", 1),
        ],
    );
    let after = names(&doc);
    assert_eq!(after.len() + 2, before.len(), "{after:?}");
    assert!(!after.iter().any(|n| n == "RadioGroup" || n == "TextOne"));
    std::sync::Arc::get_mut(&mut doc.session)
        .expect("sole owner in a test")
        .history_mut()
        .undo()
        .expect("one undo");
    assert_eq!(
        names(&doc),
        before,
        "one Undo did not restore all three boxes"
    );
}
