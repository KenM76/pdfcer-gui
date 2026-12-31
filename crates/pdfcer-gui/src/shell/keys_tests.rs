//! The rebuilt keymap against the assembled manifest and the application's own keys.
#![cfg(test)]

use egui_shell::CommandRegistry;
use pdfcer_gui_chrome::manifest::apply_paste_chords;
use pdfcer_gui_chrome::manifest::keys::{apply, catalog};
use pdfcer_gui_prefs::keychord::parse_chord;
use pdfcer_gui_prefs::prefs::{PasteChords, ShortcutPrefs};

use super::built_in;
use crate::app::keyboard::OWNED;
use pdfcer_gui_textedit::draftkeys::TYPING;

/// No key the program keeps is one the built-in keymap also binds.
#[test]
fn no_kept_key_is_a_built_in_binding() {
    let shell = built_in();
    let catalog = catalog(
        &shell,
        &CommandRegistry::new(),
        PasteChords::default(),
        OWNED,
        &TYPING,
    );
    for (chord, command) in &catalog.defaults {
        let Some((m, key)) = parse_chord(chord) else {
            continue;
        };
        assert!(
            catalog.kept_for(m, key).is_none(),
            "`{chord}` is bound to `{command}` and also kept, so the page would refuse \
             the program's own key"
        );
    }
}

/// Every chord the built-in keymap binds survives an empty set of lines.
#[test]
fn no_lines_leave_the_built_in_keymap_alone() {
    let mut shell = built_in();
    let before = shell.keymap.clone();
    let mut expected = shell.clone();
    apply_paste_chords(&mut expected, PasteChords::default());
    apply(
        &mut shell,
        PasteChords::default(),
        &ShortcutPrefs::default(),
    );
    assert!(before.is_some());
    assert_eq!(shell.keymap, expected.keymap);
}
