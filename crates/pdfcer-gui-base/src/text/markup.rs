//! # `text::markup` — the words the Markup ▸ Style group shows
//!
//! One tooltip, one suffix, **ten colour names** and the **five names a
//! line style goes by**, which is the whole operator-visible surface of
//! `canvas::markup::swatch` and of `canvas::markup::linestyle`. Most of the
//! controls are colour chips and numbers: none of those can carry a label
//! without doubling the width of a ribbon group, so **the tooltip is the only
//! place they say what they are** — which makes these strings load-bearing
//! rather than supplementary.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/markup.md`.

/// Hover text for the pen's line-style chooser.
#[must_use]
pub const fn pen_dash_tooltip() -> &'static str {
    "Whether the next shape, arrow, line or freehand mark is drawn with a solid \
     line or a dashed one. Highlights, underlines and strikeouts have no outline \
     to dash, so it does not change those."
}

// ---------------------------------------------------------------------------
// The line styles — the five things a border can be called
// ---------------------------------------------------------------------------
//
// FOUR ENTRIES AND A FIFTH STATE, and the fifth is not an entry.
//
// `canvas::markup::linestyle::LineStyle` has four variants and every one of
// them is offered. `DashReading::Foreign` is a fifth thing the closed chooser
// can say and is deliberately NOT in the list: it means *the file states a dash
// this shell does not offer*, and there is no press that produces it.
//
// THE NAMES ARE WHAT A DRAUGHTSMAN SAYS, NOT WHAT THE FILE STORES. Not
// "[8 3 1 3]", not "/S /D" — the run lengths are in `LineStyle::pattern` where a
// number is useful, and a combo entry reading `[8 3 1 3]` would make an operator
// open all four to find out which is which.

/// The chooser's first entry — no dash at all.
#[must_use]
pub const fn line_style_solid() -> &'static str {
    "Solid"
}

/// Table 166's own default dash, `[3]`.
#[must_use]
pub const fn line_style_dashed() -> &'static str {
    "Dashed"
}

/// `[8 4]`.
#[must_use]
pub const fn line_style_long_dash() -> &'static str {
    "Long dash"
}

/// `[8 3 1 3]`.
#[must_use]
pub const fn line_style_dash_dot() -> &'static str {
    "Dash-dot"
}

/// What the closed chooser says for a dash the file states and this shell does
/// not offer.
#[must_use]
pub const fn line_style_foreign() -> &'static str {
    "Dashed (the file's own pattern)"
}

/// The closed dash chooser over a selection whose members disagree.
#[must_use]
pub const fn line_style_mixed() -> &'static str {
    "Mixed"
}

// ---------------------------------------------------------------------------
// The palette grid — the name of each colour Acrobat marks up in
// ---------------------------------------------------------------------------
//
// THESE WORDS ARE THE ONLY LABEL A COLOUR CELL HAS.
//
// A cell in `canvas::markup::palette::ACROBAT` is a filled square about twelve
// points on a side. It cannot carry text, so the tooltip is the whole of its
// accessible name — the same argument this module's header makes about the two
// swatches, one size down and one step more acute, because there are ten of
// them and they differ only by hue.
//
// THEY ARE PLAIN COLOUR WORDS, NOT ACROBAT ROLES, AND THAT IS A DECISION.
//
// The tempting alternative was "Underline blue", "Sticky-note violet" — naming
// each cell after the Acrobat tool whose default it is. Rejected: one grid is
// offered from every swatch, so a cell reading "Underline blue" under the
// HIGHLIGHTER swatch would be describing a tool the operator is not using and
// a setting they are not making. The Acrobat role is recorded at each palette
// constant's own doc comment, where the reader who wants it is; the operator
// gets the word they would say out loud.
//
// NO HEX, NO RGB TRIPLE. A tooltip reading "Blue (#1373E8)" tells an operator
// choosing a pen colour nothing they can act on, and pushes the useful word off
// the front of a narrow tip. The numbers are in the code and in the palette
// module's table, which is where a number is useful.

/// The palette cell at `pdfcer_gui::canvas::markup::palette::MARKUP_RED`.
#[must_use]
pub const fn colour_red() -> &'static str {
    "Red"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::HIGHLIGHTER_ORANGE`.
#[must_use]
pub const fn colour_orange() -> &'static str {
    "Orange"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::CLASSIC_YELLOW`.
#[must_use]
pub const fn colour_yellow() -> &'static str {
    "Yellow"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::FREETEXT_GREEN`.
#[must_use]
pub const fn colour_green() -> &'static str {
    "Green"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::UNDERLINE_BLUE`.
#[must_use]
pub const fn colour_blue() -> &'static str {
    "Blue"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::NOTE_PURPLE`.
#[must_use]
pub const fn colour_violet() -> &'static str {
    "Violet"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::CARET_MAGENTA`.
#[must_use]
pub const fn colour_magenta() -> &'static str {
    "Magenta"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::STRIKEOUT_PINK`.
#[must_use]
pub const fn colour_pink() -> &'static str {
    "Pink"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::BLACK`.
#[must_use]
pub const fn colour_black() -> &'static str {
    "Black"
}

/// The palette cell at `pdfcer_gui::canvas::markup::palette::WHITE`.
#[must_use]
pub const fn colour_white() -> &'static str {
    "White — invisible on a white page"
}

/// The route out of the grid to the full colour picker.
#[must_use]
pub const fn more_colours() -> &'static str {
    "More colours…"
}

mod edits;

pub use edits::{
    AnnotDeleteRefusal, NodeEditRefusal, ShapeWord, annot_delete_locked, deleted_not_one_undo,
    ink_redrawn_straight, measure_stale, popup_left_behind, rich_text_dropped,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// **The ten palette names are ten different words.**
    #[test]
    fn every_palette_cell_has_its_own_word() {
        let names = [
            colour_red(),
            colour_orange(),
            colour_yellow(),
            colour_green(),
            colour_blue(),
            colour_violet(),
            colour_magenta(),
            colour_pink(),
            colour_black(),
            colour_white(),
        ];
        for (i, name) in names.iter().enumerate() {
            assert!(!name.trim().is_empty(), "cell {i} has no name at all");
            for (j, other) in names.iter().enumerate().skip(i + 1) {
                assert_ne!(name, other, "cells {i} and {j} are both named {name:?}");
            }
        }
    }

    /// **The five line-style names are distinct, and none of them is a
    /// pattern.**
    #[test]
    fn the_line_style_names_are_words_rather_than_arrays() {
        let names = [
            line_style_solid(),
            line_style_dashed(),
            line_style_long_dash(),
            line_style_dash_dot(),
            line_style_foreign(),
            line_style_mixed(),
        ];
        for name in names {
            assert!(!name.trim().is_empty());
            assert!(
                !name.chars().any(|c| c.is_ascii_digit()),
                "a line style is named for what it draws, not for its run lengths: {name:?}"
            );
        }
        let mut sorted = names.to_vec();
        let total = sorted.len();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), total, "two line styles share a name");
        assert!(
            line_style_foreign().contains("file"),
            "the foreign reading must name the FILE, or it reads as one of ours: {:?}",
            line_style_foreign()
        );
    }
}
