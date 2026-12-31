use super::*;
use pdfcer_gui_formdialogs::actions::groups::*;
use pdfcer_gui_forms::panel::armed::armed;

/// **The engine's own two-level form**: `Personal.Name` and
/// `Personal.Address.Zip`, so `Personal` and `Personal.Address` are both
/// grouping nodes and the second is emptied by deleting the first.
const FIXTURE: &str = "forms/nested-form.pdf";
/// The node this asks about — the root of the subtree, so both of its
/// terminals and both grouping nodes are in the removal set.
const GROUP: &str = "Personal";

/// The whole two-press protocol, end to end, against a real engine.
#[test]
fn a_preview_is_taken_then_confirmed_and_retires_itself() {
    let mut doc = crate::app::state::open_fixture(FIXTURE);

    // 1 — arm.
    arm(&mut field_doc(&mut doc), Some(GROUP.to_owned()));
    let live = armed(doc.edit_epoch).expect(
        "the preview must reach the store: without it the panel draws a destructive \
         confirmation with no numbers in it",
    );
    assert_eq!(live.preview.group_name, GROUP);
    assert_eq!(
        live.preview.terminals.len(),
        3,
        "`nested-form.pdf` files three terminals under `{GROUP}`: {:?}",
        live.preview.terminals
    );
    assert!(
        live.preview.nodes_removed >= 2,
        "★ the cascade is the point: deleting `{GROUP}` also empties \
         `Personal.Address`, a node the operator never named, and the disclosure has to \
         say so. Got {} node(s): {:?}",
        live.preview.nodes_removed,
        live.preview.nodes,
    );

    // 2 — invisible at any other revision.
    let taken_at = doc.edit_epoch;
    assert!(
        armed(taken_at.wrapping_add(1)).is_none(),
        "an edit or a redo moved past it"
    );
    assert!(
        armed(taken_at.wrapping_sub(1)).is_none(),
        "an undo moved behind it"
    );

    // 3 — confirm.
    delete(&mut field_doc(&mut doc), GROUP);
    assert_eq!(
        doc.edit_epoch,
        taken_at.wrapping_add(1),
        "★ ONE undo entry for one operator gesture. A loop of `delete_field` would have \
         moved the epoch twice and made Ctrl+Z peel the subtree back one field at a time."
    );
    let view = doc.session.view();
    let form = pdfcer_forms::forms::parse_acroform(&view).expect("the form survives");
    assert!(
        !form
            .groups
            .iter()
            .any(|g| g.fully_qualified_name.starts_with(GROUP)),
        "the named node and the one beneath it are both gone: {:?}",
        form.groups
            .iter()
            .map(|g| &g.fully_qualified_name)
            .collect::<Vec<_>>()
    );
    assert!(
        !form
            .fields
            .iter()
            .any(|f| f.fully_qualified_name.starts_with(GROUP)),
        "every terminal beneath it went with it"
    );

    // 4 — the preview retired itself, with nothing having cleared it.
    assert!(
        armed(doc.edit_epoch).is_none(),
        "★★★ the epoch rule, which is the reason nothing has to remember to clear this: \
         a confirmed deletion moves the epoch, and the block describing what WOULD go \
         must not survive into a document where it already has"
    );
}

/// **Cancel changes nothing and clears the block.**
#[test]
fn cancelling_clears_the_block_and_edits_nothing() {
    let mut doc = crate::app::state::open_fixture(FIXTURE);
    let before = doc.edit_epoch;

    arm(&mut field_doc(&mut doc), Some(GROUP.to_owned()));
    assert!(armed(doc.edit_epoch).is_some(), "armed");
    assert_eq!(doc.edit_epoch, before, "a preview writes nothing");

    arm(&mut field_doc(&mut doc), None);
    assert!(armed(doc.edit_epoch).is_none(), "Cancel clears it");
    assert_eq!(doc.edit_epoch, before, "and still writes nothing");
}

/// **A terminal field's name is refused, not silently redirected.**
#[test]
fn a_terminal_name_arms_nothing() {
    let mut doc = crate::app::state::open_fixture(FIXTURE);
    arm(&mut field_doc(&mut doc), Some("Personal.Name".to_owned()));
    assert!(
        armed(doc.edit_epoch).is_none(),
        "a terminal is not a grouping node, and must not arm a block that would claim to \
         remove a subtree"
    );
}
