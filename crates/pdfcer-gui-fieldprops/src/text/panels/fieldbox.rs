//! # `text::panels::fieldbox` — the rows for one box of a form field: its place,
//! border, colours, mark, caption, visibility and quarter turns.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-fieldprops/text/panels/fieldbox.md`.

pub use pdfcer_gui_base::text::panels::formfield::*;

/// The heading over the widget-scoped properties.
#[must_use]
pub const fn widget_heading() -> &'static str {
    "This box"
}

/// Shown only when the field is drawn in more than one place.
#[must_use]
pub fn widget_scope_note(boxes: usize) -> String {
    format!(
        "This field is drawn in {boxes} places. What follows changes only the one you clicked; \
         the properties above change all {boxes}."
    )
}

/// Lower-left x of the box.
#[must_use]
pub const fn label_widget_x() -> &'static str {
    "X"
}

/// Lower-left y of the box.
#[must_use]
pub const fn label_widget_y() -> &'static str {
    "Y"
}

/// Width of the box.
#[must_use]
pub const fn label_widget_w() -> &'static str {
    "Width"
}

/// Height of the box.
#[must_use]
pub const fn label_widget_h() -> &'static str {
    "Height"
}

/// The button that commits the four numbers.
#[must_use]
pub const fn widget_apply() -> &'static str {
    "Apply"
}

/// It says **which of two acts** is about to happen, before the press.
#[must_use]
pub fn widget_apply_hover(resizes: bool) -> &'static str {
    if resizes {
        "Resizes the box. What is drawn inside it is redrawn to fit, which for a stamp or a \
         signature may not be possible."
    } else {
        "Moves the box. What is drawn inside it moves with it, unchanged."
    }
}

/// Why Apply is greyed.
#[must_use]
pub const fn widget_apply_disabled() -> &'static str {
    "Change one of the four numbers above first."
}

/// `/MK` `/CA`.
#[must_use]
pub const fn label_caption() -> &'static str {
    "Caption"
}

/// The hint names the push-button case, because that is the one where a
/// caption is not decoration: a push button has no value at all (§12.7.4.2.2),
/// so the caption is the only thing telling anyone reading the field list what
/// the button does.
#[must_use]
pub const fn label_caption_hint() -> &'static str {
    "The words on a button"
}

/// Names the two kinds whose background is not a plain rectangle, because
/// those are the two where an operator picking a colour would otherwise be
/// surprised by the shape of what appears.
#[must_use]
pub const fn label_background_hover() -> &'static str {
    "What is painted behind this box. A radio button's background is a disc rather than a \
     rectangle, and a push button's is the grey plate it sits on. Changing it redraws the box."
}

/// Says where the *thickness* comes from, because this row and the Border
/// width row above are two keys in two different dictionaries and an operator
/// who set a colour and saw no outline would otherwise have no way to learn
/// that the width is zero.
#[must_use]
pub const fn label_border_colour_hover() -> &'static str {
    "The ink the outline is drawn in — and the ink a check box's tick and a radio button's dot \
     are drawn in, because a box carries no separate colour for its mark. How thick the outline \
     is comes from Border width above, not from here."
}

/// The popup note over a `/BC` the file is silent about.
#[must_use]
pub const fn border_colour_unstated_note() -> &'static str {
    "This file says nothing about a border colour, so the outline and any mark are drawn in black."
}

/// The popup note over a `/BC` that states the empty array.
#[must_use]
pub const fn border_colour_no_colour_note() -> &'static str {
    "This box states no border colour, and pdfcer still draws the outline and any mark in black: \
     a box with no border says so through a border width of 0, not through this. Picking a colour \
     below replaces it."
}

/// The four geometry numbers, committed together by Apply.
#[must_use]
pub const fn touched_box() -> &'static str {
    "the box"
}

/// The border style combo.
#[must_use]
pub const fn touched_border() -> &'static str {
    "the border"
}

/// The dash picker.
#[must_use]
pub const fn touched_dash() -> &'static str {
    "the dash"
}

/// The dash row's label.
#[must_use]
pub const fn label_dash() -> &'static str {
    "Dash"
}

/// What the dash picker changes.
#[must_use]
pub const fn dash_hover() -> &'static str {
    "The pattern a dashed border is drawn with."
}

/// The border width spinner.
#[must_use]
pub const fn touched_border_width() -> &'static str {
    "the border width"
}

/// What an edit of a check box's mark touched, for the status line.
#[must_use]
pub const fn touched_mark() -> &'static str {
    "the mark"
}

/// A check box's mark when another program chose a symbol pdfcer has no
/// name for.
#[must_use]
pub fn mark_unnamed() -> String {
    "Another program's symbol".to_owned()
}

/// The caption field.
#[must_use]
pub const fn touched_caption() -> &'static str {
    "the caption"
}

/// The visibility combo.
#[must_use]
pub const fn touched_visibility() -> &'static str {
    "where the box is shown"
}

/// The `/BG` swatch.
#[must_use]
pub const fn touched_background() -> &'static str {
    "the background colour"
}

/// The `/BC` swatch. Named the way its label is, for the reason
/// [`label_border_colour`] gives.
#[must_use]
pub const fn touched_border_colour() -> &'static str {
    "the border and mark colour"
}

/// `/BS` — the border style.
#[must_use]
pub const fn label_border() -> &'static str {
    "Border"
}

/// Shown when `Widget::border` is `None` — *the file says nothing about a
/// border.*
#[must_use]
pub const fn border_unstated() -> &'static str {
    "—  (this file says nothing about a border)"
}

/// The border combo's entry that takes the frame away: `/BS /W 0`.
#[must_use]
pub const fn border_none() -> &'static str {
    "No border"
}

/// Its tip. `keeps_mark` for a check box or radio button, whose mark is drawn
/// in the border colour.
#[must_use]
pub const fn border_none_hover(keeps_mark: bool) -> &'static str {
    if keeps_mark {
        "Draw no frame around this box. The border colour stays, because it is the colour of \
         the check mark or dot. A box another program drew is redrawn in pdfcer's style."
    } else {
        "Draw no frame around this box: the border width becomes 0 and the border colour is \
         taken out."
    }
}

/// The border width field.
#[must_use]
pub const fn label_border_width() -> &'static str {
    "Border width"
}

/// It states what **zero** means, because Table 166 makes zero a value —
/// *no border* — rather than an absence, and a spinner showing 0 cannot say
/// which it is on its own.
#[must_use]
pub const fn label_border_width_hover() -> &'static str {
    "How thick the border is drawn, in points. Zero means the file asks for no border at all, \
     which is different from the file saying nothing about one."
}

/// `/F` — where the widget is visible.
#[must_use]
pub const fn label_visibility() -> &'static str {
    "Shown"
}

/// One visibility, in the operator's words.
#[must_use]
pub fn visibility_label(visibility: pdfcer_annot::style::Visibility) -> &'static str {
    use pdfcer_annot::style::Visibility;
    match visibility {
        Visibility::VisibleAndPrints => "On screen and on paper",
        Visibility::ScreenOnly => "On screen only",
        Visibility::PrintOnly => "On paper only",
        Visibility::Hidden => "Nowhere — hidden",
        // Exhaustive, for [`border_style_label`]'s reason: `Visibility` is
        // the four combinations pdfcer can SET, and a fifth would be a decision
        // this file must be forced to make rather than allowed to paper over.
    }
}

/// Shown when `Widget::visibility` is `None` — *the file's flags are ones
/// pdfcer cannot set.*
#[must_use]
pub fn visibility_unmappable(flags: u32) -> String {
    format!(
        "This box uses display flags pdfcer cannot set (0x{flags:04X}), so they are left alone."
    )
}

/// **The box's current rotation**, and the fact that `None` is not zero.
#[must_use]
pub fn widget_rotation_label(rotation: Option<i64>) -> String {
    match rotation {
        None => "Turned: not set in this file (which draws the same as 0\u{00b0}).".to_owned(),
        Some(0) => "Turned: 0\u{00b0}.".to_owned(),
        Some(d) => format!("Turned: {d}\u{00b0} anticlockwise."),
    }
}

/// Turn the box a quarter turn to the LEFT.
#[must_use]
pub const fn widget_rotate_left() -> &'static str {
    "Turn left"
}

/// Turn the box a quarter turn to the right.
#[must_use]
pub const fn widget_rotate_right() -> &'static str {
    "Turn right"
}

/// What turning does and does not affect.
#[must_use]
pub const fn widget_rotation_hint() -> &'static str {
    "Turns what is drawn inside the box. The box itself stays where it is."
}
