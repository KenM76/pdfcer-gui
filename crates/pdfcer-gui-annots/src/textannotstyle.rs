//! # `pdfcer_gui_annots::textannotstyle` — restyling a text-bearing
//! annotation, and recolouring or fading any annotation
//!
//! `set_text_annot_style` (a sticky note, a stamp, a text box),
//! `set_annot_opacity` (any annotation) and `set_marker_style` (a caret,
//! attachment, sound or screen mark), with the disclosures they owe. A refusal
//! that a redraw answers is kept on [`OpenDoc::redraw_offer`] for the
//! Properties panel to offer.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/textannotstyle.md`.

use pdfcer_core::edit::{MarkerStyle, OpacityAppearance, OpacityNotDrawn};
use pdfcer_edit_error::EditError;
use pdfcer_forms::annot_author::restyle::{StyleEdit, TextAnnotStyle};
use pdfcer_forms::annot_author::{Color, StampLabelFit};
use pdfcer_gui_base::redrawoffer::{RedrawOffer, Refused};
use pdfcer_model::object::ObjId;

use crate::host::{AnnotDoc, vector_edit};
use crate::text::panels::textannotstyle as ts;

/// **Restyle a text-bearing annotation.** `EditSession::set_text_annot_style`.
pub fn set_text_annot_style(doc: &mut AnnotDoc<'_>, id: ObjId, style: &TextAnnotStyle) {
    let mut refused: Option<EditError> = None;
    vector_edit(doc, "set-text-annot-style", 0, 1, |session| {
        session
            .annotations_mut()
            .set_text_annot_style(id, style)
            .inspect_err(|e| refused = Some(e.clone()))
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "set-text-annot-style-applied id={} subtype={} icon={} colour={} \
                         size={} fit={} was_foreign={} ap={:?} opacity={} frame={} text={} \
                         label={} rich_dropped={} redraw={}",
                        id.num,
                        change.subtype,
                        change.icon_written,
                        change.color_written,
                        change.font_size_written,
                        change
                            .stamp_label_fit
                            .as_ref()
                            .map_or("none", StampLabelFit::token),
                        u8::from(change.appearance_was_foreign),
                        change.appearance,
                        change.opacity_written,
                        change.frame_written,
                        change.text_style_written,
                        change.label_written,
                        change.rich_text_dropped.len(),
                        style.redraw_as_plain,
                    )
                });
                disclosures(&change)
            })
    });
    settle_offer(doc, id, refused, || {
        Refused::TextStyle(Box::new(style.clone()))
    });
}

/// What a text-annotation restyle owes the operator off-canvas: a fit the
/// engine chose for a stamp's words, a look that was not pdfcer's and was
/// replaced, rich-text formatting dropped by a plain redraw, and keys kept that
/// the new appearance does not draw.
fn disclosures(change: &pdfcer_vector::annot_review::TextAnnotStyleChange) -> Vec<String> {
    let mut out = Vec::new();
    // `is_inference()` is the engine's own test: a label drawn at the size
    // asked for decided nothing and is not reported back.
    if let Some(fit) = change.stamp_label_fit.as_ref()
        && fit.is_inference()
    {
        out.push(match fit {
            StampLabelFit::LabelShrunk { size, requested } => {
                ts::stamp_label_shrunk(*size, *requested)
            }
            StampLabelFit::LabelClipped { hidden_chars, .. } => {
                ts::stamp_label_clipped(*hidden_chars)
            }
            StampLabelFit::BoxGrown { width, .. } => ts::stamp_label_box_grown(*width),
            _ => ts::stamp_label_fit_unknown().to_owned(),
        });
    }
    if change.appearance_was_foreign {
        out.push(ts::appearance_replaced().to_owned());
    }
    if !change.rich_text_dropped.is_empty() {
        out.push(ts::rich_text_dropped(&change.rich_text_dropped));
    }
    if !change.keys_not_drawn.is_empty() {
        out.push(ts::keys_not_drawn(&change.keys_not_drawn));
    }
    out
}

/// **Set or remove an annotation's opacity.** `EditSession::set_annot_opacity`,
/// which takes any subtype and redraws its appearance at the new `/CA`; when
/// it leaves the appearance as it is (`OpacityAppearance::NotDrawn`) the
/// mark does not change on any page, and the operator is told so.
pub fn set_annot_opacity(doc: &mut AnnotDoc<'_>, id: ObjId, opacity: StyleEdit<f64>) {
    vector_edit(doc, "set-annot-opacity", 0, 1, |session| {
        session
            .annotations_mut()
            .set_annot_opacity(id, opacity)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "set-annot-opacity-applied id={} previous={} current={} clamped={} appearance={}",
                        id.num,
                        change
                            .previous
                            .map_or_else(|| "none".to_owned(), |a| a.to_string()),
                        change
                            .current
                            .map_or_else(|| "none".to_owned(), |a| a.to_string()),
                        change.clamped,
                        appearance_token(change.appearance)
                    )
                });
                opacity_notes(change.appearance)
            })
    });
}

/// The trace token for where an opacity change shows.
fn appearance_token(a: OpacityAppearance) -> &'static str {
    match a {
        OpacityAppearance::NoAppearance => "none",
        OpacityAppearance::Drawn => "drawn",
        OpacityAppearance::NotDrawn(OpacityNotDrawn::AppearanceStates) => "not-drawn-states",
        OpacityAppearance::NotDrawn(_) => "not-drawn-own-transparency",
        _ => "other",
    }
}

/// The disclosure for an opacity change the appearance does not draw.
fn opacity_notes(a: OpacityAppearance) -> Vec<String> {
    match a {
        OpacityAppearance::NotDrawn(why) => vec![crate::text::markup::opacity_not_drawn(
            why == OpacityNotDrawn::AppearanceStates,
        )],
        _ => Vec::new(),
    }
}

/// **Recolour a marker's icon.** `EditSession::set_marker_style`.
pub fn set_marker_colour(doc: &mut AnnotDoc<'_>, id: ObjId, color: Color, redraw_as_plain: bool) {
    let mut refused: Option<EditError> = None;
    let mut style = MarkerStyle::new(color);
    style.redraw_as_plain = redraw_as_plain;
    vector_edit(doc, "set-marker-colour", 0, 1, |session| {
        session
            .annotations_mut()
            .set_marker_style(id, &style)
            .inspect_err(|e| refused = Some(e.clone()))
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "set-marker-colour-applied id={} subtype={} was_foreign={} redraw={}",
                        id.num,
                        change.subtype,
                        u8::from(change.appearance_was_foreign),
                        redraw_as_plain
                    )
                });
                if change.appearance_was_foreign {
                    vec![ts::appearance_replaced().to_owned()]
                } else {
                    Vec::new()
                }
            })
    });
    settle_offer(doc, id, refused, || Refused::Marker(color));
}

/// Keep a refusal a redraw answers as the annotation's offer; drop the
/// annotation's offer once a restyle of it succeeds.
fn settle_offer(
    doc: &mut AnnotDoc<'_>,
    id: ObjId,
    refused: Option<EditError>,
    asked: impl FnOnce() -> Refused,
) {
    match refused {
        Some(e) => {
            if let Some(offer) = RedrawOffer::of(&e, id, asked()) {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!("redraw-offer id={} why={}", id.num, offer.why.token())
                });
                doc.redraw_offer = Some(offer);
            }
        }
        None => {
            if doc.redraw_offer.as_ref().is_some_and(|o| o.id == id) {
                doc.redraw_offer = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only an appearance left undrawn is disclosed, and each cause has its
    /// own sentence and trace token.
    #[test]
    fn an_opacity_the_appearance_does_not_draw_is_disclosed() {
        assert!(opacity_notes(OpacityAppearance::Drawn).is_empty());
        assert!(opacity_notes(OpacityAppearance::NoAppearance).is_empty());
        let states = opacity_notes(OpacityAppearance::NotDrawn(
            OpacityNotDrawn::AppearanceStates,
        ));
        let own = opacity_notes(OpacityAppearance::NotDrawn(
            OpacityNotDrawn::OwnTransparency,
        ));
        assert_eq!(states.len(), 1);
        assert_eq!(own.len(), 1);
        assert_ne!(states, own);
        assert!(states[0].contains("set of states"), "{states:?}");
        assert_eq!(appearance_token(OpacityAppearance::Drawn), "drawn");
        assert_eq!(
            appearance_token(OpacityAppearance::NotDrawn(
                OpacityNotDrawn::OwnTransparency
            )),
            "not-drawn-own-transparency"
        );
    }
}
