//! `fixtures/all-field-kinds.pdf`'s text, check-box and combo fields, and
//! selecting all three on the canvas.

use crate::checks::CheckContext;
use crate::checks::dimdrive::{Fixture, click_on};
use crate::checks::multiselect::{after, shift_click, step};
use crate::coords::PageGeometry;
use crate::error::Result;
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;

/// One page, 420 by 620 pt, carrying one form field of each kind.
pub const FIXTURE: Fixture = Fixture {
    file: "all-field-kinds.pdf",
    method: "Rebuild it with `python fixtures/all-field-kinds.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 420.0,
        height_pt: 620.0,
    },
};

/// Each field's key in a saved copy, a point on it and its top edge.
pub type Spot = (&'static str, (f64, f64), f64);
pub const TEXT: Spot = ("/T (TextOne)", (270.0, 531.0), 542.0); // ui-text-exempt: a PDF key
pub const CHECK: Spot = ("/T (CheckOne)", (178.0, 494.0), 502.0); // ui-text-exempt: a PDF key
pub const COMBO: Spot = ("/T (ComboOne)", (270.0, 423.0), 434.0); // ui-text-exempt: a PDF key
const TOGGLED: &str = "form-field-toggled"; // ui-text-exempt: a trace event name

/// Select TextOne by a click, then CheckOne and ComboOne by Shift-click.
pub fn select_three(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    click_on(ctx, session, pointer, &FIXTURE, 0, TEXT.1)?;
    session.settle(20);
    for (n, (key, at, _)) in [CHECK, COMBO].into_iter().enumerate() {
        let mark = session.trace()?.mark();
        shift_click(ctx, session, pointer, &FIXTURE, at)?;
        let toggled = step!(after(
            session,
            TOGGLED,
            mark,
            &format!("`{key}` was Shift-clicked")
        ));
        let before = (n + 1).to_string();
        if toggled.get("before") != Some(before.as_str()) {
            return Ok(Some(format!(
                "Shift-clicking `{key}` with {before} field(s) selected traced `{}`.",
                toggled.raw
            )));
        }
    }
    Ok(None)
}
