//! # `panels::comments::tests` — the Comments panel's assertions that need the app:
//! the mode's capabilities reaching the panel, and the ribbon reaching it.
//!
//! ⚠ **`#![cfg(test)]` on the first line**: `tools/gates/check-ui-strings.sh`
//! recognises a test-only file by that inner attribute.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/comments/tests.md`.
#![cfg(test)]

use super::*;
use crate::panels::Panel;

/// **A READING STANCE OFFERS NO CONTROL THAT WRITES.**
///
/// # The defect, and how it was actually found
///
/// On 2026-09-05 the Delete button and the note editor were both drawn,
/// **live and effective, in Read** — the mode whose entire stated posture
/// is *the document is not yours to alter*. `deletable` asked
/// `EditSession::annotation_deletion_refusal`, which answers *"would the
/// engine refuse this document?"* (encrypted, certified) and says nothing
/// whatever about the operator's stance. Nothing else asked either.
///
/// It was found by launching the release binary **off screen** on the
/// comment fixture and reading its trace:
///
/// ```text
/// mode-changed to=read panels=4
/// comments-panel listed=3 with_note=3 authors=3 replies=1
/// ui-rect name=comments.note_edit rect=[[1086.0 347.0] - [1146.9 365.0]]
/// ui-rect name=comments.delete    rect=[[1133.7 368.0] - [1239.0 386.0]]
/// ```
///
/// At that moment forty-six tests over this panel passed, all twenty-nine
/// gates were green, and the ribbon comparison exited 0. **R1 is the rule
/// this illustrates**: a green suite is not a report of working software.
///
/// # Why the older tests could not have caught it, and why this one can
///
/// None of them enters a *mode*. They call the panel with an `OpenDoc` and
/// no stance at all, and `canvas::tool::capabilities` falls back to
/// `Capabilities::FULL` for an unset `Context` — deliberately, and
/// correctly, since a build with no validated manifest must not silently
/// withhold everything. So every existing test ran as though it were in
/// Edit and could not have seen this.
///
/// And a predicate test would have been worse than none: this project's
/// standing lesson is that **a unit test which calls the verb cannot see
/// the chain in front of it** — eight green tests once passed while the
/// feature did one of fourteen things. A test of a
/// `should_offer_delete(caps)` helper would have passed on the exact build
/// that never called it. So this drives the real `body` through
/// `Context::run_ui` and counts what was actually **drawn**.
///
/// # Both stances, deliberately
///
/// An absence assertion alone is vacuous — it passes on a panel that draws
/// nothing at all, on a fixture with no comments, or on a build where the
/// count is never incremented. The Review half is the positive control: it
/// proves the fixture has rows, that the count rises, and therefore that
/// the Read half is measuring a real absence rather than an empty room.
#[test]
fn a_reading_stance_offers_no_control_that_writes_to_the_document() {
    use crate::app::modes::Capabilities;

    fn writing_controls_in(caps: Capabilities) -> u32 {
        let ctx = egui::Context::default();
        pdfcer_gui_canvas::tool::store_capabilities(&ctx, caps);
        // The engine's own threaded-comment fixture — real annotations
        // with real authors, which is what makes the positive control
        // below a control rather than a formality.
        let doc = crate::app::state::open_fixture("annot/thread.pdf");
        let mut state = crate::panels::PanelsState::default();
        let mut actions = Vec::new();
        let mut drawn = 0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        // Two frames, for `dimension_groups`' reason: an immediate-mode
        // layout's first pass is a guess, and the scroll area's own size
        // settles on the second.
        for _ in 0..2 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                body(ui, &doc, &mut state, &mut actions);
                drawn = state.comments_mut().writing_controls_drawn;
            });
        }
        drawn
    }

    let review = writing_controls_in(Capabilities::FULL);
    assert!(
        review > 0,
        "the positive control drew nothing, so the Read assertion below \
         would pass on an empty panel and prove nothing"
    );

    // Read's stance, spelled as the capability rather than the mode name:
    // Capabilities::for_mode derives this from the mode's tab list,
    // and a test naming "read" would be asserting against a string the
    // manifest owns rather than against the property that matters.
    let read = writing_controls_in(Capabilities::NONE);
    assert_eq!(
        read, 0,
        "a reading stance drew {read} control(s) that write to the \
         document — Read may READ a comment somebody else wrote, and may \
         not delete it or retype it"
    );
}

use crate::shell::{commands, manifest};
use egui_shell::CommandRegistry;
use std::collections::BTreeSet;

/// **The command that opens this panel exists and is on the ribbon.**
#[test]
fn the_comments_command_is_reachable_from_the_ribbon() {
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

/// **The panel and this module name the same command.**
#[test]
fn the_panel_enum_and_this_module_agree() {
    assert_eq!(Panel::Comments.command_id(), COMMAND_ID);
}

/// **A READING STANCE OFFERS NO REPLY EDITOR EITHER — including when one
/// is already open.**
#[test]
fn a_reading_stance_draws_no_reply_editor_even_with_a_reply_draft_open() {
    use crate::app::modes::Capabilities;

    fn writing_controls_with_a_reply_open(caps: Capabilities) -> u32 {
        let ctx = egui::Context::default();
        pdfcer_gui_canvas::tool::store_capabilities(&ctx, caps);
        let doc = crate::app::state::open_fixture("annot/thread.pdf");
        let listing = model::collect(
            &doc.session.view(),
            doc.session.view().source(),
            &doc.pages,
            &model::ce_dimension_annots(&doc.session),
        );
        let target = listing.rows.iter().find_map(|row| row.id).expect(
            "the fixture must carry an addressable annotation, or this test \
             seeds nothing and proves nothing",
        );

        let mut state = crate::panels::PanelsState::default();
        // Seeded at the document's CURRENT epoch, or `NoteDraft::sync` would
        // drop it on the first frame and the test would assert about a panel
        // with no editor open — passing for the wrong reason.
        state
            .comments_mut()
            .draft
            .begin_reply(target, doc.edit_epoch);
        state.comments_mut().draft.text_mut().push_str("an answer");

        let mut actions = Vec::new();
        let mut drawn = 0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        for _ in 0..2 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                body(ui, &doc, &mut state, &mut actions);
                drawn = state.comments_mut().writing_controls_drawn;
            });
        }
        drawn
    }

    let review = writing_controls_with_a_reply_open(Capabilities::FULL);
    assert!(
        review > 0,
        "the positive control drew nothing, so the Read assertion below would \
         pass on an empty panel and prove nothing"
    );

    let read = writing_controls_with_a_reply_open(Capabilities::NONE);
    assert_eq!(
        read, 0,
        "a reading stance drew {read} writing control(s) with a reply draft \
         open — Read may read a conversation and may not join one, and the \
         stance check must come before the draft branch rather than after it"
    );
}
