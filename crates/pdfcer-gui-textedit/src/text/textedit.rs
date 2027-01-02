//! # `text::textedit` — this crate's share of the `textedit` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/text/textedit.md`.

use pdfcer_core::text_edit::BlockAlignment;
use pdfcer_gui_base::editmodel::disposition::Reason;
pub use pdfcer_gui_base::text::textedit::*;

/// The multi-run **disclosure** — what `spans_runs()` used to refuse.
#[must_use]
pub const fn shares_the_line_note() -> &'static str {
    "This line is drawn as several separate pieces. You are editing the piece you clicked; the \
     pieces beside it will stay exactly where they are, so a longer replacement may overlap \
     them."
}

/// The disclosure appended when the edit pinned the text after it.
#[must_use]
pub fn pinned_tail_disclosure(reason: Reason) -> String {
    let because = match reason {
        Reason::Rotated => {
            "this text is rotated, so moving what follows it sideways would move it the wrong way"
        }
        // The commonest reason on this operator's documents by a wide margin,
        // and the one whose wording matters most: he is looking at what appears
        // to be one line and pdfcer has just edited one piece of it.
        Reason::SharesTheLine => {
            "this line is drawn as several separate pieces and the others are not part of your edit"
        }
        Reason::Flush(BlockAlignment::Right) => "this text is right-aligned",
        Reason::Flush(BlockAlignment::Center) => "this text is centred",
        Reason::Flush(BlockAlignment::Justified) => "this text is justified",
        // `BlockAlignment` is `#[non_exhaustive]`, so a wildcard is required
        // rather than optional. It answers with the general form of the same
        // fact, which is true of every alignment that is not Left.
        Reason::Flush(_) => "the text after this one is lined up against something",
        // Unreachable — neither of these pins — and answered rather than
        // panicked, because a disclosure is not worth a crash in the frame that
        // is trying to draw. See `Reason::pins_the_tail`, which is the predicate
        // the caller gates on.
        Reason::LeftAligned | Reason::AlignmentUndetectable => {
            "the text after this one was kept \
                                                               in place"
        }
    };
    format!(
        "layout: the text after your edit was left exactly where it was, because {because}. If \
         what you typed is longer than what it replaced, it may now overlap — check the page \
         before saving."
    )
}

/// A reflow that ran and produced the same number of lines.
#[must_use]
pub const fn reflow_unchanged() -> &'static str {
    "This paragraph already fitted its box, so re-wrapping it changed nothing."
}

/// An alignment applied to a paragraph of one line, which has no width of its
/// own to align within.
#[must_use]
pub const fn align_single_line() -> &'static str {
    "This paragraph is one line, so it has no width of its own to align within. Nothing moved."
}

/// A line spacing applied to a paragraph of one line, which has no distance
/// between lines to change.
#[must_use]
pub const fn spacing_single_line() -> &'static str {
    "This paragraph is one line, so there is no space between lines to change. Nothing moved."
}

/// New text placed by a click is one line, so the pen's alignment and line
/// spacing have nothing to act on and were not sent.
#[must_use]
pub const fn point_text_has_no_lines() -> &'static str {
    "The alignment and line spacing set for new text were not used: a single line placed by a \
     click has no width to align within and no lines to space. Drag a box with Add text to use \
     them."
}

/// The disclosure owed when a **clicked** text draft turns out to be
/// multi-line.
#[must_use]
pub const fn point_text_became_a_block() -> &'static str {
    "Your text has more than one line, so it was placed as a block: it starts where you clicked \
     and wraps at the right-hand edge of the sheet. Drag a box with Add text to choose your own \
     width."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The multi-run note says what pdfcer WILL DO, not what it refuses.**
    #[test]
    fn the_multi_run_note_says_what_happens_rather_than_refusing() {
        let s = shares_the_line_note();
        assert!(
            s.contains("stay exactly where they are"),
            "the note must say what happens to the pieces the operator did NOT edit — that is \
             the whole of what they cannot see: {s:?}"
        );
        assert!(
            s.contains("overlap"),
            "and it must name the cost, because a longer replacement growing into the next cell \
             is the one thing this decision can produce that the operator would call a bug: {s:?}"
        );
        // …and it does not use the word the engine uses, which names nothing
        // the operator can see on their page.
        assert!(!s.contains("run"), "'run' is a PDF term, not an operator's");
    }

    /// **Sharing the line PINS**, and that is the property the whole fix
    /// rests on.
    #[test]
    fn sharing_the_line_pins_the_neighbours() {
        assert!(Reason::SharesTheLine.pins_the_tail());
        let s = pinned_tail_disclosure(Reason::SharesTheLine);
        assert!(s.contains("several separate pieces"), "{s:?}");
    }

    /// **Each pinning reason gets its own explanation.**
    #[test]
    fn each_pinning_reason_explains_itself_differently() {
        let rotated = pinned_tail_disclosure(Reason::Rotated);
        let right = pinned_tail_disclosure(Reason::Flush(BlockAlignment::Right));
        let centre = pinned_tail_disclosure(Reason::Flush(BlockAlignment::Center));
        assert!(rotated.contains("rotated"));
        assert!(right.contains("right-aligned"));
        assert!(centre.contains("centred"));
        assert_ne!(rotated, right);
        assert_ne!(right, centre);
    }

    /// **The point-text disclosure says where the width came from.**
    #[test]
    fn the_point_text_disclosure_names_the_edge_it_wraps_at() {
        let s = point_text_became_a_block();
        assert!(s.contains("edge of the sheet"), "{s:?}");
        assert!(
            s.contains("Drag a box"),
            "and it offers the gesture that puts the width back in the operator's hands: {s:?}"
        );
    }

    /// **The disclosure warns about the cost it exists to disclose.** Without
    /// the overlap sentence this would be a note about an internal choice
    /// rather than a warning the operator can act on.
    #[test]
    fn the_disclosure_names_the_cost_and_not_just_the_choice() {
        let s = pinned_tail_disclosure(Reason::Flush(BlockAlignment::Right));
        assert!(s.contains("overlap"), "the cost of a pin is an overlap");
        assert!(
            s.contains("before saving"),
            "and there is a moment to check"
        );
    }
}
