//! Status-bar behaviour that needs the app: its keyboard collector, its
//! dispatcher, its built-in manifest and its glyph probe.
#![cfg(test)]

use egui::{Context, Key, Modifiers, RawInput};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::Status;
use pdfcer_gui_base::text::status as t;
use pdfcer_gui_statusbar::decline::*;
use pdfcer_gui_statusbar::show;
use pdfcer_gui_statusbar::statusfitting::*;
use pdfcer_gui_statusbar::test_support::{frame, key_press, opened};

fn focus_page_box(ctx: &Context) {
    ctx.memory_mut(|m| m.request_focus(egui::Id::new(pdfcer_gui_statusbar::PAGE_BOX_ID)));
}

// from status/fitting_tests.rs
/// **Nothing this module may shed loses its last route.**
#[test]
fn nothing_sheddable_loses_its_last_route() {
    // The real registry, built exactly as start-up builds it. Not a list
    // of ids restated here: a restatement is what goes stale.
    let mut registry = egui_shell::commands::CommandRegistry::default();
    crate::shell::commands::register(&mut registry);
    let ids: std::collections::HashSet<&str> = registry.ids().collect();
    for (group, command) in SHED_ORDER {
        assert!(
            ids.contains(command),
            "`{}` may be shed from the status bar when the window is narrow, and its stated \
             remaining route `{command}` is not a registered command. Either the command was \
             renamed — fix the id here — or the group's only other home was deleted, in which \
             case it must be removed from SHEDDABLE and the bar must stop dropping it.",
            group.region()
        );
    }
    assert!(
        !SHED_ORDER.iter().any(|(g, _)| *g == Group::Page),
        "the page box has no other home and must never be sheddable"
    );
}

// from status/readmode.rs
/// **The line names the chord the keymap actually holds.**
#[test]
fn the_sentence_names_the_binding_the_keymap_holds() {
    let shell = crate::shell::manifest::built_in();
    let bound = crate::app::window::chord_for(shell.keymap.as_ref(), "view.read_mode")
        .expect("the built-in manifest binds a chord to view.read_mode");

    let ctx = Context::default();
    crate::app::window::publish_exit_chord(&ctx, Some(&shell));
    let published = crate::app::window::exit_chord(&ctx).expect("a published chord");
    assert_eq!(published, bound);

    let sentence = crate::text::window::status_read_mode(&published);
    assert!(
        sentence.contains(bound),
        "the statement must name the live binding: {sentence:?} does not contain {bound:?}"
    );
}

// from status/page_box.rs
/// **The D1 regression test, from the page box's end.**
#[test]
fn typing_a_digit_into_the_page_box_does_not_also_step_the_page() {
    let ctx = Context::default();
    let status = opened();

    // Frame 1: draw the bar so the box exists, then focus it.
    let _ = frame(&ctx, &status, RawInput::default());
    focus_page_box(&ctx);

    // Frame 2: type a digit, and press PageDown in the same frame.
    let input = RawInput {
        events: vec![
            egui::Event::Text("4".to_owned()),
            egui::Event::Key {
                key: Key::PageDown,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    let mut actions = Vec::new();
    let mut wants_keyboard = false;
    let mut text_focused = false;
    let mut keyboard_actions = Vec::new();
    let _ = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx();
        wants_keyboard = ctx.egui_wants_keyboard_input();
        // typing-guard-exempt: a TEST asserting the harness actually reached
        // the focused state. Reading the raw egui answer is the point - a
        // test that asked `composing()` could not tell a focused widget from
        // a canvas draft, and the thing being proved is that the widget half
        // is reachable at all. D1 shipped because its test could not reach it.
        text_focused = ctx.text_edit_focused();
        keyboard_actions = crate::app::keyboard::collect(ctx, Some(4));
        show(
            ui,
            &status,
            &egui_shell::CommandRegistry::new(),
            &mut crate::find::FindState::default(),
            &mut pdfcer_gui_base::pick::PickFilter::default(),
            &mut crate::app::prefs::DEFAULT_MAX_ZOOM_PERCENT.to_owned(),
            &mut crate::app::prefs::WheelPaging::default(),
            &mut |_| {},
            &mut actions,
        );
    });

    assert!(
        wants_keyboard,
        "the test is vacuous unless a widget really holds focus — this is \
         the exact condition D1's guard mistook for typing"
    );
    assert!(
        text_focused,
        "the page box must be a real TextEdit under the id the D1 guard \
         resolves, or the unmodified bindings stay live while the \
         operator types a page number"
    );
    assert!(
        keyboard_actions.is_empty(),
        "PageDown must not reach the view while the page box has focus: \
         {keyboard_actions:?}"
    );
    assert!(
        actions.is_empty(),
        "a keystroke must not commit — someone typing 42 passes through \
         4, and a per-keystroke box would navigate there: {actions:?}"
    );
}

// from status/page_box.rs
/// The guard is not permanent: with the box unfocused, `PageDown` works.
#[test]
fn the_page_keys_come_back_the_moment_the_box_loses_focus() {
    let ctx = Context::default();
    let status = opened();
    let _ = frame(&ctx, &status, RawInput::default());

    let mut keyboard_actions = Vec::new();
    let mut actions = Vec::new();
    let _ = ctx.run_ui(key_press(Key::PageDown, Modifiers::NONE), |ui| {
        keyboard_actions = crate::app::keyboard::collect(ui.ctx(), Some(4));
        show(
            ui,
            &status,
            &egui_shell::CommandRegistry::new(),
            &mut crate::find::FindState::default(),
            &mut pdfcer_gui_base::pick::PickFilter::default(),
            &mut crate::app::prefs::DEFAULT_MAX_ZOOM_PERCENT.to_owned(),
            &mut crate::app::prefs::WheelPaging::default(),
            &mut |_| {},
            &mut actions,
        );
    });
    assert_eq!(keyboard_actions, vec![Action::NextPage]);
}

// from status/page_box.rs
/// The step buttons raise the same actions everything else does.
#[test]
fn the_step_buttons_raise_the_shared_navigation_actions() {
    let ctx = Context::default();
    let status = opened();
    let mut actions = Vec::new();
    let _ = ctx.run_ui(key_press(Key::PageUp, Modifiers::NONE), |ui| {
        actions = crate::app::keyboard::collect(ui.ctx(), Some(4));
        show(
            ui,
            &status,
            &egui_shell::CommandRegistry::new(),
            &mut crate::find::FindState::default(),
            &mut pdfcer_gui_base::pick::PickFilter::default(),
            &mut crate::app::prefs::DEFAULT_MAX_ZOOM_PERCENT.to_owned(),
            &mut crate::app::prefs::WheelPaging::default(),
            &mut |_| {},
            &mut actions,
        );
    });
    assert_eq!(actions, vec![Action::PrevPage]);
}

// from status/tests.rs
/// **Every glyph the bar draws exists in the bundled font set.**
#[test]
fn every_glyph_the_status_bar_draws_has_a_glyph() {
    let ctx = Context::default();
    let labels: Vec<String> = vec![
        t::diagnostics_toggle(false).to_owned(),
        t::diagnostics_toggle(true).to_owned(),
        t::diagnostics_join(&["a".to_owned(), "b".to_owned()]),
        t::zoom_percent(100.0),
        t::fit_actual_size().to_owned(),
        t::fit_width().to_owned(),
        t::fit_height().to_owned(),
        t::fit_page().to_owned(),
        t::page_of_total(42),
        t::page_number(37),
        t::page_clamped_note(99, 42, 42),
        t::page_rejected_note().to_owned(),
        // The framing this shell adds around a `pdfcer-core` disclosure
        // — the mark in particular, which is what distinguishes a fact
        // about the operator's own document from the narration beside it.
        // Checked with a one-character note so what is under test is the
        // framing rather than core's prose: core's sentences are ordinary
        // Latin text, and the mark is the only codepoint this bar
        // introduces that a bundled font could plausibly lack.
        //
        // A tofu box **on a disclosure** is worse than one on a label: it
        // reads as a rendering failure, and an operator who has decided a
        // surface is broken stops reading it — which is the one outcome
        // rule 4's whole apparatus exists to prevent.
        t::edit_disclosure_line(&["x".to_owned()]),
        // …and the decline's mark, `⊗` (U+2297), which is the one
        // codepoint the worded decline introduces.
        //
        // Listed here as well as being swept by the catalog-wide gate,
        // because a tofu box **on a decline** is the worst place for one:
        // the sentence's whole job is to say that a command the operator
        // invoked did not run, and a line that opens with a broken box
        // reads as a rendering failure rather than as an answer. An
        // operator who has decided a surface is broken stops reading it.
        t::zoom_declined_no_selection().to_owned(),
        t::zoom_declined_not_drawn().to_owned(),
        // …and the save's decline, which wears the same `⊗`. Listed
        // separately rather than trusted to the two above, because the
        // list is what a reader consults to know which sentences were
        // measured, and a decline that reaches the bar without appearing
        // here is one nobody checked.
        t::save_copy_failed().to_owned(),
    ];

    let mut missing = Vec::new();
    let _ = ctx.run_ui(RawInput::default(), |ui| {
        let ctx = ui.ctx().clone();
        let probe = crate::text::glyphs::GlyphProbe::new(&ctx, egui::FontId::proportional(14.0));
        for label in &labels {
            for c in label.chars() {
                if !probe.can_draw(&ctx, c) {
                    missing.push((label.clone(), c));
                }
            }
        }
    });

    assert!(
        missing.is_empty(),
        "these labels contain codepoints the bundled fonts cannot draw, \
         so they would render as tofu boxes: {missing:?}"
    );
}

// from status/decline/tests.rs
/// **The dispatcher words the decline, and the next command retires
/// it.**
#[test]
fn the_dispatcher_words_a_decline_and_the_next_command_retires_it() {
    let ctx = Context::default();
    let mut app = crate::app::tests::opened();
    retire();

    app.dispatch_command(&ctx, "view.zoom_selection", &mut Vec::new());
    {
        let Status::Open(doc) = &app.status else {
            unreachable!("the fixture is open")
        };
        assert_eq!(
            live(&ctx, doc),
            Some(Declined::NothingToFrame),
            "the outcome `zoom_to_selection` returned reached the bar; \
             before this row was built it was dropped on the floor"
        );
    }

    app.dispatch_command(&ctx, "view.zoom_actual", &mut Vec::new());
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(
        live(&ctx, doc),
        None,
        "a sentence about a gesture must not outlive the gesture after it \
         — that is the failure an edit-epoch key would have shipped"
    );
}

// from status/decline/tests.rs
/// **The paste's mode gate reaches the bar, through the real
/// dispatcher** — the call site, not the recorder.
#[test]
fn a_paste_the_mode_refuses_reaches_the_bar_through_the_dispatcher() {
    use crate::text::clipboard::ModeRefusal;

    let ctx = Context::default();
    let mut app = crate::app::tests::opened();
    app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
    retire();

    app.dispatch_command(&ctx, "edit.paste", &mut Vec::new());
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(
        live(&ctx, doc),
        Some(Declined::ClipboardMode(ModeRefusal::PasteMarkup)),
        "Read authors no markup, so the paste is refused — and a refusal that \
         reaches only the trace is a keystroke that does nothing and says nothing"
    );
}

// from status/decline/tests.rs
/// A tiny clipboard bitmap, decoded the way a real paste decodes one.
fn os_picture() -> pdfcer_gui_base::clippaste::Incoming {
    let mut b = Vec::new();
    for v in [40u32, 2, 2] {
        b.extend(v.to_le_bytes());
    }
    b.extend(1u16.to_le_bytes());
    b.extend(32u16.to_le_bytes());
    b.extend([0u8; 24]);
    b.resize(40 + 2 * 2 * 4, 128);
    let image = pdfcer_gui_base::clippaste::image_from_dib(&b).expect("a 2x2 bitmap decodes");
    pdfcer_gui_base::clippaste::Incoming::Image {
        image: Box::new(image),
        format: "dib",
    }
}

// from status/decline/tests.rs
/// **Another program's picture is refused outside Edit, and its text in
/// Read, each with its own sentence**; text pastes as page text in Edit and
/// as a comment in Review.
#[test]
fn a_drawing_pasted_in_read_reaches_the_bar() {
    use crate::app::dispatch::ospaste::tests_fake;
    use crate::text::clipboard::ModeRefusal;

    let ctx = Context::default();
    let mut app = crate::app::tests::opened();
    app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
    retire();
    tests_fake::set(pdfcer_gui_base::clippaste::Incoming::Pdf {
        bytes: b"%PDF-1.7".to_vec(),
        size_pt: (72.0, 36.0),
    });
    let mut actions = Vec::new();
    app.dispatch_command(&ctx, "edit.paste", &mut actions);
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(
        live(&ctx, doc),
        Some(Declined::ClipboardMode(ModeRefusal::PasteDrawing))
    );
    assert!(actions.is_empty(), "a declined paste edits nothing");
}

// from status/decline/tests.rs
#[test]
fn an_os_paste_the_app_cannot_place_reaches_the_bar() {
    use crate::app::actions::Action;
    use crate::app::dispatch::ospaste::tests_fake;
    use crate::text::clipboard::ModeRefusal;

    let ctx = Context::default();
    let mut app = crate::app::tests::opened();
    app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
    retire();
    tests_fake::set(os_picture());
    app.dispatch_command(&ctx, "edit.paste", &mut Vec::new());
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(
        live(&ctx, doc),
        Some(Declined::ClipboardMode(ModeRefusal::PastePicture))
    );

    retire();
    tests_fake::set(pdfcer_gui_base::clippaste::Incoming::Text("hi".into()));
    let mut actions = Vec::new();
    app.dispatch_command(&ctx, "edit.paste", &mut actions);
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(
        live(&ctx, doc),
        Some(Declined::ClipboardMode(ModeRefusal::PasteText))
    );
    assert!(actions.is_empty(), "a declined paste edits nothing");

    for (mode, content) in [("mode.edit", true), ("mode.review", false)] {
        app.dispatch_command(&ctx, mode, &mut Vec::new());
        tests_fake::set(pdfcer_gui_base::clippaste::Incoming::Text(
            "a
b"
            .into(),
        ));
        let mut actions = Vec::new();
        app.dispatch_command(&ctx, "edit.paste", &mut actions);
        match actions.as_slice() {
            [Action::CommitAddText { text, wrap, .. }] if content => {
                assert_eq!(
                    text,
                    "a
b",
                    "line breaks are normalised"
                );
                assert!(wrap.is_some(), "pasted page text is boxed");
            }
            [Action::CommitTextAnnot { text, .. }] if !content => assert_eq!(
                text,
                "a
b"
            ),
            other => panic!("{mode}: pasted text became {other:?}"),
        }
    }
}

/// **Ctrl+V with an attached file on the clipboard declines through the
/// real dispatcher** (X194): no assertion fires, nothing is raised, the
/// document is untouched, and the status row names the Attachments panel.
#[test]
fn a_page_paste_with_an_attached_file_held_names_the_panel() {
    let ctx = Context::default();
    let mut app = crate::app::tests::opened();
    let source = pdfcer_gui_base::opendoc::fixtures::open_local_fixture(
        "attachments-duplicate-tree-key.pdf",
    );
    let clip = source
        .session
        .attachments()
        .copy_attachment(b"unique.txt")
        .expect("a unique key copies");
    pdfcer_gui_canvas::clipboard::store(
        &ctx,
        pdfcer_gui_canvas::clipboard::Clipped::Attachment(Box::new(clip)),
    );
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    let epoch = doc.edit_epoch;

    let mut actions = Vec::new();
    app.dispatch_command(&ctx, "edit.paste", &mut actions);
    assert!(actions.is_empty(), "nothing is pasted: {actions:?}");
    let Status::Open(doc) = &app.status else {
        unreachable!("the fixture is open")
    };
    assert_eq!(doc.edit_epoch, epoch, "the document is untouched");
    let shown = pdfcer_gui_base::editdisclosure::last_edit_disclosure(epoch)
        .expect("the decline reaches the status row");
    assert!(shown.notes[0].contains("Attachments panel"), "{shown:?}");
}
