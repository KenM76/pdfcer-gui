//! Tests of `app::files` that need the whole application: the file
//! commands' dispatch and the Open and Close actions.

use std::path::PathBuf;

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use crate::panels::objects::test_support::engine_fixture;

/// A four-page fixture that really opens.
fn fixture() -> PathBuf {
    engine_fixture("pageops/four-pages.pdf")
}

/// The handler token the ribbon would raise for `id`.
fn token_for(app: &PdfcerApp, id: &str) -> egui_shell::commands::HandlerToken {
    app.commands
        .get(id)
        .unwrap_or_else(|| panic!("`{id}` must be registered")) // ui-text-exempt: test panic, never displayed
        .handler
}

/// **`file.close` raises the Close action, and applying it empties the
/// shell.**
#[test]
fn the_close_command_empties_the_shell() {
    // A bare context: these tests exercise the dispatcher, not a
    // frame. `dispatch_command` needs one because three navigation arms
    // write the armed tool and the zoom anchor into egui memory, which
    // is where per-frame UI state lives.
    let ctx = egui::Context::default();
    let mut app = PdfcerApp::new();
    app.open_path(fixture());
    assert!(matches!(app.status, Status::Open(_)), "the fixture opens");
    app.panels.set_focus(3);

    let mut actions = Vec::new();
    app.dispatch_token(&ctx, token_for(&app, "file.close"), &mut actions);
    assert_eq!(actions, vec![Action::Close]);

    app.apply_actions(actions, 1.0);
    assert!(matches!(app.status, Status::Empty));
    assert_eq!(
        app.panels.focus(),
        None,
        "closing must forget the paint-order indices the panels held, exactly as \
         opening does — they name positions in a document that is no longer open"
    );
}

/// **The Open action opens, from every starting state.**
#[test]
fn the_open_action_opens_whether_or_not_something_is_already_open() {
    let mut app = PdfcerApp::new();
    assert!(matches!(app.status, Status::Empty));

    app.apply_actions(vec![Action::Open(fixture())], 1.0);
    assert!(
        matches!(app.status, Status::Open(_)),
        "an Open with nothing open is the ordinary case, not a refused one"
    );

    // …and again over a document that is already open, which is the
    // second-file case the whole command exists for.
    app.apply_actions(vec![Action::Open(fixture())], 1.0);
    assert!(matches!(app.status, Status::Open(_)));

    // A Close with nothing open is a no-op rather than a panic: a
    // customized keymap can reach any command from any state.
    app.apply_actions(vec![Action::Close, Action::Close], 1.0);
    assert!(matches!(app.status, Status::Empty));
}

/// **`file.save_copy` raises the SaveCopy action, through the real token
/// lookup.**
#[test]
fn the_save_copy_command_raises_the_save_action() {
    let ctx = egui::Context::default();
    let mut app = PdfcerApp::new();
    app.open_path(fixture());
    assert!(matches!(app.status, Status::Open(_)), "the fixture opens");

    let mut actions = Vec::new();
    app.dispatch_token(&ctx, token_for(&app, "file.save_copy"), &mut actions);
    assert_eq!(
        actions,
        vec![Action::SaveCopy],
        "`file.save_copy` must raise an action rather than falling through to \
         `command-unimplemented`, and it must raise it rather than opening the picker here — \
         see `crate::app::save` section 4 on the frame-timing requirement"
    );
}

/// **Nothing is pending, so nothing is blocked — and the gate is real.**
#[test]
fn the_dirty_document_gate_blocks_nothing_in_a_build_with_no_save() {
    let mut app = PdfcerApp::new();
    app.open_path(fixture());
    assert!(!app.save_pending(), "there is no save path in this build");

    app.apply_actions(vec![Action::Close], 1.0);
    assert!(matches!(app.status, Status::Empty));
}
