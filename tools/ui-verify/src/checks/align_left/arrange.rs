//! The Align check's Grid and Ring phases: from the three boxes where they
//! started, **Grid** lays them in its default row of three as one move;
//! **Ring** on the selected ellipse does nothing, since no box is one; and
//! Ring by the numbers with the turn ticked turns and places all three as
//! one transform.
//!
//! Every expected number is worked by hand from the fixture's boxes and
//! `docs/cleanroom/align/SPEC.md` §7 and §8.

use crate::checks::driving::declared;
use crate::error::Result;
use crate::input::Driver;
use crate::launch::Session;
use crate::report::CheckReport;
use crate::sys::vk;

const PANEL: &str = "align.panel";
const GRID_SECTION: &str = "section.grid";
const RING_SECTION: &str = "section.ring";
const GRID_ARRANGE: &str = "gr-apply";
const RING_ARRANGE: &str = "ri-apply";
const ON_ELLIPSE: &str = "ring.ellipse";
const BY_NUMBERS: &str = "ring.numbers";
const FOLLOW: &str = "ring.follow";
const MOVED_EVENT: &str = "move-each-applied"; // ui-text-exempt: a trace event name, never displayed
const TRANSFORMED_EVENT: &str = "transform-each-applied"; // ui-text-exempt: a trace event name, never displayed

/// Grid, defaults (three columns, centred in cells, 12 pt gaps), in PDF
/// points. Canvas boxes (y down, sheet 792 tall): 0 = x 100–160, y 152–192;
/// 1 = x 250–330, y 242–292; 2 = x 180–220, y 372–442. Reading order 0, 1,
/// 2; columns 60, 80 and 40 wide, the row 70 tall; origin (100, 152).
/// Box 0 → (100, 167); box 1 → (172, 162); box 2 → (264, 152).
const EXPECTED_GRID: &str = "0:0.0,-15.0;1:-78.0,80.0;2:84.0,220.0";

/// Ring, defaults (radius 150 about the page centre, a full turn from the
/// top), centres, turning: box 1 takes 30° below the right, canvas
/// (435.904, 471), turned 120° clockwise on screen. In page space that is
/// rotate(−120°) carrying its centre (290, 525) to (435.904, 321).
const EXPECTED_BOX1: [f64; 6] = [-0.5, -0.866_025, 0.866_025, -0.5, 126.24, 834.647];

/// Scroll the panel until `wanted` is on screen: down, then back up.
pub(super) fn reach(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    wanted: &str,
) -> Result<Option<crate::geom::LRect>> {
    const NOTCHES: usize = 16;
    for step in 0..3 * NOTCHES {
        let trace = session.trace()?;
        if let Some(rect) = declared(&trace, ui_rect, wanted) {
            return Ok(Some(rect));
        }
        let Some(panel) = declared(&trace, ui_rect, PANEL) else {
            return Ok(None);
        };
        let notch = if step < NOTCHES { -1 } else { 1 };
        driver.scroll_at(session.frame()?.declared_center(panel), notch)?;
        session.settle(12);
    }
    Ok(None)
}

/// Click `wanted`, scrolling to it first.
pub(super) fn press(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    wanted: &str,
) -> Result<bool> {
    let Some(rect) = reach(session, driver, ui_rect, wanted)? else {
        return Ok(false);
    };
    driver.click_at(session.frame()?.declared_center(rect))?;
    session.settle(24);
    Ok(true)
}

/// Press each of `wanted` in turn; the first that is missing, if any.
fn press_all(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    wanted: &[&'static str],
) -> Result<Option<String>> {
    for &region in wanted {
        if !press(session, driver, ui_rect, region)? {
            return Ok(Some(format!(
                "★ THE PANEL PUBLISHED NO `{region}`. Trace: {}.",
                session.trace_path().display()
            )));
        }
    }
    Ok(None)
}

/// Run the phases. The boxes must be at their fixture positions, selected
/// 0, 1, 2.
pub(super) fn drive(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<Option<String>> {
    if let Some(fail) = grid(session, driver, ui_rect, report)? {
        return Ok(Some(fail));
    }
    driver.press_chord(&[vk::CONTROL], vk::Z)?;
    session.settle(24);
    ring(session, driver, ui_rect, report)
}

/// Grid's default row of three.
fn grid(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<Option<String>> {
    let mark = session.trace()?.mark();
    let buttons = [GRID_SECTION, GRID_ARRANGE];
    if let Some(fail) = press_all(session, driver, ui_rect, &buttons)? {
        return Ok(Some(fail));
    }
    let trace = session.trace()?;
    let Some(applied) = trace.last_after(MOVED_EVENT, mark) else {
        return Ok(Some(format!(
            "★ `{GRID_ARRANGE}` was clicked and no `{MOVED_EVENT}` followed. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("★ `{}`", applied.raw));
    let asked = applied.get("moves").unwrap_or("");
    if applied.get("gesture") != Some("grid") || asked != EXPECTED_GRID {
        return Ok(Some(format!(
            "★★ GRID MOVED `moves={asked}`, expected `{EXPECTED_GRID}` — one row, 12 pt gaps, \
             each box centred in its cell. `{}`",
            applied.raw
        )));
    }
    report.note("★★ Grid laid the three boxes in a row");
    Ok(None)
}

/// Ring: nothing on an ellipse that is not selected, then the turning ring.
fn ring(
    session: &Session,
    driver: &Driver,
    ui_rect: &str,
    report: &mut CheckReport,
) -> Result<Option<String>> {
    let mark = session.trace()?.mark();
    let refused = [RING_SECTION, ON_ELLIPSE, RING_ARRANGE];
    if let Some(fail) = press_all(session, driver, ui_rect, &refused)? {
        return Ok(Some(fail));
    }
    let trace = session.trace()?;
    if trace.last_after(MOVED_EVENT, mark).is_some()
        || trace.last_after(TRANSFORMED_EVENT, mark).is_some()
    {
        return Ok(Some(
            "★★ RING ARRANGED ON THE SELECTED ELLIPSE WITH ONLY BOXES SELECTED.".to_owned(),
        ));
    }
    report.note("★ Ring with no ellipse selected does nothing");
    let mark = trace.mark();
    let turning = [BY_NUMBERS, FOLLOW, RING_ARRANGE];
    if let Some(fail) = press_all(session, driver, ui_rect, &turning)? {
        return Ok(Some(fail));
    }
    let trace = session.trace()?;
    let Some(applied) = trace.last_after(TRANSFORMED_EVENT, mark) else {
        return Ok(Some(format!(
            "★ A turning ring wrote no `{TRANSFORMED_EVENT}`: it moved without turning, or \
             planned nothing. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("★ `{}`", applied.raw));
    let counts = (applied.get_usize("transformed"), applied.get_usize("of"));
    if counts != (Some(3), Some(3)) {
        return Ok(Some(format!(
            "★★ RING TRANSFORMED {counts:?}, not 3 of 3. `{}`",
            applied.raw
        )));
    }
    let matrix = matrix_of_box1(applied.get("m").unwrap_or(""));
    let close = matrix.len() == EXPECTED_BOX1.len()
        && matrix
            .iter()
            .zip(EXPECTED_BOX1)
            .all(|(got, want)| (got - want).abs() < 0.05);
    if !close {
        return Ok(Some(format!(
            "★★ BOX 1's MATRIX IS {matrix:?}, expected {EXPECTED_BOX1:?} — a third of a turn \
             clockwise on screen. A sign error in the canvas-to-page conjugation turns it the \
             wrong way. `{}`",
            applied.raw
        )));
    }
    report.note("★★ Ring turned and placed all three as one transform");
    Ok(None)
}

/// Box 1's numbers in a `0:a,b,…;1:a,b,…` list.
fn matrix_of_box1(list: &str) -> Vec<f64> {
    list.split(';')
        .find_map(|item| item.strip_prefix("1:"))
        .map(|nums| nums.split(',').filter_map(|v| v.parse().ok()).collect())
        .unwrap_or_default()
}
