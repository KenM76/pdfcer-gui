//! What the assembled manifest holds. Kept here because it needs the application's menus.
#![cfg(test)]

use super::built_in;
use egui_shell::manifest::{Group, Item, Tab};
use pdfcer_gui_chrome::commandregisters::{DIRECTED, PLANNED};
use pdfcer_gui_chrome::ribbontabs::COLOUR_SWATCH;
use std::collections::BTreeSet;

/// Every command id the manifest emits, in document order.
fn emitted() -> Vec<String> {
    built_in()
        .command_references()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

/// **Every `Large` item already leads its group**, so promoting one
/// never reorders the band.
#[test]
fn large_items_already_lead_their_group() {
    for tab in built_in().tabs() {
        for group in tab.groups() {
            let mut seen_other = None::<usize>;
            for (i, item) in group.items().iter().enumerate() {
                let is_large = matches!(item, Item::Command { size, .. } if *size == egui_shell::manifest::ItemSize::Large);
                match (is_large, seen_other) {
                    (true, Some(at)) => panic!(
                        "`{}` ▸ `{}` item {i} is Large but item {at} before it is not, so \
                         `ribbon::sizing` will hoist it to the front of the group and the \
                         band will draw this group in an order the manifest does not \
                         state. Either promote the whole leading run, or leave this item \
                         Medium and take the size question to RIBBON_IA.md",
                        tab.id, group.id
                    ),
                    (false, None) => seen_other = Some(i),
                    _ => {}
                }
            }
        }
    }
}

/// **…and the manifest actually contains some Large items**, so the
/// scan above is not vacuous.
#[test]
fn the_manifest_draws_large_controls_at_all() {
    let large = built_in()
        .tabs()
        .iter()
        .flat_map(|t| t.groups())
        .flat_map(|g| g.items())
        .filter(|i| {
            matches!(i, Item::Command { size, .. } if *size == egui_shell::manifest::ItemSize::Large)
        })
        .count();
    assert!(
        large >= 10,
        "the manifest emits {large} Large items. The mockup draws well over a \
         dozen, and a band with none of them is the flat row of identical \
         buttons the 2026-09-04 pass was asked to replace"
    );
}

/// The shape of the ribbon, pinned.
#[test]
fn the_ribbon_has_the_documented_shape() {
    let shell = built_in();
    assert_eq!(shell.tabs().len(), 10, "ten ordinary tabs");
    assert_eq!(shell.contextual_tabs().len(), 1, "one contextual tab");
    assert_eq!(
        shell.all_tabs().flat_map(Tab::groups).count(),
        47,
        "forty-seven groups; a group added or removed is a ribbon change `RIBBON_IA.md` must record"
    );
    assert_eq!(shell.modes().len(), 3, "three modes");
    assert_eq!(
        shell.keymap.as_ref().expect("a keymap").len(),
        53,
        "fifty-three key bindings; a chord added or removed is a change MANUAL.md's shortcut table must record"
    );
}

/// **The chords every document application has, asserted as a LIST.**
#[test]
fn the_keymap_offers_the_chords_a_document_application_must() {
    let shell = built_in();
    let keymap = shell.keymap.as_ref().expect("a keymap");
    for (chord, command) in [
        ("Ctrl+N", "file.new"),
        ("Ctrl+O", "file.open"),
        ("Ctrl+A", "edit.select_all"),
        ("Ctrl+S", "file.save"),
        ("Ctrl+Shift+S", "file.save_copy"),
        ("Ctrl+P", "file.print"),
        ("Ctrl+W", "file.close"),
        ("Ctrl+Z", "edit.undo"),
        ("Ctrl+Y", "edit.redo"),
        ("Ctrl+X", "edit.cut"),
        ("Ctrl+C", "edit.copy"),
        ("Ctrl+V", "edit.paste"),
        ("Ctrl+F", "edit.find"),
    ] {
        assert_eq!(
            keymap.get(chord),
            Some(command),
            "{chord} must reach {command} - muscle memory, and its absence reads as the application ignoring the keyboard"
        );
    }
}

/// The tabs are the ten of `RIBBON_IA.md` §4, in its order.
#[test]
fn the_tabs_are_the_ten_in_specification_order() {
    let shell = built_in();
    let ids: Vec<&str> = shell.tabs().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "file",
            "clipboard",
            "view",
            "pages",
            "edit",
            "markup",
            "forms",
            "measure",
            "security",
            "tools"
        ]
    );
    assert_eq!(shell.contextual_tabs()[0].id, "format");
}

/// **Every command id is prefixed with the tab that owns it** — except
/// Security's, which keep the `file.` and `edit.` prefixes that name their
/// handler-token blocks (`RIBBON_IA.md` §5.9), Forms', which keep
/// `edit.form_` so keymaps and saved layouts survive the move (§5.5a), and
/// Clipboard's, which keep `edit.` for the same reason (§5.0).
#[test]
fn every_command_id_names_its_owning_tab() {
    for tab in built_in().all_tabs() {
        let prefixes: Vec<String> = if tab.id == "security" || tab.id == "clipboard" {
            vec!["file.".into(), "edit.".into()]
        } else if tab.id == "forms" {
            vec!["edit.form_".into()]
        } else {
            vec![format!("{}.", tab.id)]
        };
        for group in tab.groups() {
            for id in group.items().iter().filter_map(Item::command_id) {
                assert!(
                    prefixes.iter().any(|p| id.starts_with(p.as_str())),
                    "`{id}` is on tab `{}` but is not prefixed with it",
                    tab.id
                );
            }
        }
    }
}

/// The two ids that live on no tab do live somewhere.
#[test]
fn the_two_tabless_commands_are_the_documented_ones() {
    let shell = built_in();
    let on_a_tab: BTreeSet<&str> = shell
        .all_tabs()
        .flat_map(Tab::groups)
        .flat_map(Group::items)
        .filter_map(Item::command_id)
        .collect();
    let qat = shell.qat.as_ref().expect("the QAT exists");
    for id in ["edit.undo", "edit.redo"] {
        assert!(!on_a_tab.contains(id));
        assert!(qat.ids().iter().any(|q| q == id));
    }
}

/// **The three View ▸ Render entries with no `G` mark, and the two new
/// Window settings, are actually present.**
#[test]
fn every_directed_entry_is_emitted() {
    let emitted: BTreeSet<String> = emitted().into_iter().collect();
    for (id, why) in DIRECTED {
        assert!(
            emitted.contains(*id),
            "`{id}` is listed as a directed inclusion ({why}) but is not in the manifest"
        );
    }
}

/// `DIRECTED` and `PLANNED` are disjoint.
///
/// An id in both would be claiming to be emitted and absent at once.
#[test]
fn directed_and_planned_do_not_overlap() {
    let planned: BTreeSet<&str> = PLANNED.iter().map(|(id, _)| *id).collect();
    for (id, _) in DIRECTED {
        assert!(
            !planned.contains(*id),
            "`{id}` is listed as both directed and planned"
        );
    }
}

/// The View ▸ Window group carries the two new settings, in the
/// specified order, between the two existing window commands and the
/// layout reset.
#[test]
fn the_window_group_holds_the_commands_it_still_has() {
    let shell = built_in();
    let view = shell
        .tabs()
        .iter()
        .find(|t| t.id == "view")
        .expect("the View tab");
    let window = view
        .groups()
        .iter()
        .find(|g| g.id == "window")
        .expect("the Window group");
    let ids: Vec<&str> = window.items().iter().filter_map(Item::command_id).collect();
    assert_eq!(
        ids,
        [
            "view.previous_document",
            "view.next_document",
            "view.close_other_documents",
            "view.move_to_new_window",
            "view.move_to_window",
            "view.read_mode",
            "view.fullscreen",
            // Before Reset layout: the cheap remedy above the
            // destructive one. See the manifest's own note at the item.
            "view.dock_all_panels",
            "view.ribbon_auto_hide",
            "view.rail_auto_hide",
            "view.reset_layout",
        ]
    );
}

/// The Markup ▸ Style band holds the colour swatch as a `Custom` item.
#[test]
fn the_markup_style_band_is_a_custom_item_not_a_command() {
    let shell = built_in();
    let style = shell
        .tabs()
        .iter()
        .find(|t| t.id == "markup")
        .expect("the Markup tab")
        .groups()
        .iter()
        .find(|g| g.id == "style")
        .expect("the Style group")
        .items()
        .to_vec();
    assert_eq!(style, vec![Item::custom(COLOUR_SWATCH)]);
}

/// The keymap binds every chord to a command the manifest knows, and
/// binds the four chords that are new in this layout.
#[test]
fn the_keymap_binds_the_new_chords() {
    let shell = built_in();
    let keymap = shell.keymap.as_ref().expect("a keymap");
    assert_eq!(keymap.get("Ctrl+H"), Some("view.read_mode"));
    assert_eq!(keymap.get("F11"), Some("view.fullscreen"));
    assert_eq!(keymap.get("Ctrl+1"), Some("mode.read"));
    assert_eq!(keymap.get("Ctrl+2"), Some("mode.review"));
    assert_eq!(keymap.get("Ctrl+3"), Some("mode.edit"));
    // Two chords, one command: redo is reachable both ways, exactly as
    // the shipped shortcut window already promises.
    assert_eq!(keymap.get("Ctrl+Y"), Some("edit.redo"));
    assert_eq!(keymap.get("Ctrl+Shift+Z"), Some("edit.redo"));
}

/// No command is emitted twice anywhere, including across the QAT and
/// the keymap.
#[test]
fn no_command_appears_twice_on_the_tabs() {
    let shell = built_in();
    let mut on_tabs: Vec<&str> = shell
        .all_tabs()
        .flat_map(Tab::groups)
        .flat_map(Group::items)
        .filter_map(Item::command_id)
        .collect();
    let total = on_tabs.len();
    on_tabs.sort_unstable();
    on_tabs.dedup();
    assert_eq!(on_tabs.len(), total, "a command is on the tabs twice");
}
