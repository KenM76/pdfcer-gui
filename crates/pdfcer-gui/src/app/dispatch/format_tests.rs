//! Which Format commands take the ribbon's two parked edits, and when.
//!
//! Driven through [`crate::app::PdfcerApp::dispatch_command`], so the wiring
//! between the application's fields and the command bodies is under test too.
#![cfg(test)]

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::{ROTATED_TEXT, Status, open_local_fixture};
use crate::app::tests::{opened, select_object};
use pdfcer_gui_bands::markupband::MarkupEdit;
use pdfcer_gui_base::annotkind::AnnotKind;
use pdfcer_gui_base::annotselection::{AnnotSelection, AnnotTarget};
use pdfcer_gui_base::editactions::StyleChange;
use pdfcer_model::object::ObjId;

const FONT: [&str; 3] = ["format.font", "format.font_size", "format.font_colour"];
const MARKUP: [&str; 6] = [
    "format.colour",
    "format.fill",
    "format.line_width",
    "format.line_style",
    "format.opacity",
    "format.arrowheads",
];
const NEITHER: [&str; 8] = [
    "format.delete",
    "format.properties",
    "format.select_form",
    "format.select_text_line",
    "format.unshare_form",
    "format.merge_text_runs",
    "format.split_text_lines",
    "format.move_to_layer",
];

fn mark(number: u32, locked: bool) -> AnnotTarget {
    AnnotTarget {
        page: 0,
        id: ObjId::new(number, 0),
        kind: AnnotKind::Markup,
        subtype: "Line".to_owned(), // ui-text-exempt: a PDF /Subtype name, never displayed
        locked,
    }
}

fn select_mark(app: &mut PdfcerApp, target: AnnotTarget) {
    let Status::Open(doc) = &mut app.status else {
        panic!("no document open") // ui-text-exempt: test panic, never displayed
    };
    doc.selection.select_annot(AnnotSelection {
        target,
        outline: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(10.0, 10.0)).into(),
        oriented: None,
    });
}

/// Park an edit in both slots, as the two bands would.
fn park(app: &mut PdfcerApp) {
    app.font_change = Some(StyleChange::Size(17.0));
    app.markup_change = Some((mark(9_001, false), MarkupEdit::Width(3.0)));
}

fn press(app: &mut PdfcerApp, id: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    app.dispatch_command(&egui::Context::default(), id, &mut actions);
    actions
}

/// Press `id` with both edits parked and assert which of the two it took.
fn assert_takes(mut app: PdfcerApp, id: &str, case: &str) {
    park(&mut app);
    press(&mut app, id);
    assert_eq!(
        app.font_change.is_none(),
        FONT.contains(&id),
        "`{id}` ({case}): the parked font edit"
    );
    assert_eq!(
        app.markup_change.is_none(),
        MARKUP.contains(&id),
        "`{id}` ({case}): the parked markup edit"
    );
}

/// A command takes its own parked edit even when it then declines, so a
/// declined edit cannot be applied by a later press; and no other command
/// takes it.
#[test]
fn each_command_takes_only_its_own_parked_edit_in_every_mode() {
    for id in FONT.into_iter().chain(MARKUP).chain(NEITHER) {
        assert!(
            pdfcer_gui_formatverbs::format::handles(id),
            "`{id}` is a Format command"
        );
        for mode in ["read", "review", "edit"] {
            let mut empty = PdfcerApp::new();
            empty.ribbon.set_mode(mode);
            assert_takes(empty, id, &format!("{mode}, nothing open"));

            let mut open = opened();
            open.ribbon.set_mode(mode);
            assert_takes(open, id, &format!("{mode}, nothing selected"));

            let mut marked = opened();
            marked.ribbon.set_mode(mode);
            select_mark(&mut marked, mark(9_001, false));
            assert_takes(marked, id, &format!("{mode}, the mark selected"));
        }
    }
}

/// A chord bound to a custom control's command cannot park an edit, so the
/// press has no value to apply.
#[test]
fn a_custom_control_command_with_nothing_parked_raises_nothing() {
    for id in FONT.into_iter().chain(MARKUP) {
        let mut app = opened();
        app.ribbon.set_mode("edit");
        select_mark(&mut app, mark(9_001, false));
        assert!(press(&mut app, id).is_empty(), "`{id}`");
    }
}

/// A parked markup edit is raised once, on the mark it was parked for.
#[test]
fn a_parked_markup_edit_reaches_the_selected_mark_once() {
    for id in MARKUP {
        for mode in ["review", "edit"] {
            let mut app = opened();
            app.ribbon.set_mode(mode);
            select_mark(&mut app, mark(9_001, false));
            park(&mut app);
            let raised = press(&mut app, id);
            assert!(
                matches!(
                    raised.as_slice(),
                    [Action::SetMarkupStyle { page: 0, id, style }]
                        if *id == ObjId::new(9_001, 0) && style.width == Some(3.0)
                ),
                "`{id}` in {mode}: {raised:?}"
            );
            assert!(press(&mut app, id).is_empty(), "`{id}` pressed twice");
        }
    }
}

/// Read mode, a different mark and a locked mark each decline the edit.
#[test]
fn a_parked_markup_edit_is_declined_when_it_does_not_apply() {
    for (mode, selected) in [
        ("read", mark(9_001, false)),
        ("edit", mark(9_002, false)),
        ("edit", mark(9_001, true)),
    ] {
        let mut app = opened();
        app.ribbon.set_mode(mode);
        select_mark(&mut app, selected.clone());
        park(&mut app);
        if let Some((target, _)) = &mut app.markup_change {
            target.locked = selected.locked;
        }
        assert!(
            press(&mut app, "format.colour").is_empty(),
            "{mode}, {selected:?}"
        );
        assert!(app.markup_change.is_none(), "a declined edit is spent");
    }
}

/// A parked font edit restyles the selected text once.
#[test]
fn a_parked_font_edit_reaches_the_selected_text_once() {
    for id in FONT {
        let mut app = PdfcerApp::new();
        app.status = Status::Open(Box::new(open_local_fixture(ROTATED_TEXT)));
        app.ribbon.set_mode("edit");
        select_object(&mut app, 0, false);
        park(&mut app);
        let raised = press(&mut app, id);
        assert!(
            matches!(
                raised.as_slice(),
                [Action::TextStyle { page: 0, change: StyleChange::Size(size), .. }]
                    if *size == 17.0
            ),
            "`{id}`: {raised:?}"
        );
        assert!(press(&mut app, id).is_empty(), "`{id}` pressed twice");
    }
}
