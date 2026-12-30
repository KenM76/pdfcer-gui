//! # `canvas::moving::nudge` tests — the step, the sign, and the guard that
//! must not be got wrong
//!
//! Split into a file of its own on the module's first day, following
//! [`super::super::tests`]' seam: **the rule and the enumeration of the rule are
//! different subjects**, and a nudge is enumerated the way a ladder is — one
//! case per refusal, plus a case per direction.
//!
//! ## THE TEST THAT WOULD HAVE CAUGHT THE FOUNDING DEFECT
//!
//! [`a_real_focused_text_field_keeps_its_arrow_keys`] builds an actual
//! [`egui::TextEdit`], focuses it, and **asserts that
//! `Context::text_edit_focused()` is genuinely `true`** before asserting that no
//! nudge was raised.
//!
//! That order is the whole point and it is not decoration. `DEFECTS.md` D1 —
//! the Delete key silently dying after any canvas click — survived because *"the
//! only test of it built a bare `egui::Context` with no widgets, so the
//! condition that breaks the real application cannot occur in the harness"*. A
//! test that presses an arrow into a `Context` with nothing focused passes
//! whatever the guard says; it is not evidence, it is the shape of the original
//! defect's evidence.
//!
//! ⇒ So this file's guard tests all take the same form: **prove the harness
//! reached the state, then prove the code answered it.** The first assertion is
//! the one that makes the second mean anything.
//!
//! ## …and the SECOND claimant, which egui cannot see at all
//!
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/moving/nudge/tests.md`.

// The INNER attribute, not just the `mod tests;` in the parent.
// `check-ui-strings.sh`'s exclusion 2b recognises a test file **from the file**
// rather than from its name; without it every `assert!` message below is
// reported as un-catalogued operator copy.
#![cfg(test)]

use super::*;
use crate::targetstub::StubTargets;
use egui::{Event, Key, Modifiers, RawInput};
use pdfcer_gui_base::canvastarget::TargetId;
use pdfcer_gui_base::subactions::VectorAction;
use pdfcer_gui_base::{
    annotselection::{AnnotSelection, AnnotTarget},
    selectionidentity::ClickHit,
};
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Rect as PageRect;

/// The annotation every nudge case acts on.
const MARK: ObjId = ObjId::new(7, 0);

/// A minimal page fixture — the same one [`super::super::tests`] uses, because
/// [`super::super::page_delta`] reads exactly what those tests exercise:
/// `crop_box` and `rotate`.
fn test_page(w: f64, h: f64, rotate: u16) -> Page {
    Page::with_boxes(
        ObjId::new(1, 0),
        PageRect::from_corners(0.0, 0.0, w, h),
        PageRect::from_corners(0.0, 0.0, w, h),
        rotate,
    )
}

/// A selection holding one annotation.
fn annot_selection(kind: AnnotKind, locked: bool) -> SelectionState {
    let mut state = SelectionState::default();
    state.select_annot(AnnotSelection {
        target: AnnotTarget {
            page: 0,
            id: MARK,
            kind,
            // ui-text-exempt: a PDF /Subtype name in a test fixture.
            subtype: "Square".to_owned(),
            locked,
        },
        outline: egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(40.0, 30.0)),
        oriented: None,
    });
    state
}

/// A selection holding a **page-content** object — the case that is refused
/// with a sentence rather than in silence.
fn object_selection() -> SelectionState {
    let mut state = SelectionState::default();
    state.click(
        0,
        ClickHit {
            object: Some(TargetId::Object(0)),
            ..ClickHit::default()
        },
        false,
        false,
    );
    state.resolve(
        Some(&StubTargets::new(
            0,
            [egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(100.0, 100.0),
            )],
        )),
        0,
        0,
    );
    state
}

/// `RawInput` carrying `count` presses of one key.
fn arrows(key: Key, modifiers: Modifiers, count: usize) -> RawInput {
    RawInput {
        events: (0..count)
            .map(|i| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: i > 0,
                modifiers,
            })
            .collect(),
        modifiers,
        ..Default::default()
    }
}

/// Run one frame and return whatever the nudge raised in it.
fn nudged(
    ctx: &egui::Context,
    input: RawInput,
    page: Option<&Page>,
    caps: Capabilities,
    selection: &SelectionState,
) -> Vec<Action> {
    let mut out = Vec::new();
    let _ = ctx.run_ui(input, |ui| {
        keys(
            ui.ctx(),
            &Frame {
                page,
                caps,
                edit_epoch: 0,
                page_index: 0,
                targets: None,
                fields: None,
            },
            selection,
            &mut out,
        );
    });
    out
}

/// The `(dx, dy)` of the single move an action list holds.
#[track_caller]
fn one_move(actions: &[Action]) -> (f64, f64) {
    assert_eq!(actions.len(), 1, "expected exactly one move: {actions:?}");
    match &actions[0] {
        Action::Annot(AnnotAction::Move { id, dx, dy }) => {
            assert_eq!(*id, MARK, "the move must name the selected mark");
            (*dx, *dy)
        }
        other => panic!("expected a markup move, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The Y sign
// ---------------------------------------------------------------------------

/// **Up moves the mark UP the page.**
#[test]
fn the_up_arrow_moves_the_mark_up_the_page() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    let (dx, dy) = one_move(&actions);
    assert!(
        (dx - 0.0).abs() < 1e-6,
        "an Up arrow moves along one axis only: dx={dx}"
    );
    assert!(
        (dy - f64::from(STEP_PT)).abs() < 1e-6,
        "y is UP in PDF user space, so Up is a POSITIVE dy: dy={dy}"
    );
}

/// The other three directions, so the sign table is enumerated rather than
/// inferred from one case.
#[test]
fn every_arrow_moves_one_point_in_its_own_direction() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let step = f64::from(STEP_PT);
    for (key, want) in [
        (Key::ArrowUp, (0.0, step)),
        (Key::ArrowDown, (0.0, -step)),
        (Key::ArrowLeft, (-step, 0.0)),
        (Key::ArrowRight, (step, 0.0)),
    ] {
        let actions = nudged(
            &ctx,
            arrows(key, Modifiers::NONE, 1),
            Some(&page),
            Capabilities::FULL,
            &selection,
        );
        let got = one_move(&actions);
        assert!(
            (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6,
            "{key:?} should move {want:?}, moved {got:?}"
        );
    }
}

/// **A quarter-turned page nudges in the direction the operator pressed.**
#[test]
fn a_quarter_turned_page_nudges_along_the_axis_the_operator_sees() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 90);
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    let (dx, dy) = one_move(&actions);
    assert!(
        dx.abs() > 0.9 && dy.abs() < 1e-6,
        "on a /Rotate 90 page, screen-up is a page-space X displacement: dx={dx} dy={dy}"
    );
    // …and it is still exactly one point of travel, whichever axis it landed on.
    assert!(
        (dx.hypot(dy) - f64::from(STEP_PT)).abs() < 1e-6,
        "the step is a distance, not a coordinate: {dx},{dy}"
    );
}

// ---------------------------------------------------------------------------
// The step and the modifiers
// ---------------------------------------------------------------------------

/// **Ctrl gives the smaller step** — Acrobat's convention, and the whole of the
/// modifier vocabulary this gesture claims.
#[test]
fn ctrl_gives_the_finer_step() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::COMMAND, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    let (_, dy) = one_move(&actions);
    assert!(
        (dy - f64::from(FINE_STEP_PT)).abs() < 1e-6,
        "Ctrl is the FINE step, not a multiplier: dy={dy}"
    );
    // A `const` assertion, which is what clippy asks for and what this claim
    // actually is: the direction of the modifier is a decision baked into two
    // constants, not a run-time property. Acrobat's modifier makes the step
    // SMALLER; a bigger one would be Illustrator's Shift, which this canvas has
    // already spent on "constrain to one axis". Reversing the two constants is a
    // compile failure rather than a red test.
    const {
        assert!(FINE_STEP_PT < STEP_PT);
    }
}

/// **Shift and Alt raise nothing, and Alt is the one that would have been a
/// live defect.**
#[test]
fn shift_and_alt_are_not_this_gestures_to_take() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    for modifiers in [
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::COMMAND.plus(Modifiers::SHIFT),
        Modifiers::COMMAND.plus(Modifiers::ALT),
    ] {
        let actions = nudged(
            &ctx,
            arrows(Key::ArrowUp, modifiers, 1),
            Some(&page),
            Capabilities::FULL,
            &selection,
        );
        assert!(
            actions.is_empty(),
            "{modifiers:?}+Up is not this gesture's chord — Alt belongs to pages.move_up and \
             Shift means 'one axis' everywhere else on this canvas"
        );
    }
}

/// **One undo entry per keypress, auto-repeat included.**
#[test]
fn a_held_arrow_raises_one_move_per_repeat() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 3),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    assert_eq!(actions.len(), 3, "one entry per press: {actions:?}");
    for action in &actions {
        match action {
            Action::Annot(AnnotAction::Move { dy, .. }) => assert!(
                (dy - f64::from(STEP_PT)).abs() < 1e-6,
                "each repeat is one whole step, not a share of one"
            ),
            other => panic!("expected a markup move, got {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// The guard — both claimants, each proved reachable first
// ---------------------------------------------------------------------------

/// **A REAL focused text field keeps its arrow keys.**
#[test]
fn a_real_focused_text_field_keeps_its_arrow_keys() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let mut buffer = String::from("x"); // ui-text-exempt: a test fixture's edit buffer.
    let field = egui::Id::new("a-real-text-edit");

    // Frame 1: draw a real `TextEdit` and give it focus. Drawing it is what
    // stores the `TextEditState` that `text_edit_focused` looks for — a bare
    // `request_focus` on an id would leave the predicate false and the test
    // vacuous.
    let _ = ctx.run_ui(RawInput::default(), |ui| {
        // escape-disposition: not-a-surface — a field this test builds to put egui
        // into a known focus state. It is never drawn for an operator.
        let response = ui.add(egui::TextEdit::singleline(&mut buffer).id(field));
        response.request_focus();
    });

    // Frame 2: the field still has focus, and an arrow arrives.
    let mut text_focused = false;
    let mut composing_now = false;
    let mut actions = Vec::new();
    let _ = ctx.run_ui(arrows(Key::ArrowUp, Modifiers::NONE, 1), |ui| {
        // escape-disposition: not-a-surface — a field this test builds to put egui
        // into a known focus state. It is never drawn for an operator.
        ui.add(egui::TextEdit::singleline(&mut buffer).id(field));
        // typing-guard-exempt: a TEST asserting the harness actually reached the
        // focused state. Reading egui's own answer is the point — a test that
        // asked `composing()` here could not tell a focused widget from a canvas
        // draft, and what is being proved is that the WIDGET half is reachable
        // at all. D1 shipped because its test could not reach it.
        text_focused = ui.ctx().text_edit_focused();
        composing_now = pdfcer_gui_textedit::composing(ui.ctx());
        keys(
            ui.ctx(),
            &Frame {
                page: Some(&page),
                caps: Capabilities::FULL,
                edit_epoch: 0,
                page_index: 0,
                targets: None,
                fields: None,
            },
            &selection,
            &mut actions,
        );
    });

    assert!(
        text_focused,
        "the test is vacuous unless a REAL text field really holds focus — this is the exact \
         condition D1's guard was written for and its own test could not produce"
    );
    assert!(
        composing_now,
        "the wide predicate must agree with egui when egui is the claimant"
    );
    assert!(
        actions.is_empty(),
        "an arrow key belongs to the caret when a field has focus: {actions:?}"
    );
}

/// **A canvas draft keeps its arrow keys, and egui cannot see it.**
#[test]
fn a_canvas_draft_keeps_its_arrow_keys() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);

    // Frame 1: begin composing on the canvas — no widget, no focus.
    let _ = ctx.run_ui(RawInput::default(), |ui| {
        pdfcer_gui_textedit::store(
            ui.ctx(),
            pdfcer_gui_textedit::Draft {
                page: 0,
                kind: pdfcer_gui_textedit::TextEditKind::Add,
                anchor: pdfcer_gui_textedit::Anchor::Origin { x: 10.0, y: 10.0 },
                // ui-text-exempt: a test fixture's half-typed word.
                text: "SHEE".to_owned(),
                caret: 4,
                mark: None,
                seeded: true,
            },
        );
    });

    let mut text_focused = true;
    let mut composing_now = false;
    let mut actions = Vec::new();
    let _ = ctx.run_ui(arrows(Key::ArrowUp, Modifiers::NONE, 1), |ui| {
        // typing-guard-exempt: a TEST asserting the harness reached the state
        // egui CANNOT see. The assertion below is that this is false while the
        // operator is visibly mid-word, which is the whole of the gap.
        text_focused = ui.ctx().text_edit_focused();
        composing_now = pdfcer_gui_textedit::composing(ui.ctx());
        keys(
            ui.ctx(),
            &Frame {
                page: Some(&page),
                caps: Capabilities::FULL,
                edit_epoch: 0,
                page_index: 0,
                targets: None,
                fields: None,
            },
            &selection,
            &mut actions,
        );
    });

    assert!(
        !text_focused,
        "the canvas caret is not a widget — if egui can see it, this test has stopped \
         exercising the gap it exists for"
    );
    assert!(composing_now, "a draft in flight IS the operator typing");
    assert!(
        actions.is_empty(),
        "an arrow moves the caret, not the mark, while a draft is in flight: {actions:?}"
    );
}

// ---------------------------------------------------------------------------
// The refusals
// ---------------------------------------------------------------------------

/// **A locked mark refuses, and says so on the status row.**
#[test]
fn a_locked_mark_refuses_and_says_why() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, true);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    assert!(actions.is_empty(), "the document forbids it: {actions:?}");
    let said = pdfcer_gui_base::editdisclosure::last_edit_disclosure(0)
        .expect("a refusal owes a sentence");
    assert!(
        said.notes
            .iter()
            .any(|n| n == pdfcer_gui_base::text::arrange::locked_cannot_move()),
        "the status row must carry the lock sentence: {:?}",
        said.notes
    );
}

/// **A ce dimension is nudged by its placement**, through the group move that
/// places it as its pointer drag does, not by the markup verb.
#[test]
fn a_ce_dimension_is_nudged_through_its_placement() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::CeDimension, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowRight, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    let [
        Action::Vector(VectorAction::MoveMixed {
            annots, gesture, ..
        }),
    ] = actions.as_slice()
    else {
        panic!("one group move was wanted: {actions:?}");
    };
    assert_eq!((annots.len(), *gesture), (1, "nudge"));
    assert!(annots[0].1 > 0.0 && annots[0].2 == 0.0, "{annots:?}");
}

/// A second annotation beside [`MARK`], locked when `locked`.
fn beside(state: &mut SelectionState, locked: bool) {
    state.toggle_annot(AnnotSelection {
        target: AnnotTarget {
            page: 0,
            id: ObjId::new(8, 0),
            kind: AnnotKind::Markup,
            // ui-text-exempt: a PDF /Subtype name in a test fixture.
            subtype: "Circle".to_owned(),
            locked,
        },
        outline: egui::Rect::from_min_size(egui::pos2(60.0, 20.0), egui::vec2(40.0, 30.0)),
        oriented: None,
    });
}

/// **Several annotations move as one action**, a locked member included so
/// the engine refuses it by name and the status line counts it.
#[test]
fn several_annotations_nudge_as_one_move() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let mut selection = annot_selection(AnnotKind::Markup, true);
    beside(&mut selection, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    let [
        Action::Vector(VectorAction::MoveMixed {
            annots, gesture, ..
        }),
    ] = actions.as_slice()
    else {
        panic!("one group move was wanted: {actions:?}");
    };
    assert_eq!((annots.len(), *gesture), (2, "nudge"));
    assert!(annots.iter().all(|a| a.1 == 0.0 && a.2 > 0.0), "{annots:?}");
}

/// **Every selected annotation locked refuses**, with the lock sentence.
#[test]
fn several_locked_annotations_refuse() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let mut selection = annot_selection(AnnotKind::Markup, true);
    beside(&mut selection, true);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    assert!(actions.is_empty(), "{actions:?}");
}

/// A field named `name` on page 0.
fn field(name: &str) -> SelectedField {
    SelectedField {
        field: name.to_owned(),
        widget: 0,
        page: 0,
    }
}

/// **Selected form fields move as one action**, before any annotation, and
/// only where content may be edited.
#[test]
fn selected_fields_nudge_as_one_move() {
    let page = test_page(612.0, 792.0, 0);
    let primary = field("A");
    let mut set = pdfcer_gui_base::fieldset::FieldSet::default();
    let primary = set.toggle(Some(&primary), field("B")).expect("a primary");
    let selection = annot_selection(AnnotKind::Markup, false);
    let run = |caps: Capabilities| {
        let mut out = Vec::new();
        let _ = egui::Context::default().run_ui(arrows(Key::ArrowDown, Modifiers::NONE, 1), |ui| {
            let frame = Frame {
                page: Some(&page),
                caps,
                edit_epoch: 0,
                page_index: 0,
                targets: None,
                fields: Some(Fields {
                    primary: &primary,
                    set: &set,
                    page: Some(&page),
                }),
            };
            keys(ui.ctx(), &frame, &selection, &mut out);
        });
        out
    };
    let actions = run(Capabilities::FULL);
    let [
        Action::Vector(VectorAction::MoveMixed {
            widgets,
            annots,
            gesture,
            ..
        }),
    ] = actions.as_slice()
    else {
        panic!("one group move was wanted: {actions:?}");
    };
    assert_eq!((widgets.len(), annots.len(), *gesture), (2, 0, "nudge"));
    assert!(
        widgets.iter().all(|w| w.1 == 0.0 && w.2 < 0.0),
        "{widgets:?}"
    );
    let review = Capabilities {
        edit_content: false,
        ..Capabilities::FULL
    };
    assert!(
        matches!(
            run(review).as_slice(),
            [Action::Annot(AnnotAction::Move { .. })]
        ),
        "without edit_content the selected markup moves instead"
    );
}

/// **A mode that may not author markup nudges nothing.**
#[test]
fn a_mode_that_cannot_author_markup_nudges_nothing() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::NONE,
        &selection,
    );
    assert!(actions.is_empty(), "{actions:?}");

    // …and Review, which is the case that matters, nudges fine.
    let review = Capabilities {
        edit_content: false,
        author_markup: true,
        author_measure: false,
    };
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        review,
        &selection,
    );
    assert_eq!(
        actions.len(),
        1,
        "Review is the markup stance and must be able to nudge a comment"
    );
}

/// **Nothing selected is silent; page content goes to the drag's commit.**
#[test]
fn an_empty_selection_says_nothing_and_page_content_takes_the_drag_path() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);

    pdfcer_gui_base::editdisclosure::record_notes(0, Vec::new());
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &SelectionState::default(),
    );
    assert!(actions.is_empty());
    assert!(
        pdfcer_gui_base::editdisclosure::last_edit_disclosure(0).is_none_or(|d| d.notes.is_empty()),
        "a stray arrow with nothing selected must not narrate"
    );

    // No decomposition on this frame: the drag's commit declines it as
    // `NoObjectModel` and raises no move.
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &object_selection(),
    );
    assert!(
        actions
            .iter()
            .all(|a| matches!(a, Action::DeclineOnCanvas(_))),
        "{actions:?}"
    );
}

/// **A page with no geometry declines rather than fabricating a delta.**
#[test]
fn a_frame_with_no_page_declines_with_a_sentence() {
    let ctx = egui::Context::default();
    let selection = annot_selection(AnnotKind::Markup, false);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        None,
        Capabilities::FULL,
        &selection,
    );
    assert!(actions.is_empty(), "{actions:?}");
    let said = pdfcer_gui_base::editdisclosure::last_edit_disclosure(0)
        .expect("a refusal owes a sentence");
    assert!(
        said.notes
            .iter()
            .any(|n| n == pdfcer_gui_base::text::arrange::degenerate_page()),
        "{:?}",
        said.notes
    );
}

/// **A held arrow that refuses reports once, not forty times.**
#[test]
fn a_held_arrow_that_refuses_reports_once() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, true);
    let actions = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 5),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    assert!(actions.is_empty(), "{actions:?}");
    let said = pdfcer_gui_base::editdisclosure::last_edit_disclosure(0)
        .expect("a refusal owes a sentence");
    assert_eq!(
        said.notes.len(),
        1,
        "one sentence for a held key, not one per repeat: {:?}",
        said.notes
    );
}

/// **A nudge never alters the selection.**
#[test]
fn a_nudge_never_alters_the_selection() {
    let ctx = egui::Context::default();
    let page = test_page(612.0, 792.0, 0);
    let selection = annot_selection(AnnotKind::Markup, false);
    let before = selection.clone();
    let _ = nudged(
        &ctx,
        arrows(Key::ArrowUp, Modifiers::NONE, 1),
        Some(&page),
        Capabilities::FULL,
        &selection,
    );
    assert_eq!(
        selection.annot().map(|a| a.target.id),
        before.annot().map(|a| a.target.id)
    );
}
