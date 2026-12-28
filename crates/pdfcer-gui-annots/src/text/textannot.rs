//! # `text::textannot` — this crate's `textannot` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/textannot.md`.

pub use pdfcer_gui_properties::text::textannot::*;

use pdfcer_gui_base::wordmarkup::StampSize;

/// What the gallery does not offer, said once under it.
#[must_use]
pub const fn stamp_bound() -> &'static str {
    "These are the standard stamps. pdfcer does not add a name or a date to \
     them, because it does not know who you are."
}

/// The label over the stamp's size chooser.
#[must_use]
pub const fn stamp_size_heading() -> &'static str {
    "Size"
}

/// One label size, as an operator reads it in the chooser.
#[must_use]
pub fn stamp_size_label(size: StampSize) -> String {
    match size {
        StampSize::FitTheBox => "Fit the box I drew".to_string(),
        StampSize::Points(pt) => format!("{pt} pt"),
    }
}

/// **What the size chooser does to the box**, said once under it.
#[must_use]
pub const fn stamp_size_bound() -> &'static str {
    "The stamp gets wider if the words need it, and never narrower than the box you drew."
}

/// The label of the caret's new-paragraph choice.
#[must_use]
pub const fn caret_paragraph() -> &'static str {
    "New paragraph"
}

/// What the new-paragraph choice adds, said under it.
#[must_use]
pub const fn caret_paragraph_bound() -> &'static str {
    "Adds a paragraph mark (¶) above the caret, asking for a paragraph break there."
}

/// The disclosure after a caret is placed.
#[must_use]
pub fn caret_placed(page: usize) -> String {
    format!(
        "Insert-text comment added on page {}. The page's text is unchanged; \
         the words are in the comment.",
        page + 1
    )
}

/// The replace-text window's title.
#[must_use]
pub const fn replace_title() -> &'static str {
    "Replace text"
}

/// The sentence under the replace-text title.
#[must_use]
pub const fn replace_intro() -> &'static str {
    "The selected text is struck through and a caret follows it. The new words \
         are a proposal in a comment: the page's own text does not change."
}

/// The replace-text field's placeholder.
#[must_use]
pub const fn replace_hint() -> &'static str {
    "Replacement words"
}

/// Why Add is greyed in the replace-text window.
#[must_use]
pub const fn replace_accept_disabled() -> &'static str {
    "Type the replacement words first."
}

/// The disclosure after a replace-text comment is placed.
#[must_use]
pub fn replace_placed(page: usize) -> String {
    format!(
        "Replace-text comment added on page {}. The page's text is unchanged; \
         the replacement is in the comment.",
        page + 1
    )
}

/// Whether this `/Subtype` PAINTS its `/Contents` onto the page.
///
/// The first half of the surviving disclosure's guard — the second is the
/// engine's `appearance_rebaked` — so the question is asked in one place
/// rather than two. `subtype` is `pdfcer-core`'s own `Annotation::subtype_label`
/// output, reaching this shell as
/// [`pdfcer_forms::verbs::markup_author::MarkupNoteChange::subtype`]: the raw `/Subtype` name,
/// not a label of ours.
///
/// # Why the answer is `FreeText` and NOT the other two note-bearing kinds
///
/// Measured per kind rather than assumed for the family, and the family turns
/// out not to be uniform:
///
/// | `/Subtype` | `/Contents` painted? | re-baked by `set_markup_note`? |
/// |---|---|---|
/// | `FreeText` | **yes** — it is the appearance's own input | yes, when the appearance on disk is one pdfcer would have drawn |
/// | `Text` (sticky) | no — *"shown by the reader's popup, never painted on the page"* | no, and nothing is stale |
/// | `Stamp` | no — `stamp()` writes `/Name` and never writes `/Contents` at all; the painted label comes from the name | no, and nothing is stale |
///
/// ⇒ Editing a sticky note's or a stamp's note is **complete** and owes no
/// disclosure, whatever `appearance_rebaked` says — for those two `false` is
/// the correct and final answer, not a failure. Saying otherwise would be a
/// warning an operator learns to ignore, which costs the one case that is real.
///
/// The stamp row is the one worth reading twice. A stamp's `/Contents` is a
/// comment *about* the stamp, not the stamp's words — so it is not stale, it
/// was never the same thing. (Its painted label is separately unreachable: it
/// is baked into the `/AP` and stored under no key, so nothing can read it
/// back. That is a different gap and it is filed separately.)
#[must_use]
pub fn paints_its_note(subtype: &str) -> bool {
    subtype == "FreeText"
}

/// The status-line disclosure **after** a note is written, or `None` when the
/// edit was complete and nothing is owed.
#[must_use]
pub fn note_edit_disclosure(subtype: &str, appearance_rebaked: bool) -> Option<&'static str> {
    (paints_its_note(subtype) && !appearance_rebaked).then_some(
        "The comment on this text box was changed. The words printed on the \
         page were NOT redrawn: this box was drawn by another program, so \
         pdfcer keeps its appearance exactly as it is rather than replacing it \
         with a plainer version, and the page still reads what it did before.",
    )
}

/// The status-line disclosure after a note is **removed**, or `None`.
#[must_use]
pub fn note_clear_disclosure(subtype: &str, appearance_rebaked: bool) -> Option<&'static str> {
    (paints_its_note(subtype) && !appearance_rebaked).then_some(
        "The comment on this text box was removed. The words printed on the \
         page were NOT redrawn: this box was drawn by another program, so \
         pdfcer keeps its appearance exactly as it is rather than emptying it, \
         and the page still reads what it did before.",
    )
}

/// The status-line disclosure after a mark is placed whose words contained
/// characters pdfcer could **not** write, or `None`.
#[must_use]
pub fn placed_unencodable(count: usize) -> Option<String> {
    (count > 0).then(|| {
        format!(
            "{count} character(s) in these words have no code in the font this mark is drawn \
             in, and were written as `?`. The rest of the mark is exactly as you typed it."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The note-bearing and geometric subtypes the tests below ask about.
    const QUIET: [&str; 6] = ["Text", "Stamp", "Square", "Highlight", "Line", "Polygon"];

    /// ☑ **Every label size the chooser offers has a distinct label, and the
    /// numeric ones carry their unit.**
    #[test]
    fn every_offered_stamp_size_is_named_distinctly_and_carries_its_unit() {
        use pdfcer_gui_base::wordmarkup::STAMP_SIZES;
        for size in STAMP_SIZES {
            let label = stamp_size_label(*size);
            assert!(!label.is_empty(), "{size:?} has no label");
            match size {
                StampSize::Points(pt) => {
                    assert!(
                        label.contains("pt"),
                        "{pt} pt is offered without its unit: {label:?}"
                    );
                    assert!(
                        label.contains(&pt.to_string()),
                        "{pt} pt is offered without its number: {label:?}"
                    );
                }
                // The policy entry must NOT read as a number, which is the
                // whole reason it is a sentence. Asserted rather than trusted,
                // because "Auto" would pass every other clause here.
                StampSize::FitTheBox => assert!(
                    !label.chars().any(|c| c.is_ascii_digit()),
                    "the fit-the-box entry reads as a size: {label:?}"
                ),
            }
        }
        for (i, a) in STAMP_SIZES.iter().enumerate() {
            for b in STAMP_SIZES.iter().skip(i + 1) {
                assert_ne!(
                    stamp_size_label(*a),
                    stamp_size_label(*b),
                    "two entries in the size chooser read the same"
                );
            }
        }
    }

    /// **The size disclosure says the box GROWS and says it is never
    /// narrowed** — both halves, because either alone is a different promise.
    #[test]
    fn the_size_disclosure_states_both_directions() {
        let said = stamp_size_bound();
        assert!(
            said.contains("wider"),
            "the growth half is missing: {said:?}"
        );
        assert!(
            said.contains("never"),
            "the never-shrunk half is missing: {said:?}"
        );
        assert!(!stamp_size_heading().is_empty());
    }

    /// **Exactly one of the four rows owes the operator a sentence: a
    /// `/FreeText` whose appearance the engine did NOT re-bake.**
    #[test]
    fn only_a_foreign_text_box_appearance_owes_the_operator_a_sentence() {
        // ROW 4 — the disclosure. The positive control, first, because it is
        // what stops everything below it being vacuous.
        assert!(
            note_edit_disclosure("FreeText", false).is_some(),
            "a /FreeText whose appearance pdfcer did not author keeps that \
             appearance, so the note moved and the page did not"
        );
        assert!(
            note_clear_disclosure("FreeText", false).is_some(),
            "removing the note is the worse surprise of the two and must speak \
             at least as loudly"
        );

        // ROW 3 — same subtype, appearance re-baked. The page moved with the
        // words, in one undo entry, and the operator can see it.
        assert!(
            note_edit_disclosure("FreeText", true).is_none(),
            "set_markup_note re-baked the appearance in the same command, so there \
             is no second half left to disclose"
        );
        assert!(
            note_clear_disclosure("FreeText", true).is_none(),
            "the box was emptied along with its note; warning otherwise is the \
             deleted limitation sentence coming back"
        );

        // ROWS 1 and 2 — a sticky and a stamp, in BOTH values of the flag,
        // because for them `false` is correct and final rather than a failure.
        for quiet in QUIET {
            assert!(
                !paints_its_note(quiet),
                "/{quiet} does not paint its /Contents, so a note edit on one \
                 is complete"
            );
            for rebaked in [false, true] {
                assert!(
                    note_edit_disclosure(quiet, rebaked).is_none(),
                    "/{quiet} was warned with appearance_rebaked={rebaked}; \
                     false is the correct and final answer for this subtype"
                );
                assert!(
                    note_clear_disclosure(quiet, rebaked).is_none(),
                    "/{quiet} was warned with appearance_rebaked={rebaked}"
                );
            }
        }

        assert!(
            paints_its_note("FreeText"),
            "a /FreeText's /Contents IS its appearance's input"
        );
    }

    /// **Each disclosure says what did NOT change, and WHY it was left
    /// alone.**
    #[test]
    fn both_disclosures_state_the_half_that_did_not_move_and_why() {
        let edited = note_edit_disclosure("FreeText", false).expect("a foreign box discloses");
        let cleared = note_clear_disclosure("FreeText", false).expect("a foreign box discloses");
        for (what, s) in [("edit", edited), ("clear", cleared)] {
            assert!(
                s.contains("NOT"),
                "the {what} disclosure dropped its negative clause: {s:?}"
            );
            assert!(
                s.contains("printed on the page"),
                "the {what} disclosure must name the page, not just the box: {s:?}"
            );
            assert!(
                s.contains("another program"),
                "the {what} disclosure must name WHY the appearance was left \
                 alone, or it reports a capability pdfcer is missing instead \
                 of a decision it made: {s:?}"
            );
            assert!(
                !s.contains("cannot redraw"),
                "the {what} disclosure still claims pdfcer cannot redraw a text \
                 box; set_markup_note has re-baked since 95a936e: {s:?}"
            );
        }
        assert_ne!(
            edited, cleared,
            "changing a note and removing one are different acts and must not share a string"
        );
    }
}
