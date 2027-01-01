//! Design and rationale: `docs/modules/pdfcer-gui/app/conditions/tests.md`.
#![cfg(test)]
//! `app::conditions` — the tests.
//!
//! # Why the tests are a file of their own
//!
//!
//! It matters more here than in most modules. These tests are the only place
//! the published facts are written down as a **table** rather than as a
//! traversal, and a table is what a reader needs to answer *"what does the
//! ribbon see in Review?"*. Burying it under nine hundred lines of derivation
//! made it a thing nobody read — and on 2026-09-03 that cost a data-loss
//! defect: `selection.delete_permitted` never asked the mode, and four tests in
//! this file **asserted the wrong thing and passed**, because the fixture they
//! use starts in Read and nothing said so.

use super::*;

/// The tab's second name is exactly the state with nothing to format.
#[test]
fn the_format_tab_is_called_selection_only_with_nothing_to_format() {
    let with = |names: &[&str]| {
        let mut set = egui_shell::commands::ConditionSet::new();
        for name in names {
            set.set(*name);
        }
        no_formatting_offered(&set)
    };
    assert!(with(&["selection.formattable"]));
    assert!(!with(&[]));
    assert!(!with(&["selection.formattable", "mode.edit_content"]));
    assert!(!with(&[
        "selection.formattable",
        "selection.markup_restylable"
    ]));
}

/// **`undo.available` and `redo.available` follow the session, in both
/// directions, through the real verbs.**
#[test]
fn the_history_conditions_follow_the_session() {
    use crate::app::actions::Action;
    use pdfcer_gui_prefs::markupkind::{Geometry, MarkupKind};

    let ctx = egui::Context::default();
    let mut app = crate::app::tests::opened();
    let mut reg = egui_shell::CommandRegistry::new();
    crate::shell::commands::register(&mut reg);
    let live = |app: &PdfcerApp, ctx: &egui::Context, id: &str| {
        reg.get(id)
            .expect("registered")
            .is_enabled(&app.conditions(ctx))
    };

    // A freshly opened document has an empty command log, so BOTH controls
    // are greyed. This is the assertion an unconditional publication fails,
    // and it is the reason the pair below is not enough on its own.
    assert!(
        !live(&app, &ctx, "edit.undo"),
        "nothing has been changed, so Undo must be greyed — a control armed here is one that \
         can only decline"
    );
    assert!(!live(&app, &ctx, "edit.redo"), "and so must Redo");

    // One real edit through the real funnel.
    app.apply_actions(
        vec![Action::CommitMarkup {
            pen: pdfcer_gui_base::markuppen::Pen::default(),
            page: 0,
            kind: MarkupKind::Rectangle,
            geometry: Geometry::Band {
                start: (100.0, 100.0),
                end: (200.0, 160.0),
            },
        }],
        1.0,
    );
    assert!(
        live(&app, &ctx, "edit.undo"),
        "an annotation was authored, so there is something to take back"
    );
    assert!(
        !live(&app, &ctx, "edit.redo"),
        "nothing has been undone yet — an edit does not fill the redo stack"
    );

    // …and the undo swaps them, which is the half that proves neither is
    // latched. `EditSession::commit` clears the redo stack on a new command,
    // so a build that never re-read `can_redo` would pass the line above and
    // fail this one.
    app.apply_actions(vec![Action::Undo], 1.0);
    assert!(
        !live(&app, &ctx, "edit.undo"),
        "the only command on the log has been taken back"
    );
    assert!(
        live(&app, &ctx, "edit.redo"),
        "…and is now on the redo stack, which is what makes Redo pressable"
    );

    // Round trip: redoing empties the redo stack and refills the undo log.
    app.apply_actions(vec![Action::Redo], 1.0);
    assert!(live(&app, &ctx, "edit.undo"));
    assert!(!live(&app, &ctx, "edit.redo"));
}

/// **Every armable tool kind reports a pressed state** — asserted over
/// `ALL` for both families rather than over a list written here.
#[test]
fn every_armable_tool_kind_reports_a_pressed_state() {
    use pdfcer_gui_canvas::tool::{self, CanvasTool};
    use pdfcer_gui_measure::measure::MeasureKind;
    use pdfcer_gui_prefs::markupkind::MarkupKind;

    let app = PdfcerApp::new();
    let ctx = egui::Context::default();

    for &kind in MarkupKind::ALL {
        let id = crate::shell::commands::markup_command(kind);
        let cond = egui_shell::ribbon::selected_condition(id);
        tool::select(&ctx, CanvasTool::Select);
        assert!(
            !app.conditions(&ctx).is_set(&cond),
            "`{id}` must not read pressed while the select tool is armed"
        );
        tool::select(&ctx, CanvasTool::Markup(kind));
        assert!(
            app.conditions(&ctx).is_set(&cond),
            "`{id}` names {kind:?}, which is armed, and the ribbon does not say so"
        );
    }

    for &kind in MeasureKind::ALL {
        let id = crate::shell::commands::measure_command(kind);
        let cond = egui_shell::ribbon::selected_condition(id);
        tool::select(&ctx, CanvasTool::Select);
        assert!(
            !app.conditions(&ctx).is_set(&cond),
            "`{id}` must not read pressed while the select tool is armed"
        );
        tool::select(&ctx, CanvasTool::Measure(kind));
        assert!(
            app.conditions(&ctx).is_set(&cond),
            "`{id}` names {kind:?}, which is armed, and the ribbon does not say so"
        );
    }

    // …and exactly one is pressed at a time, which is the payoff of the
    // kind-carrying enum shape: a tool that could be two kinds at once is
    // unrepresentable, so two pressed buttons are too.
    tool::select(&ctx, CanvasTool::Measure(MeasureKind::Linear));
    let set = app.conditions(&ctx);
    let pressed = MeasureKind::ALL
        .iter()
        .chain(std::iter::empty())
        .filter(|&&k| {
            set.is_set(&egui_shell::ribbon::selected_condition(
                crate::shell::commands::measure_command(k),
            ))
        })
        .count();
    assert_eq!(pressed, 1, "exactly one measure control renders pressed");
    for &kind in MarkupKind::ALL {
        assert!(
            !set.is_set(&egui_shell::ribbon::selected_condition(
                crate::shell::commands::markup_command(kind)
            )),
            "arming a measure tool must not leave a markup control pressed"
        );
    }
}

/// The tools that carry no kind each read pressed while armed, and arming one
/// leaves no other pressed. They are inputs named by hand because no `ALL`
/// reaches them; the text tool is the most exposed, since arming it changes
/// only the cursor.
#[test]
fn the_kindless_tools_read_pressed_one_at_a_time() {
    use pdfcer_gui_canvas::tool::{self, CanvasTool};

    let app = PdfcerApp::new();
    let ctx = egui::Context::default();
    let kindless = [
        (CanvasTool::Hand, "view.tool_hand"),
        (CanvasTool::Text, "view.tool_text"),
        (CanvasTool::Snapshot, "view.tool_snapshot"),
    ];
    for (tool, id) in kindless {
        let cond = egui_shell::ribbon::selected_condition(id);
        tool::select(&ctx, CanvasTool::Select);
        assert!(
            !app.conditions(&ctx).is_set(&cond),
            "`{id}` must not read pressed while the select tool is armed"
        );
        tool::select(&ctx, tool);
        assert!(
            app.conditions(&ctx).is_set(&cond),
            "`{id}` names {tool:?}, which is armed, and the ribbon does not say so"
        );
        // …and arming it must not leave another kindless tool pressed,
        // which is the property that makes them behave as a radio without
        // anything enforcing it — the same payoff the kind-carrying enum
        // gives the two families above.
        for (_, other) in kindless.iter().filter(|(t, _)| *t != tool) {
            assert!(
                !app.conditions(&ctx)
                    .is_set(&egui_shell::ribbon::selected_condition(other)),
                "arming {tool:?} must not leave `{other}` pressed"
            );
        }
    }
}

/// **The three Text markup controls are live exactly when there is a
/// live text selection**, and are asserted through the **registry's own
/// enable machinery** rather than by reading the condition name.
#[test]
fn the_text_markup_controls_need_a_live_text_selection() {
    use crate::app::tests::opened;
    use pdfcer_forms::annot_author::Quad;
    use pdfcer_gui_prefs::markupkind::TextMarkKind;
    use pdfcer_model::page_tree::Rect as PageRect;

    let ctx = egui::Context::default();
    let mut app = opened();
    let ids: Vec<&str> = TextMarkKind::ALL
        .iter()
        .map(|&k| crate::shell::commands::text_mark_command(k))
        .collect();
    let mut reg = egui_shell::CommandRegistry::new();
    crate::shell::commands::register(&mut reg);

    let live = |app: &PdfcerApp, ctx: &egui::Context, id: &str| {
        reg.get(id)
            .expect("registered")
            .is_enabled(&app.conditions(ctx))
    };

    for id in &ids {
        assert!(
            !live(&app, &ctx, id),
            "`{id}` must be greyed with nothing selected — it would do nothing"
        );
    }

    let Status::Open(doc) = &mut app.status else {
        unreachable!("`opened` opens a document")
    };
    let epoch = doc.edit_epoch;
    doc.text_selection = Some(pdfcer_gui_markuptools::markup::text::selection_for_test(
        0,
        epoch,
        vec![Quad::from_rect(PageRect::from_corners(
            72.0, 700.0, 300.0, 710.0,
        ))],
    ));
    for id in &ids {
        assert!(
            live(&app, &ctx, id),
            "`{id}` acts on the text selection there now is"
        );
    }

    // One edit later the same selection is not an operand.
    let Status::Open(doc) = &mut app.status else {
        unreachable!()
    };
    doc.edit_epoch = epoch.wrapping_add(1);
    for id in &ids {
        assert!(
            !live(&app, &ctx, id),
            "`{id}` must not offer to mark boxes recorded against an older revision"
        );
    }
}

/// **`selection.formattable` is the UNION, and the two halves are
/// asserted separately because each on its own is a shipped defect.**
#[test]
fn the_formattable_condition_is_the_union_of_the_two_selections() {
    use crate::app::tests::{opened, select_object};
    use pdfcer_forms::annot_author::Quad;
    use pdfcer_model::page_tree::Rect as PageRect;

    let ctx = egui::Context::default();
    let mut app = opened();

    assert!(
        !app.conditions(&ctx).is_set("selection.formattable"),
        "nothing is selected, so the Format tab has no subject and must not appear"
    );

    // 1. An object, and no sweep.
    select_object(&mut app, 0, false);
    assert!(app.conditions(&ctx).is_set("selection.any"));
    assert!(!app.conditions(&ctx).is_set("selection.text"));
    assert!(
        app.conditions(&ctx).is_set("selection.formattable"),
        "an object selection is a subject — this is the Delete the tab has always had"
    );

    let epoch = {
        let Status::Open(doc) = &mut app.status else {
            unreachable!("`opened` opens a document")
        };
        let epoch = doc.edit_epoch;
        doc.text_selection = Some(pdfcer_gui_markuptools::markup::text::selection_for_test(
            0,
            epoch,
            vec![Quad::from_rect(PageRect::from_corners(
                72.0, 700.0, 300.0, 710.0,
            ))],
        ));
        epoch
    };
    assert!(app.conditions(&ctx).is_set("selection.any"));
    assert!(app.conditions(&ctx).is_set("selection.text"));
    assert!(app.conditions(&ctx).is_set("selection.formattable"));

    // 3. A sweep alone — the state the Font group exists for, and the one
    //    a `selection.any` spelling would have shown no tab for.
    {
        let Status::Open(doc) = &mut app.status else {
            unreachable!()
        };
        doc.selection.clear();
    }
    assert!(!app.conditions(&ctx).is_set("selection.any"));
    assert!(app.conditions(&ctx).is_set("selection.text"));
    assert!(
        app.conditions(&ctx).is_set("selection.formattable"),
        "a swept range is a subject: it is what the Font group acts on"
    );

    // 4. …and a STALE sweep is not. `selection.text` refuses a selection
    //    recorded against an older revision, and the union must not
    //    resurrect it — a tab appearing over boxes that may now sit on
    //    different glyphs is worse than no tab.
    {
        let Status::Open(doc) = &mut app.status else {
            unreachable!()
        };
        doc.edit_epoch = epoch.wrapping_add(1);
    }
    assert!(!app.conditions(&ctx).is_set("selection.text"));
    assert!(
        !app.conditions(&ctx).is_set("selection.formattable"),
        "a stale sweep is not an operand, so it is not a subject either"
    );
}

/// **A mode that cannot edit must not offer Delete** — the regression
/// test for the data-loss defect found on 2026-09-03.
#[test]
fn delete_is_not_offered_in_a_mode_that_cannot_perform_it() {
    use crate::app::tests::{opened, select_object};

    let ctx = egui::Context::default();
    let mut app = opened();

    // --- content: permitted in Edit, refused everywhere else ------------
    select_object(&mut app, 0, false);
    app.ribbon.set_mode("edit");
    assert!(
        app.conditions(&ctx).is_set("selection.delete_permitted"),
        "Edit authors content, so a selected object may be deleted"
    );

    app.ribbon.set_mode("review");
    assert!(
        !app.conditions(&ctx).is_set("selection.delete_permitted"),
        "Review authors markup, NOT page content — a selected object must not offer Delete"
    );

    app.ribbon.set_mode("read");
    assert!(
        !app.conditions(&ctx).is_set("selection.delete_permitted"),
        "★ THE DEFECT. Read can select a picture (O71) and authors nothing, so Delete must \
         not be offered. Before 2026-09-03 this condition was set, the ribbon drew an \
         ENABLED Delete, and `pdfcer_gui_formatverbs::format`'s object arm had no guard — so Format ▸ \
         Delete removed page content from a read-only mode."
    );
}

/// **The Font group's commands are drawn in Edit and ABSENT in
/// Read and Review**, which is R9 split across two conditions.
#[test]
fn the_font_groups_visibility_follows_the_mode_and_its_enablement_the_sweep() {
    use crate::app::tests::opened;
    use pdfcer_forms::annot_author::Quad;
    use pdfcer_model::page_tree::Rect as PageRect;

    let ctx = egui::Context::default();
    let mut app = opened();
    let mut reg = egui_shell::CommandRegistry::new();
    crate::shell::commands::register(&mut reg);
    // ui-text-exempt: registered command ids, never displayed.
    let ids = [
        "format.font",
        "format.font_size",
        "format.bold",
        "format.italic",
        "format.font_colour",
        "format.line_spacing",
    ];

    // Read: the whole group is invisible, whatever is selected.
    app.ribbon.set_mode("read");
    assert!(
        !app.conditions(&ctx).is_set("mode.edit_content"),
        "Read cannot change page content, so the Font group is not drawn there"
    );

    app.ribbon.set_mode("edit");
    assert!(app.conditions(&ctx).is_set("mode.edit_content"));

    // …and inside Edit, with nothing swept, every one of them is
    // GREYED rather than absent. That state is the discoverability
    // surface: the operator has clicked a piece of text, the Format tab is
    // up, and hovering a greyed Bold is what tells them to sweep.
    for id in ids {
        let command = reg.get(id).expect("registered");
        assert!(
            !command.is_enabled(&app.conditions(&ctx)),
            "`{id}` must be greyed with nothing swept — it has no operand"
        );
        assert!(
            command.tooltip.is_some(),
            "`{id}` is greyed for most of its life, and R9 permits that only when it \
             explains itself on hover"
        );
    }

    let Status::Open(doc) = &mut app.status else {
        unreachable!("`opened` opens a document")
    };
    let epoch = doc.edit_epoch;
    doc.text_selection = Some(pdfcer_gui_markuptools::markup::text::selection_for_test(
        0,
        epoch,
        vec![Quad::from_rect(PageRect::from_corners(
            72.0, 700.0, 300.0, 710.0,
        ))],
    ));
    for id in ids {
        assert!(
            reg.get(id)
                .expect("registered")
                .is_enabled(&app.conditions(&ctx)),
            "`{id}` acts on the swept range there now is"
        );
    }
}

/// **THE P3 TENSION, CLOSED** — in Edit, with the text tool armed and a
/// live text selection, the three text-markup controls come alive and their
/// press authors an annotation.
#[test]
fn in_edit_the_text_tool_makes_the_text_markup_controls_reachable() {
    use crate::app::tests::opened;
    use pdfcer_forms::annot_author::Quad;
    use pdfcer_gui_canvas::textsel;
    use pdfcer_gui_canvas::tool::{self, CanvasTool};
    use pdfcer_gui_prefs::markupkind::TextMarkKind;
    use pdfcer_model::page_tree::Rect as PageRect;

    let ctx = egui::Context::default();
    let mut app = opened();
    app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
    let caps = app.capabilities();
    assert!(
        caps.edit_content && caps.author_markup,
        "the premise: Edit both selects content and authors markup — which is exactly why \
         the two halves collided"
    );

    // The old world: no tool, no text gesture, so no operand could exist.
    tool::select(&ctx, CanvasTool::Select);
    assert!(
        !textsel::takes_the_press(tool::selected(&ctx), caps),
        "with the select tool, Edit's primary button is still the content marquee"
    );

    // Arm the tool, and the gesture that makes the operand exists.
    tool::select(&ctx, CanvasTool::Text);
    app.on_mode_capabilities_changed(&ctx);
    assert!(
        textsel::takes_the_press(tool::selected(&ctx), caps),
        "the armed text tool takes the press in Edit — that is the whole feature"
    );

    // A sweep would produce this. Planted rather than driven, because
    // `interact` needs a window; the sweep itself is asserted against a real
    // extraction in `canvas::textsel` and against the real binary in
    // `ui-verify`'s `text_tool_selects_and_marks_in_edit`.
    let Status::Open(doc) = &mut app.status else {
        unreachable!("`opened` opens a document")
    };
    let epoch = doc.edit_epoch;
    doc.text_selection = Some(pdfcer_gui_markuptools::markup::text::selection_for_test(
        0,
        epoch,
        vec![Quad::from_rect(PageRect::from_corners(
            72.0, 700.0, 300.0, 710.0,
        ))],
    ));

    let mut reg = egui_shell::CommandRegistry::new();
    crate::shell::commands::register(&mut reg);
    for &kind in TextMarkKind::ALL {
        let id = crate::shell::commands::text_mark_command(kind);
        assert!(
            reg.get(id)
                .expect("registered")
                .is_enabled(&app.conditions(&ctx)),
            "`{id}` is drawn on Edit's Markup tab and must now be able to enable there — \
             this is the P3 tension the text tool exists to close"
        );
    }

    // …and pressing one really authors, rather than merely lighting up. The
    // action is the proof that Edit's `author_markup` and the text selection
    // meet: a control that enabled and then declined would be the
    // `selection.bounds` failure one command over.
    let mut actions = Vec::new();
    app.dispatch_command(
        &ctx,
        crate::shell::commands::text_mark_command(TextMarkKind::Underline),
        &mut actions,
    );
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, crate::app::actions::Action::CommitTextMarkup { .. })),
        "the press must raise CommitTextMarkup in Edit, not decline: {actions:?}"
    );
}

/// **`measure.finishable` needs a document, not merely a pick set.**
#[test]
fn finish_is_not_offered_with_no_document_open() {
    use crate::app::state::{FOUR_PAGES, open_fixture};
    use pdfcer_gui_canvas::measure;
    use pdfcer_gui_canvas::tool::{self, CanvasTool};
    use pdfcer_gui_measure::measure::MeasureKind;

    let mut app = PdfcerApp::new();
    let ctx = egui::Context::default();
    tool::select(&ctx, CanvasTool::Measure(MeasureKind::Circular));
    pdfcer_gui_measure::measure::circular::plant_pick_for_test(&ctx, 0);
    assert!(
        measure::finishable(&ctx),
        "the canvas really does have a finishable fit"
    );
    assert!(
        !app.conditions(&ctx).is_set("measure.finishable"),
        "…and the ribbon must still not offer to place it into no document"
    );

    // Open one, and the same fit is offered.
    app.status = Status::Open(Box::new(open_fixture(FOUR_PAGES)));
    assert!(
        app.conditions(&ctx).is_set("measure.finishable"),
        "with a document open the control is live"
    );
}

/// **`markup.finishable` is the same fact for the vertex tools, and it is
/// scoped the same way** — plus the one thing that is genuinely different
/// about it.
#[test]
fn markup_finish_needs_a_document_and_enough_corners_for_its_kind() {
    use crate::app::state::{FOUR_PAGES, open_fixture};
    use pdfcer_gui_canvas::markup::vertex;
    use pdfcer_gui_canvas::tool::{self, CanvasTool};
    use pdfcer_gui_prefs::markupkind::MarkupKind;

    let mut app = PdfcerApp::new();
    let ctx = egui::Context::default();
    tool::select(&ctx, CanvasTool::Markup(MarkupKind::Polygon));
    pdfcer_gui_markuptools::markup::vertex::plant_run_for_test(&ctx, 0, MarkupKind::Polygon);
    assert!(
        vertex::finishable(&ctx),
        "the canvas really does have a finishable run"
    );
    assert!(
        !app.conditions(&ctx).is_set("markup.finishable"),
        "…and the ribbon must still not offer to place it into no document"
    );

    app.status = Status::Open(Box::new(open_fixture(FOUR_PAGES)));
    assert!(
        app.conditions(&ctx).is_set("markup.finishable"),
        "with a document open the control is live"
    );
    // …and it is not the measure tab's condition wearing another name: a
    // measure tool and a markup tool cannot both be armed, so exactly one of
    // the two may ever be set, and a build that collapsed them would light
    // one tab's Finish from the other tab's gesture.
    assert!(!app.conditions(&ctx).is_set("measure.finishable"));

    // The polygon/polyline difference, at the control. Two vertices is a
    // polyline and is not a polygon.
    pdfcer_gui_markuptools::markup::vertex::plant_short_run_for_test(&ctx, 0, MarkupKind::Polygon);
    assert!(
        !app.conditions(&ctx).is_set("markup.finishable"),
        "two corners are a line drawn there and back, not a polygon"
    );
    tool::select(&ctx, CanvasTool::Markup(MarkupKind::PolyLine));
    pdfcer_gui_markuptools::markup::vertex::plant_short_run_for_test(&ctx, 0, MarkupKind::PolyLine);
    assert!(
        app.conditions(&ctx).is_set("markup.finishable"),
        "…and the same two corners ARE a polyline"
    );
}

/// **`selection.delete_permitted` follows the FORMS gate when a form
/// field is selected**, which is the arm this condition did not have.
#[test]
fn a_certified_document_withholds_delete_for_a_selected_form_field() {
    use crate::app::state::SelectedField;

    let ctx = egui::Context::default();
    let certifier = SelectedField {
        field: "Certifier".to_owned(),
        widget: 0,
        page: 0,
    };
    let local = |rel: &str| {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(rel)
    };

    let mut app = PdfcerApp::new();
    app.ribbon.set_mode("edit");
    app.open_path(local("certified-comments.pdf"));
    let Status::Open(doc) = &mut app.status else {
        panic!("the certified fixture opens") // ui-text-exempt: test panic, never displayed
    };
    doc.selected_field = Some(certifier.clone());
    assert!(
        !app.conditions(&ctx).is_set("selection.delete_permitted"),
        "Delete is offered over a form field on a document whose /Perms \
         /DocMDP freezes the form's structure. §12.8.2.2 Table 257 permits \
         filling such a form and forbids restructuring it, so \
         `EditSession::deletion_refusal` answers Some and the control must \
         not be drawn (R9)"
    );
    assert!(
        app.conditions(&ctx).is_set("selection.actionable"),
        "the field is still SELECTED — `selection.actionable` and \
         `selection.delete_permitted` answer different questions, and \
         collapsing them would take the Properties command away too"
    );

    let mut app = PdfcerApp::new();
    app.ribbon.set_mode("edit");
    app.open_path(local("threaded-comments.pdf"));
    let Status::Open(doc) = &mut app.status else {
        panic!("the uncertified twin opens") // ui-text-exempt: test panic, never displayed
    };
    doc.selected_field = Some(certifier);
    assert!(
        app.conditions(&ctx).is_set("selection.delete_permitted"),
        "the condition refused on the uncertified twin, which differs from \
         the certified fixture only in the catalog's /Perms entry — so this \
         build hides Delete on every signed document"
    );
}

/// **The Format ▸ Markup group is published for a markup annotation, in a
/// mode that may author markup, and for nothing else** — the condition that
/// makes the group appear at all.
#[test]
fn the_markup_style_group_follows_the_kind_of_annotation_and_the_mode() {
    use crate::app::tests::opened;
    use pdfcer_gui_base::{
        annotkind::AnnotKind,
        annotselection::{AnnotSelection, AnnotTarget},
    };
    use pdfcer_model::object::ObjId;

    const IDS: &[&str] = &[
        "format.colour",
        "format.fill",
        "format.line_width",
        "format.opacity",
        "format.arrowheads",
    ];

    let ctx = egui::Context::default();
    let mut reg = egui_shell::CommandRegistry::new();
    crate::shell::commands::register(&mut reg);
    let live = |app: &PdfcerApp| {
        let set = app.conditions(&ctx);
        IDS.iter()
            .all(|id| reg.get(id).expect("registered").is_enabled(&set))
    };

    let mut app = opened();
    app.ribbon.set_mode("review");
    assert!(
        !live(&app),
        "nothing is selected, so there is no operand and the group must be absent"
    );

    // A placed mark, addressed the way the canvas addresses one. Planted
    // rather than clicked, because `canvas::clicking` needs a window; the hit
    // test itself is asserted in `canvas::clicking` and against the real binary
    // by `ui-verify`.
    let plant = |app: &mut PdfcerApp, kind: AnnotKind, locked: bool| {
        let Status::Open(doc) = &mut app.status else {
            panic!("`opened` opens a document") // ui-text-exempt: test panic, never displayed
        };
        doc.selection.select_annot(AnnotSelection {
            target: AnnotTarget {
                page: 0,
                id: ObjId::new(9_001, 0),
                kind,
                // The SAME `/Subtype` for both kinds, deliberately. A ce
                // dimension is a `/Line` carrying `/IT /LineDimension`, so a
                // guard written as a string comparison would pass this test
                // for the wrong reason. Only the `AnnotKind` differs.
                subtype: "Line".to_owned(), // ui-text-exempt: a PDF /Subtype name, never displayed
                locked,
            },
            outline: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(10.0, 10.0)).into(),
            oriented: None,
        });
    };

    plant(&mut app, AnnotKind::Markup, false);
    assert!(
        live(&app),
        "★ Review AUTHORS MARKUP, and restyling a mark is exactly what Review is for. A guard \
         reaching for `edit_content` here would take the working verb away from the mode that \
         owns it — the defect `delete_is_not_offered_in_a_mode_that_cannot_perform_it` records \
         from the other direction"
    );

    app.ribbon.set_mode("edit");
    assert!(live(&app), "Edit authors markup too");

    app.ribbon.set_mode("read");
    assert!(
        !live(&app),
        "★ Read authors nothing. R9: the capability is absent rather than temporarily \
         unavailable, so the group renders NOTHING — and the mode selector is the disclosure"
    );

    // Rule 15: the ce dimension, with the identical `/Subtype`.
    app.ribbon.set_mode("review");
    plant(&mut app, AnnotKind::CeDimension, false);
    assert!(
        !live(&app),
        "a ce dimension is `set_dimension_style`'s, and `set_markup_style` regenerates one as a \
         bare line with its label and witness lines gone. Its `/Subtype` is `/Line`, exactly \
         like an arrow's, so only a `match` on `AnnotKind` tells them apart"
    );

    // The LOCK is deliberately NOT in this condition. §12.5.3 Table 165 bit
    // 8 is a fact about one annotation rather than about the build or the
    // mode, which is R9's textbook greying case — so the group stays DRAWN and
    // `pdfcer_gui_bands::markupband` greys it with `markup_locked`'s sentence. Folding the
    // lock in here would make the band flicker out of the ribbon on every
    // click that landed on a locked mark, with nothing left on screen to say
    // why.
    plant(&mut app, AnnotKind::Markup, true);
    assert!(
        live(&app),
        "a locked mark GREYS with a reason and must not make the group vanish — see \
         `ribbontabs::format::MARKUP_VISIBLE_WHEN`, and `pdfcer_gui_bands::markupband`, which draws the \
         greying because the shell draws none for an `Item::Custom`"
    );
}
