//! # `text::panels::textannotstyle` — the words for restyling a mark that
//! carries WORDS
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/panels/textannotstyle.md`.

/// **The stamp's label was drawn smaller than asked for** —
/// `StampLabelFit::LabelShrunk`.
#[must_use]
pub fn stamp_label_shrunk(drawn: f64, requested: f64) -> String {
    format!(
        "The stamp's words were shrunk to {drawn:.0} pt to fit its box — you asked for \
         {requested:.0} pt."
    )
}

/// ⚠ **Characters the operator typed are not on the page** —
/// `StampLabelFit::LabelClipped`.
#[must_use]
pub fn stamp_label_clipped(hidden: usize) -> String {
    format!(
        "{hidden} character(s) of this stamp's words are cut off by its box — the words are \
         centred, so the loss is split between both ends."
    )
}

/// **The stamp's box was widened to hold the label** —
/// `StampLabelFit::BoxGrown`.
#[must_use]
pub fn stamp_label_box_grown(width: f64) -> String {
    format!("The stamp was widened to {width:.0} pt so its words fit.")
}

/// ⚠ **The stamp's words were fitted in a way this build has no words for** —
/// a `StampLabelFit` variant added to `pdfcer-core` after this build was
/// linked.
#[must_use]
pub const fn stamp_label_fit_unknown() -> &'static str {
    "pdfcer had to adjust this stamp's words to fit its box, in a way this version cannot \
     describe. Check the stamp."
}

/// After a restyle replaced a look pdfcer did not draw (a text box redrawn as
/// plain text, or a stamp whose picture was another program's).
#[must_use]
pub const fn appearance_replaced() -> &'static str {
    "The mark's previous look was not pdfcer's drawing; it was replaced with pdfcer's own."
}

/// After a rich-text box was redrawn as plain text.
#[must_use]
pub fn rich_text_dropped(keys: &[String]) -> String {
    format!(
        "The box's text formatting was removed ({}); its words are kept as plain text.",
        keys.join(", ")
    )
}

/// After a restyled box kept settings its new look does not draw; `keys` are
/// the engine's `TextAnnotStyleChange::keys_not_drawn`.
#[must_use]
pub fn keys_not_drawn(keys: &[String]) -> String {
    let parts: Vec<&str> = keys
        .iter()
        .map(|k| match k.as_str() {
            "LE" => "its callout's end shape",
            "CL" => "its callout line",
            "BE" => "its cloudy border, now drawn straight",
            other => other,
        })
        .collect();
    format!(
        "The box keeps {} in the file, but pdfcer's new look does not draw it. Other readers \
         may still show it.",
        parts.join(", ")
    )
}
