//! `fixtures/annots-align.pdf`'s markups and link, selecting several of them on
//! the canvas, and hovering one with a measure tool armed.

use crate::checks::CheckContext;
use crate::checks::dimdrive::{Fixture, click_on};
use crate::checks::multiselect::{after, shift_click, step};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;

/// One 400 by 300 pt page carrying a square, a circle, a link and a locked square.
pub const FIXTURE: Fixture = Fixture {
    file: "annots-align.pdf",
    method: "Rebuild it with `python fixtures/annots-align.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 400.0,
        height_pt: 300.0,
    },
};

/// Each annotation: the substring that finds it in a saved copy, a point on its
/// ink (a hollow shape is picked by its outline, off the grips),
/// and its top edge in the fixture.
pub const SQUARE: (&str, (f64, f64), f64) = ("/NM (SQ)", (41.0, 210.0), 240.0); // ui-text-exempt: a PDF key
pub const CIRCLE: (&str, (f64, f64), f64) = ("/NM (CI)", (149.5, 213.4), 220.0); // ui-text-exempt: a PDF key
pub const LINK: (&str, (f64, f64), f64) = ("/NM (LK)", (270.0, 170.0), 180.0); // ui-text-exempt: a PDF key
/// The locked square: its key, a point on it and its top edge.
pub const LOCKED: (&str, (f64, f64), f64) = ("/NM (LO)", (21.0, 28.0), 50.0); // ui-text-exempt: a PDF key
const TOGGLED: &str = "annot-toggled"; // ui-text-exempt: a trace event name
/// The measure tool's hover report.
pub const HOVER: &str = "measure-hover"; // ui-text-exempt: a trace event name

/// Select the square by a click, then the circle, the link and the locked
/// square by Shift-click, so the locked one is the primary.
pub fn select_four(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    select_members(ctx, session, pointer, &[CIRCLE, LINK, LOCKED])
}

/// Select the square by a click, then each of `others` by Shift-click; the
/// last one is the primary.
pub fn select_members(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
    others: &[(&str, (f64, f64), f64)],
) -> Result<Option<String>> {
    click_on(ctx, session, pointer, &FIXTURE, 0, SQUARE.1)?;
    session.settle(20);
    for (n, &(key, at, _)) in others.iter().enumerate() {
        let mark = session.trace()?.mark();
        shift_click(ctx, session, pointer, &FIXTURE, at)?;
        let toggled = step!(after(
            session,
            TOGGLED,
            mark,
            &format!("`{key}` was Shift-clicked")
        ));
        let now = (n + 2).to_string();
        if toggled.get("after") != Some(now.as_str()) {
            return Ok(Some(format!(
                "Shift-clicking `{key}` traced `{}`: after={now} was wanted.",
                toggled.raw
            )));
        }
    }
    Ok(None)
}

/// Hover `at` (page points) on `fixture`'s page and answer the
/// `measure-hover` line it caused.
pub fn hover(
    ctx: &CheckContext,
    fixture: &Fixture,
    session: &Session,
    pointer: &ScriptedPointer,
    at: (f64, f64),
    what: &str,
) -> Result<std::result::Result<crate::trace::TraceLine, String>> {
    let mapping =
        CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, fixture.page, 0)?;
    let point = mapping.doc_to_window(DocPoint::new(0, at.0, at.1))?;
    let mark = session.trace()?.mark();
    pointer.hover(session, point)?;
    session.settle(12);
    after(session, HOVER, mark, what)
}
