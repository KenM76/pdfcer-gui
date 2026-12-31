//! # `actions::strokestyle` — line width, dash and opacity of page objects
//!
//! `Action::SetObjectStrokeStyle` states width
//! and dash in **points**. The style goes to `EditSession::set_object_stroke_style`
//! with `StrokeUnits::Page`, so the engine divides by each path's own stroke
//! scale and one call is one undo step. Leaves of a placed drawing (`leaves`)
//! go through the `_in_form` twin, which takes the units the same way.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/actions/strokestyle.md`.

use pdfcer_edit_error::EditError;
use pdfcer_vector::outcome::PaintRefusalReason;
use pdfcer_vector::{StrokeStyle, StrokeUnits};

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_properties::text::strokestyle as t;

use super::Host;

/// Apply `style` (width and dash in points) to `objects` on `page`: page
/// objects, or `PageObjects::leaves` indices when `leaves`.
pub fn apply(
    host: Host,
    doc: &mut OpenDoc,
    page: usize,
    objects: &[usize],
    leaves: bool,
    style: &StrokeStyle,
) {
    let style = in_points(style);
    host.edit
        .run(doc, "set-object-stroke-style", page, objects.len(), |s| {
            let (outcome, reach) = if leaves {
                let o = s
                    .objects_mut()
                    .set_object_stroke_style_in_form(page, objects, &style)?;
                (o.paint, o.reach.map(|r| r.disclosures).unwrap_or_default())
            } else {
                (
                    s.objects_mut()
                        .set_object_stroke_style(page, objects, &style)?,
                    Vec::new(),
                )
            };
            let unchanged = outcome
                .refused
                .iter()
                .filter(|r| r.reason == PaintRefusalReason::Unchanged)
                .count();
            let (changed, refused) = (outcome.changed.len(), outcome.refused.len() - unchanged);
            let mut notes = Vec::new();
            if changed > 0 || refused > 0 || unchanged == 0 {
                notes.push(if refused == 0 {
                    t::restyled(changed)
                } else {
                    t::restyled_partly(changed, refused)
                });
            }
            if unchanged > 0 {
                notes.push(t::already_styled(unchanged));
            }
            notes.extend(outcome.disclosures);
            notes.extend(reach);
            pdfcer_gui_base::diag::trace(|| {
                let width = style
                    .width
                    .map_or_else(|| "-".to_owned(), |w| format!("{w:.3}"));
                let units = if style.units == StrokeUnits::Page {
                    "page" // ui-text-exempt: trace token
                } else {
                    "user" // ui-text-exempt: trace token
                };
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "stroke-style-calls calls=1 units={units} width_pt={width} changed={changed} \
                 refused={refused} unchanged={unchanged}"
                )
            });
            Ok::<_, EditError>(notes)
        });
}

/// `style` with its width and dash stated in page points.
fn in_points(style: &StrokeStyle) -> StrokeStyle {
    StrokeStyle {
        units: StrokeUnits::Page,
        ..style.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_vector::Dash;

    /// The values typed reach the engine unchanged, marked as points.
    #[test]
    fn the_style_is_sent_in_points_as_typed() {
        let style = StrokeStyle {
            width: Some(2.0),
            dash: Some(Dash::new(vec![3.0, 1.0], 0.5)),
            fill_alpha: Some(0.5),
            ..StrokeStyle::default()
        };
        let sent = in_points(&style);
        assert_eq!(sent.units, StrokeUnits::Page);
        assert_eq!(sent.width, Some(2.0));
        assert_eq!(sent.dash, Some(Dash::new(vec![3.0, 1.0], 0.5)));
        assert_eq!(sent.fill_alpha, Some(0.5));
    }
}
