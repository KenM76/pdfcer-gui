//! # `text::markup` — this crate's eight tooltips for the Markup ▸ Style group, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/markup.md`.

pub use pdfcer_gui_properties::text::markup::*;

/// Hover text for the ink swatch.
#[must_use]
pub const fn pen_colour_tooltip() -> &'static str {
    "The colour of the next shape, arrow, line or freehand mark you draw. \
     Marks already on the page keep the colour they were drawn in."
}

/// Hover text for the highlighter swatch.
#[must_use]
pub const fn highlighter_colour_tooltip() -> &'static str {
    "The colour of the next highlight band. Kept separate from the pen above, \
     so choosing a pen colour does not change your highlighter."
}

/// Hover text for the width control.
#[must_use]
pub const fn pen_width_tooltip() -> &'static str {
    "How thick the next mark's line is, in points — the same unit the document \
     itself uses. A drawing's own linework is often a quarter point, so 2 sits \
     clearly above it without covering it."
}

/// Hover text for the freehand detail control.
#[must_use]
pub const fn pen_detail_tooltip() -> &'static str {
    "How closely the next freehand line follows your hand. 100% keeps every point the mouse \
     reported; lower values straighten wobble into fewer, longer segments, never straying \
     outside the line's own thickness. 50% is the standard setting. Other shapes are \
     unaffected."
}

/// The label in front of the freehand detail value.
#[must_use]
pub const fn detail_prefix() -> &'static str {
    "Detail "
}

/// Hover text for the arrowhead chooser.
#[must_use]
pub const fn pen_ends_tooltip() -> &'static str {
    "Arrowheads on the next freehand line or polyline. A freehand line with arrowheads is saved as a polyline, because a freehand ink mark cannot carry them. Change a drawn line's arrowheads from the Format tab."
}

/// Hover text for the opacity control.
#[must_use]
pub const fn pen_opacity_tooltip() -> &'static str {
    "How much of the drawing shows through the next mark. Below 100% the mark \
     is see-through, which is what lets a cloud or a box sit over a dimension \
     without hiding it. Even the faintest mark is still selectable and still \
     listed in the Comments panel."
}

/// Said after an opacity change the annotation's stored picture does not
/// draw: the value is saved, but a reader following the standard, pdfcer
/// included, still shows the mark at its old opacity.
/// `states` is true when the picture is a set of states, false when it
/// already fades itself.
#[must_use]
pub fn opacity_not_drawn(states: bool) -> String {
    let why = if states {
        "its picture is a set of states pdfcer does not redraw"
    } else {
        "its picture already sets its own transparency"
    };
    format!("The opacity is saved, but the mark still shows as before: {why}.")
}

/// The draw-on-the-page switch's label.
#[must_use]
pub const fn pen_on_page_label() -> &'static str {
    "On page"
}

/// Hover text for the draw-on-the-page switch.
#[must_use]
pub const fn pen_on_page_tooltip() -> &'static str {
    "On: the next shape, line, freehand mark or highlight is drawn into the \
     page itself, like the drawing's own lines. It is not a comment, is not \
     listed in the Comments panel, and is moved or deleted with the object \
     tool. Off: it is a comment. Text boxes, sticky notes and stamps are always \
     comments."
}

/// The heading over the palette grid.
#[must_use]
pub const fn palette_heading() -> &'static str {
    "Acrobat's markup colours"
}

/// Hover text for the More-colours button.
#[must_use]
pub const fn more_colours_tooltip() -> &'static str {
    "Open the full colour picker to choose a colour that is not in the grid. \
     Anything you pick there is used exactly as chosen."
}

mod edits;
pub use edits::{
    appearance_distorted, changed_some_of, deleted_collateral, deleted_kept_locked,
    left_out_of_group, note_removed, note_replaced, stroke_width_unchanged,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tooltip says the setting applies to the NEXT mark.
    #[test]
    fn every_style_tooltip_says_it_applies_to_the_next_mark() {
        for tip in [
            pen_colour_tooltip(),
            highlighter_colour_tooltip(),
            pen_width_tooltip(),
        ] {
            assert!(
                tip.contains("next"),
                "a Style tooltip no longer says it applies to the next mark: {tip:?}"
            );
        }
    }

    /// **The palette heading names Adobe, and the white cell warns.**
    #[test]
    fn the_palette_says_where_its_colours_came_from() {
        assert!(
            palette_heading().contains("Acrobat"),
            "the heading must name the program these values were measured from: {:?}",
            palette_heading()
        );
        assert!(
            colour_white().to_lowercase().contains("invisible"),
            "the white cell must warn that it disappears on a white page: {:?}",
            colour_white()
        );
        assert!(
            more_colours().ends_with('…'),
            "the ellipsis is the convention for 'this opens something', and it is \
             the only cell in the popup that does: {:?}",
            more_colours()
        );
    }

    /// **The header's count of what this module holds is checked.**
    #[test]
    fn the_header_counts_what_this_module_actually_holds() {
        let header = include_str!("markup.rs");
        let first_line = header.lines().next().unwrap_or_default();
        let tooltips = [
            pen_colour_tooltip(),
            highlighter_colour_tooltip(),
            pen_width_tooltip(),
            pen_detail_tooltip(),
            pen_ends_tooltip(),
            pen_opacity_tooltip(),
            pen_on_page_tooltip(),
            more_colours_tooltip(),
        ];
        assert_eq!(tooltips.len(), 8);
        assert!(
            first_line.contains("eight tooltips"),
            "this module holds {} tooltips and its header says: {first_line:?}",
            tooltips.len()
        );
    }

    /// The two colour tooltips are different sentences about different pens.
    #[test]
    fn the_two_swatches_are_told_apart_by_their_words() {
        assert_ne!(pen_colour_tooltip(), highlighter_colour_tooltip());
        assert!(highlighter_colour_tooltip().contains("highlight"));
    }

    /// The width tooltip names the unit the box shows beside its value.
    #[test]
    fn the_width_carries_its_unit() {
        assert!(pen_width_tooltip().contains("points"));
    }
}
