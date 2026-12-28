//! # `text::forms::authoring` — the words for **making** a form field
//!
//!
//! Its own file rather than more of `super`, for the reason `super`'s header
//! gives about itself: *"the reviewer of a disclosure sentence is reading a file
//! that contains nothing but disclosure sentences"*. It also keeps both files
//! comfortably inside R2 — `super` is already at 1,265 lines.
//!
//! ## The four disclosures, and why they are status lines
//!
//! `FieldAuthorOutcome` reports four things about a field that has just been
//! authored, and **not one of them is visible on the rendered page**. That is
//! the exact condition rule 4's surviving half describes: an inference the
//! operator cannot see still owes an off-canvas report. Decision 059 settled
//! *where* — the status line, never a mark on the canvas — so a screenshot of
//! the page with a merged field and a screenshot with an independent one are
//! identical, which is correct, and the status bar is what tells them apart.
//!
//! The sharpest is [`form_field_merged`]. A name that matches an existing field
//! does not make a second field; it makes a second **view** of the first, so
//! typing in one changes the other. An operator who meant to place two
//! independent boxes has placed one, and nothing about the page says so.
//!
//! ## What is deliberately NOT here
//!
//! The field-name stems (`Text`, `Check Box`, `Group`, …). Those are `/T`
//! strings written into the file, are what a form-filling script and an FDF
//! import key on, and translating them would rename every field for an operator
//! running a different language — invisibly, until the import failed. They live
//! on `FormFieldKind::name_prefix` as literals with that reasoning attached.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/forms/authoring.md`.

/// The noun for a text field, in a sentence.
#[must_use]
pub fn form_noun_text() -> String {
    "Text field".to_owned()
}

/// The noun for a check box, in a sentence.
#[must_use]
pub fn form_noun_check_box() -> String {
    "Check box".to_owned()
}

/// The noun for a radio button, in a sentence.
#[must_use]
pub fn form_noun_radio() -> String {
    "Radio button".to_owned()
}

/// The noun for a drop-down or list box, in a sentence.
#[must_use]
pub fn form_noun_choice() -> String {
    "Drop-down list".to_owned()
}

/// The noun for a push button, in a sentence.
#[must_use]
pub fn form_noun_push_button() -> String {
    "Button".to_owned()
}

/// Rule-4 disclosure: **pdfcer rewrote other people's buttons** so they keep
/// pointing at the field the operator just renamed.
#[must_use]
pub fn form_field_actions_retargeted(count: usize) -> String {
    format!(
        "pdfcer also updated {count} place(s) where a button referred to this field by its old \
         name, so those buttons still work. Any JavaScript in the document was not changed."
    )
}

/// Rule-4 disclosure: **buttons elsewhere now name a field that is gone**, and
/// pdfcer did not repair them.
#[must_use]
pub fn form_field_actions_orphaned(count: usize) -> String {
    format!(
        "⚠ {count} button reference(s) elsewhere in this document still name this field, and \
         pdfcer cannot repair them — those buttons will now do less than they say when pressed. \
         Any JavaScript naming it was not counted."
    )
}

/// **A widget property other than its geometry changed.**
#[must_use]
pub fn field_widget_property_changed(touched: &str, regenerated: bool) -> String {
    if regenerated {
        format!("Changed {touched}. The box was redrawn to match.")
    } else {
        format!("Changed {touched}.")
    }
}

/// What to call this kind in a sentence to the operator.
#[must_use]
pub fn form_noun(kind: pdfcer_gui_prefs::formfieldkind::FormFieldKind) -> String {
    match kind {
        pdfcer_gui_prefs::formfieldkind::FormFieldKind::Text => form_noun_text(),
        pdfcer_gui_prefs::formfieldkind::FormFieldKind::CheckBox => form_noun_check_box(),
        pdfcer_gui_prefs::formfieldkind::FormFieldKind::Radio => form_noun_radio(),
        pdfcer_gui_prefs::formfieldkind::FormFieldKind::Choice => form_noun_choice(),
        pdfcer_gui_prefs::formfieldkind::FormFieldKind::PushButton => form_noun_push_button(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A non-geometry edit does not report a move it did not make.**
    #[test]
    fn a_property_change_names_what_was_touched_and_not_a_move() {
        let line = field_widget_property_changed("the background colour", true);
        assert!(
            line.contains("the background colour"),
            "the receipt must name the control that was pressed: {line}"
        );
        assert!(
            !line.contains("moved"),
            "★ the defect, stated: a colour edit claimed a move: {line}"
        );
        assert_ne!(
            field_widget_property_changed("the border", true),
            field_widget_property_changed("the border", false),
            "whether the box was redrawn is the one fact this line adds"
        );
    }

    /// **Every noun is distinct**, because the confirmation line is the only
    /// place the operator learns which of five buttons they actually pressed.
    #[test]
    fn the_five_nouns_are_distinct() {
        let nouns = [
            form_noun_text(),
            form_noun_check_box(),
            form_noun_radio(),
            form_noun_choice(),
            form_noun_push_button(),
        ];
        for (i, a) in nouns.iter().enumerate() {
            for b in nouns.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }

    /// ⚠ **THESE THREE ARE STRING TESTS. What they cover, and what covers the
    /// rest — stated rather than implied.**
    #[test]
    fn a_rename_and_a_delete_say_different_things_about_other_peoples_buttons() {
        let repaired = form_field_actions_retargeted(3);
        let broken = form_field_actions_orphaned(3);

        // The load-bearing distinction, and it is not cosmetic. A rename REPAIRS
        // the actions; a delete cannot. A build that worded them alike would tell
        // the operator his form still works when it does not.
        assert!(
            repaired.contains("still work"),
            "a rename repoints the actions, so the sentence must say the buttons survive: {repaired}"
        );
        assert!(
            broken.contains("do less than they say"),
            "a delete leaves them naming nothing, and the operator's document is now degraded — the \
             sentence must name that consequence rather than count internals: {broken}"
        );
        assert!(
            !repaired.contains("do less than"),
            "the rename case must not borrow the delete case's alarm: {repaired}"
        );
        assert!(
            !broken.contains("still work"),
            "the delete case must not borrow the rename case's reassurance: {broken}"
        );
    }

    /// **Both name JavaScript as un-handled**, because `R55` forbids rewriting
    /// a script carrier and the count is therefore a floor on any scripted form.
    #[test]
    fn both_sentences_admit_that_javascript_was_not_handled() {
        for line in [
            form_field_actions_retargeted(1),
            form_field_actions_orphaned(1),
        ] {
            assert!(
                line.contains("JavaScript"),
                "R55 means pdfcer never rewrites a script, so a sentence about repairing references \
                 that does not say so overstates what happened: {line}"
            );
        }
    }

    /// **The rename count is ACTIONS, not buttons**, and the wording must not
    /// promise the distinction pdfcer does not draw.
    #[test]
    fn the_retarget_count_is_worded_as_places_not_buttons() {
        let line = form_field_actions_retargeted(3);
        assert!(
            line.contains("place(s)"),
            "the count is of ACTION REFERENCES; wording it as a button count claims a distinction \
             the engine explicitly does not draw: {line}"
        );
        assert!(
            !line.contains("3 button"),
            "…and specifically must not read as a count of buttons: {line}"
        );
    }
}
