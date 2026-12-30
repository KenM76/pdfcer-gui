//! The panels' reachability from the app's ribbon, registry and mode layouts.
#![cfg(test)]

use crate::shell::{commands, manifest};
use egui_shell::CommandRegistry;
use pdfcer_gui_base::panelid::Panel;
use pdfcer_gui_forms::panel as forms;
use pdfcer_gui_panels::PanelsState;
use std::collections::BTreeSet;

/// **Every panel is reachable from the ribbon.**
#[test]
fn every_panel_is_reachable_from_the_ribbon() {
    let shell = manifest::built_in();
    let mut registry = CommandRegistry::new();
    commands::register(&mut registry);
    let referenced: BTreeSet<String> = shell
        .command_references()
        .into_iter()
        .map(|(_, id)| id)
        .collect();

    for panel in Panel::ALL {
        let id = panel.command_id();
        assert!(
            referenced.contains(id),
            "{panel:?} names the command `{id}`, and no tab, QAT slot or key \
             binding references it. An operator cannot open this panel. \
             Give it a control in `shell::manifest`, or remove the panel."
        );
        assert!(
            registry.get(id).is_some(),
            "{panel:?} names the command `{id}`, which is not registered — so \
             the ribbon has an id with no label, no tooltip and no enable \
             predicate, and draws nothing for it."
        );
    }
}

/// **The document's own properties have a panel of their own, in every
/// mode, and the selection inspector still exists** — `OPERATOR_REQUESTS.md`
/// O136.
#[test]
fn the_documents_own_properties_are_their_own_panel_in_every_mode() {
    use crate::app::modes::defaults::layout_for;
    use egui_shell::dock::PanelId;

    let doc_props = PanelId::new(Panel::DocumentProperties.command_id());
    let selection = PanelId::new(Panel::Properties.command_id());

    // The two are different commands, and each resolves back to its own panel.
    // A build that hung both panels off `file.properties` fails here first.
    assert_ne!(
        Panel::DocumentProperties.command_id(),
        Panel::Properties.command_id()
    );
    assert_eq!(
        Panel::from_command_id(Panel::DocumentProperties.command_id()),
        Some(Panel::DocumentProperties)
    );
    assert_eq!(
        Panel::from_command_id(Panel::Properties.command_id()),
        Some(Panel::Properties)
    );

    // Mounted by all three modes: reading a document's title is reading.
    for mode in ["read", "review", "edit"] {
        assert!(
            layout_for(mode).contains(&doc_props),
            "`{mode}` does not mount the Document properties panel, so in that mode the \
             file's own title and author are reachable from nowhere"
        );
    }

    // The positive control for the selection inspector. Read never mounted
    // it (its verbs live on tabs Read is not shown), so the two modes that did
    // are the ones asserted — a build that moved the metadata by deleting the
    // panel it was in would satisfy every assertion above and fail here.
    for mode in ["review", "edit"] {
        assert!(
            layout_for(mode).contains(&selection),
            "`{mode}` lost the Properties panel; the document's metadata was supposed to \
             move OUT of it, not take it with them"
        );
    }
    assert!(
        !layout_for("read").contains(&selection),
        "Read has gained the selection inspector, which it has no verb for — see \
         `app::modes::defaults`' Read arm"
    );
}

/// **Every mode can actually reach the Document properties command** — the
/// control is on the `file` tab, and the mode gate offers it there.
#[test]
fn document_properties_is_offered_in_every_mode_and_redact_is_not() {
    use crate::app::modes::capability::offers_command;

    let shell = manifest::built_in();
    let id = Panel::DocumentProperties.command_id();

    // The half that closes hole 2: the control is on the `file` tab, which is
    // the one tab every mode's list contains.
    let tabs: BTreeSet<String> = shell
        .command_references()
        .into_iter()
        .filter(|(_, referenced)| referenced == id)
        .filter_map(|(site, _)| match site {
            egui_shell::manifest::Site::Group { tab, .. } => Some(tab),
            _ => None,
        })
        .collect();
    assert!(
        tabs.contains("file"),
        "`{id}` is on no `file` tab group — it is on {tabs:?}. Every mode is shown the `file` \
         tab and Read is shown ONLY `file` and `view`, so anywhere else is a mode that mounts \
         a panel it cannot reopen."
    );
    // P1, restated where it bites: one command, at most one tab. Two would
    // be a `Shell::validate` failure, and an invalid manifest makes
    // `Capabilities::for_mode` return FULL — every authoring capability granted
    // to every mode, silently.
    assert_eq!(
        tabs.len(),
        1,
        "`{id}` appears on more than one tab: {tabs:?}"
    );

    for mode in ["read", "review", "edit"] {
        assert!(
            offers_command(Some(&shell), Some(mode), id),
            "`{id}` is not offered in `{mode}`, so the panel cannot be opened or reopened \
             there even though its control is on a tab that mode is shown."
        );
    }
    assert!(
        !offers_command(Some(&shell), Some("read"), "edit.redact"),
        "the gate offers Read a marking command, so it is answering `true` for everything \
         and the assertions above prove nothing"
    );
}

/// **The panel focus has not quietly become a selection.**
#[test]
fn the_panel_focus_has_not_quietly_become_a_selection() {
    use crate::app::state::OpenDoc;
    use pdfcer_gui_base::opendoc::fixtures::engine_fixture;

    let mut state = PanelsState::default();
    let path = engine_fixture("pageops/four-pages.pdf");
    let doc = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
    let pages = pdfcer_model::page_tree::pages(&doc).expect("a page tree");
    let mut open = OpenDoc::new(path, pdfcer_core::edit::EditSession::new(doc), pages);

    // Property 1 is structural: `focus()` returns `Option<usize>`, so a
    // second focused row is not representable. Asserted by use — a set
    // would not compile on the left of this binding.
    state.sync(&open);
    state.set_focus(2);
    state.tree_mut().toggle_object(2);
    let focused: Option<usize> = state.focus();
    assert_eq!(focused, Some(2), "state within one page survives `sync`");

    // 2. A page change forgets it.
    open.view.page_index = 1;
    state.sync(&open);
    assert_eq!(
        state.focus(),
        None,
        "a paint-order index is a position on ONE page; carrying it \
         across a page step would describe a different object"
    );
    assert!(state.tree_mut().objects_expanded.is_empty());

    // 3. An edit forgets it, without moving page.
    state.set_focus(2);
    open.edit_epoch = 1;
    state.sync(&open);
    assert_eq!(
        state.focus(),
        None,
        "an edit renumbers every object after the one it touched"
    );

    // 4. Setting the focus arms nothing. A real selection now exists —
    //    `format.delete` is gated on `selection.any` — which makes this
    //    the live hazard rather than a hypothetical one: if the focus
    //    ever came to satisfy that predicate, clicking a row in a REPORT
    //    panel would enable a destructive command, and the operator
    //    would have no way to tell which of the two "selections" it was
    //    about to act on.
    //
    //    Asserted through the enable machinery itself: a `ConditionSet`
    //    that has seen nothing but a focus must not satisfy the
    //    predicate that gates those commands.
    let mut registry = CommandRegistry::new();
    commands::register(&mut registry);
    let mut conditions = egui_shell::commands::ConditionSet::new();
    conditions.set("doc.open");
    conditions.set("doc.pages");
    state.set_focus(2);
    let armed: Vec<&str> = registry
        .iter()
        .filter(|c| format!("{:?}", c.enable).contains("selection"))
        .filter(|c| c.is_enabled(&conditions))
        .map(|c| c.id.as_str())
        .collect();
    assert!(
        armed.is_empty(),
        "a selection-gated command is enabled by a document being open \
         and a panel row being focused: {armed:?}. The Objects panel's \
         focus is not a selection and must not arm one."
    );
}

/// **The Forms panel is reachable from the ribbon.**
#[test]
fn the_forms_command_is_reachable_from_the_ribbon() {
    let shell = manifest::built_in();
    let mut registry = CommandRegistry::new();
    commands::register(&mut registry);
    let referenced: BTreeSet<String> = shell
        .command_references()
        .into_iter()
        .map(|(_, id)| id)
        .collect();

    assert!(
        referenced.contains(forms::COMMAND_ID),
        "the Forms panel names `{}`, and no tab, QAT slot or key \
         binding references it. An operator cannot open this panel.",
        forms::COMMAND_ID
    );
    assert!(
        registry.get(forms::COMMAND_ID).is_some(),
        "the Forms panel names `{}`, which is not registered — so \
         the ribbon has an id with no label, no tooltip and no enable \
         predicate, and draws nothing for it.",
        forms::COMMAND_ID
    );
}

/// **The command that opens this panel exists and is on the ribbon.**
#[test]
fn the_comments_command_is_reachable_from_the_ribbon() {
    use pdfcer_gui_annots::comments::COMMAND_ID;
    let shell = manifest::built_in();
    let mut registry = CommandRegistry::new();
    commands::register(&mut registry);
    let referenced: BTreeSet<String> = shell
        .command_references()
        .into_iter()
        .map(|(_, id)| id)
        .collect();

    assert!(
        referenced.contains(COMMAND_ID),
        "no tab, QAT slot or key binding references `{COMMAND_ID}`, so an \
         operator cannot open the Comments panel. `RIBBON_IA.md` §7 puts it \
         on Markup ▸ Comments."
    );
    assert!(
        registry.get(COMMAND_ID).is_some(),
        "`{COMMAND_ID}` is not registered, so the ribbon has an id with no \
         label, no tooltip and no enable predicate, and draws nothing for it."
    );
}
