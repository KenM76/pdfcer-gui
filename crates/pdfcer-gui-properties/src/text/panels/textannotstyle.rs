//! # `text::panels::textannotstyle` — this crate's part of it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/panels/textannotstyle.md`.

pub use pdfcer_gui_base::text::panels::textannotstyle::*;

/// The sentence under the sticky-note and stamp style rows.
#[must_use]
pub const fn markup_text_annot_note() -> &'static str {
    "A note or stamp always has a colour, so it can be changed but not taken away again."
}

/// What the icon chooser shows for a note whose `/Name` pdfcer does not model.
#[must_use]
pub const fn markup_icon_foreign() -> &'static str {
    "Not one of these"
}

/// **The file's own icon name, shown as the entry it is** — for a `/Name`
/// §12.5.6.4 permits and pdfcer does not model.
#[must_use]
pub fn markup_icon_foreign_named(name: &str) -> String {
    format!("\"{name}\"")
}

/// **The note under a foreign icon** — and it says something different
/// from what it said yesterday.
#[must_use]
pub const fn markup_icon_foreign_note() -> &'static str {
    "This note uses an icon pdfcer does not draw. The name is kept exactly as it is in the file \
     — including when you change the colour — but pdfcer draws its own sticky-note symbol for \
     it, so it will not look the way it does in the program that made it."
}

/// The label on the stamp's label-size control.
#[must_use]
pub const fn stamp_text_size_label() -> &'static str {
    "Text size"
}

/// The label on the chooser for what happens when the resized label no longer
/// fits the stamp's box.
#[must_use]
pub const fn stamp_fit_label() -> &'static str {
    "If it does not fit"
}

/// `StampFit::GrowToText`, for the chooser.
#[must_use]
pub const fn stamp_fit_grow() -> &'static str {
    "Make the stamp wider"
}

/// `StampFit::ShrinkToBox`, for the chooser.
#[must_use]
pub const fn stamp_fit_shrink() -> &'static str {
    "Shrink the words to fit"
}

/// `StampFit::ClipToBox`, for the chooser.
#[must_use]
pub const fn stamp_fit_clip() -> &'static str {
    "Cut the words off at the edge"
}

/// **One policy, as the chooser lists it** — the dispatcher the two surfaces
/// share.
#[must_use]
pub const fn stamp_fit_option(fit: pdfcer_forms::annot_author::StampFit) -> &'static str {
    use pdfcer_forms::annot_author::StampFit;
    match fit {
        StampFit::GrowToText => stamp_fit_grow(),
        StampFit::ShrinkToBox => stamp_fit_shrink(),
        StampFit::ClipToBox => stamp_fit_clip(),
        _ => stamp_fit_unknown(),
    }
}

/// A fit policy this build has no words for. See [`stamp_fit_option`].
#[must_use]
pub const fn stamp_fit_unknown() -> &'static str {
    "A fit rule this build does not know"
}

/// ⚠ **Shown when the stamp's `/DA` is present and unreadable** —
/// `StampSizeSource::DaUnreadable`.
#[must_use]
pub const fn stamp_size_da_unreadable() -> &'static str {
    "This stamp declares a text size that pdfcer cannot read, so the size shown was measured \
     from the stamp's own picture instead. Setting a size here will replace what the file \
     declares."
}

/// The colour row's label on a text box, where `/C` is the border.
#[must_use]
pub const fn text_box_border_colour_label() -> &'static str {
    "Border colour"
}

/// The border width row on a text box.
#[must_use]
pub const fn text_box_border_width_label() -> &'static str {
    "Border width"
}

/// The background row on a text box.
#[must_use]
pub const fn text_box_fill_label() -> &'static str {
    "Background"
}

/// Beside the background swatch when the box has none.
#[must_use]
pub const fn text_box_fill_none() -> &'static str {
    "none (see-through)"
}

/// The text colour row on a text box.
#[must_use]
pub const fn text_box_text_colour_label() -> &'static str {
    "Text colour"
}

/// The font row on a text box.
#[must_use]
pub const fn text_box_font_label() -> &'static str {
    "Font"
}

/// The text size row on a text box.
#[must_use]
pub const fn text_box_size_label() -> &'static str {
    "Text size"
}

/// The sentence under the text box rows.
#[must_use]
pub const fn text_box_note() -> &'static str {
    "Each change redraws the box with pdfcer's own text layout, keeping its wrapping."
}

/// The stamp's words row.
#[must_use]
pub const fn stamp_label_label() -> &'static str {
    "Words"
}

/// The button that returns a stamp to its default words.
#[must_use]
pub const fn stamp_label_reset() -> &'static str {
    "Default words"
}

/// Hover on [`stamp_label_reset`].
#[must_use]
pub const fn stamp_label_reset_hover() -> &'static str {
    "Show the words that go with this stamp's kind (Draft, Approved, …) instead of custom ones."
}

/// The colour row on a caret, attachment, sound or screen mark.
#[must_use]
pub const fn marker_colour_label() -> &'static str {
    "Icon colour"
}

/// The refused restyle a text box whose look another program drew.
#[must_use]
pub const fn redraw_offer_text_box_foreign() -> &'static str {
    "This box was left unchanged: another program drew its current look, and pdfcer cannot \
     redraw that look faithfully. Redrawing it as plain text replaces the look with pdfcer's \
     own and wraps the words inside the box."
}

/// The refused restyle of a text box holding rich (formatted) text.
#[must_use]
pub const fn redraw_offer_text_box_rich() -> &'static str {
    "This box was left unchanged: its words carry formatting (rich text) that pdfcer cannot \
     redraw. Redrawing it as plain text keeps the words and drops their formatting."
}

/// The refused recolour of a marker whose icon another program drew.
#[must_use]
pub const fn redraw_offer_marker_foreign() -> &'static str {
    "This mark was left unchanged: another program drew its icon. Redrawing replaces that icon \
     with pdfcer's own in the new colour."
}

/// The button that retries a refused text box restyle as plain text.
#[must_use]
pub const fn redraw_as_plain_button() -> &'static str {
    "Redraw as plain text"
}

/// The button that retries a refused marker recolour with pdfcer's icon.
#[must_use]
pub const fn redraw_marker_button() -> &'static str {
    "Redraw with pdfcer's icon"
}
