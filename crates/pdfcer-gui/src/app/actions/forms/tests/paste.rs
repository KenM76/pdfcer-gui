use super::*;
use crate::app::state::OpenDoc;
use crate::app::state::open_local_fixture;
use pdfcer_forms::formclip::{FieldPastePolicy, PasteTooltip};
use pdfcer_gui_base::fieldaction::FieldPaste;
use pdfcer_gui_formdialogs::actions::paste::*;
use pdfcer_model::page_tree::Rect;

fn item(doc: &OpenDoc, source: &str, lly: f64, policy: FieldPastePolicy) -> FieldPaste {
    FieldPaste {
        page: 0,
        rect: Rect {
            llx: 300.0,
            lly,
            urx: 400.0,
            ury: lly + 20.0,
        },
        clip: doc
            .session
            .forms()
            .copy_field(source)
            .expect("copy")
            .to_bytes(),
        policy: Box::new(policy),
    }
}

fn new_field(name: &str) -> FieldPastePolicy {
    FieldPastePolicy::NewField {
        name: name.to_owned(),
        tooltip: PasteTooltip::Carry,
        copy_value: false,
        copy_actions: true,
    }
}

fn widgets(doc: &OpenDoc) -> Vec<(String, usize)> {
    pdfcer_forms::forms::parse_acroform(&doc.session.view())
        .expect("a form")
        .fields
        .iter()
        .map(|f| (f.fully_qualified_name.clone(), f.widgets.len()))
        .collect()
}

fn undo(doc: &mut OpenDoc) {
    std::sync::Arc::get_mut(&mut doc.session)
        .expect("sole owner in a test")
        .history_mut()
        .undo()
        .expect("one undo");
}

/// Two new fields land, both end up selected, and one Undo removes both.
#[test]
fn several_new_fields_paste_as_one_undo_step_and_stay_selected() {
    let mut doc = open_local_fixture("all-field-kinds.pdf");
    let before = widgets(&doc);
    let items = [
        item(&doc, "TextOne", 100.0, new_field("TextOne2")),
        item(&doc, "CheckOne", 140.0, new_field("CheckOne2")),
    ];
    many(&mut field_doc(&mut doc), &items);
    let after = widgets(&doc);
    assert_eq!(after.len(), before.len() + 2, "{after:?}");
    let selected: Vec<String> = doc
        .field_set
        .all(doc.selected_field.as_ref())
        .into_iter()
        .map(|f| f.field)
        .collect();
    assert_eq!(selected, ["TextOne2", "CheckOne2"]);
    undo(&mut doc);
    assert_eq!(widgets(&doc), before, "one Undo did not remove both");
}

/// Another box of a radio group and of a text field, in one step: the
/// radio goes by `add_radio_button`, which `paste_field` would refuse.
#[test]
fn another_box_of_a_radio_and_a_text_field_is_one_undo_step() {
    let mut doc = open_local_fixture("all-field-kinds.pdf");
    let before = widgets(&doc);
    let again = |name: &str| FieldPastePolicy::AdditionalWidget {
        existing: name.to_owned(),
    };
    let items = [
        item(&doc, "RadioGroup", 100.0, again("RadioGroup")),
        item(&doc, "TextOne", 140.0, again("TextOne")),
    ];
    many(&mut field_doc(&mut doc), &items);
    let grew: Vec<_> = widgets(&doc)
        .into_iter()
        .zip(&before)
        .filter(|(a, b)| a.1 == b.1 + 1)
        .map(|(a, _)| a.0)
        .collect();
    assert_eq!(grew.len(), 2, "both fields gain a box: {grew:?}");
    undo(&mut doc);
    assert_eq!(widgets(&doc), before, "one Undo did not remove both boxes");
}

/// Two fields pasted as a set land as new fields under engine-chosen
/// names, stay selected, and one Undo removes both.
#[test]
fn a_set_of_fields_pastes_through_paste_fields_as_one_step() {
    use pdfcer_forms::formclip::{FieldCopyNaming, FieldSetPastePolicy};
    let mut doc = open_local_fixture("all-field-kinds.pdf");
    let before = widgets(&doc);
    let bytes = doc
        .session
        .forms()
        .copy_fields(&["TextOne", "CheckOne"])
        .expect("copy")
        .to_bytes();
    let policy = FieldSetPastePolicy::NewFields {
        names: None,
        naming: FieldCopyNaming::default(),
        tooltip: PasteTooltip::Carry,
        copy_value: false,
        copy_actions: true,
    };
    set(&mut field_doc(&mut doc), 0, (300.0, 100.0), &bytes, &policy);
    assert_eq!(widgets(&doc).len(), before.len() + 2);
    let selected = doc.field_set.all(doc.selected_field.as_ref());
    assert_eq!(selected.len(), 2, "{selected:?}");
    assert!(
        selected
            .iter()
            .all(|f| f.field != "TextOne" && f.field != "CheckOne")
    );
    undo(&mut doc);
    assert_eq!(widgets(&doc), before, "one Undo did not remove both");
}
