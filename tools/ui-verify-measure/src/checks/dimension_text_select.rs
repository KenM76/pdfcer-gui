//! `clicking_a_dimensions_text_selects_it` — a click on a ce dimension's value
//! text, away from its lines, selects the dimension.
//!
//! Design and rationale: `docs/modules/ui-verify-measure/checks/dimension_text_select.md`.

use super::dimdrive::{SELECTED, click_page, run, select_by_line, selected_after, ui_rect_event};
use crate::checks::driving::declared_in;
use crate::checks::{Check, CheckContext};
use crate::coords::WindowPoint;
use crate::error::{Error, Result};
use crate::geom::{LRect, Pt};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

/// The selected linear ce dimension's text, window bounds.
const LABEL: &str = "canvas.dimension-label"; // ui-text-exempt: trace region name
/// Blank paper, to clear the selection.
const BLANK: (f64, f64) = (30.0, 280.0);
/// How far inside the text's far edge the click lands, logical points.
const INSET: f32 = 2.0;

/// A click on a ce dimension's text selects it.
pub struct ClickingADimensionsTextSelectsIt;

impl Check for ClickingADimensionsTextSelectsIt {
    fn name(&self) -> &'static str {
        "clicking_a_dimensions_text_selects_it"
    }

    fn defect(&self) -> &'static str {
        "a click on a ce dimension's value text selects nothing: only its lines claim a click"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        run(self, ctx, "mode.review", "dim-text-select", drive)
    }
}

fn drive(
    ctx: &CheckContext,
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let line_y = select_by_line(ctx, session, pointer)?;
    let Some((label, _)) = declared_in(&session.trace()?, ui_rect_event(ctx)?, LABEL) else {
        return Err(Error::new(format!(
            "the selected ce dimension published no `{LABEL}` region. Trace: {}.",
            session.trace_path().display()
        )));
    };
    click_page(ctx, session, pointer, BLANK)?;
    // The text's edge farthest from the line, so a hit cannot be the line's.
    let centre = WindowPoint::centre_of(label);
    let y = if centre.y() < line_y {
        label.min.y + INSET
    } else {
        label.max.y - INSET
    };
    let at = WindowPoint::centre_of(LRect {
        min: Pt::new(centre.x(), y),
        max: Pt::new(centre.x(), y),
    });
    report.note(format!(
        "text {label:?}, line at y={line_y:.1}, clicking ({:.1}, {y:.1})",
        centre.x()
    ));
    let mark = session.trace()?.mark();
    pointer.click(session, at)?;
    session.settle(20);
    Ok(match selected_after(session, mark)? {
        Some(line) => {
            report.note(format!("`{line}`"));
            None
        }
        None => Some(format!(
            "a click on the ce dimension's text, {:.1} pt from its line, selected nothing \
             (no `{SELECTED} kind=CeDimension`). Trace: {}.",
            (y - line_y).abs(),
            session.trace_path().display()
        )),
    })
}
