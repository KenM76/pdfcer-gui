//! The Forms panel as the shell declares it: the mode and ribbon item that
//! reach it, its Tab-order section, the engine's demo form, and a drag that
//! makes the pane taller.

use crate::checks::driving::{declared, declared_names};
use crate::checks::scripteddrive;
use crate::coords::WindowPoint;
use crate::error::Result;
use crate::geom::LRect;
use crate::input::scripted::ScriptedPointer;
use crate::input::{Click, Driver};
use crate::launch::Session;

/// The mode the Forms panel is reachable from.
pub const MODE: &str = "edit";
/// The ribbon item that opens the Forms panel, and the tab it lives on.
pub const PANEL_ITEM: &str = "ribbon.item.view.panel_forms";
/// The collapsing header for the Tab-order section, which ships **closed**.
pub const HEADER: &str = "forms.tab_order.header";
/// The Forms panel's dock body — an on-screen-by-construction scroll target.
pub const PANEL_BODY: &str = "dock.body.view.panel_forms";

/// A pointer that can also drag between two logical rectangles: the press at
/// `from`'s centre, the release at the fractional point `(fx, fy)` of `to`.
pub trait PaneDrag: Click {
    /// Drag from `from`'s centre to `to` at `(fx, fy)` of its extent.
    fn drag_rects(&self, session: &Session, from: LRect, to: (LRect, f32, f32)) -> Result<()>;
}

impl PaneDrag for Driver {
    fn drag_rects(&self, session: &Session, from: LRect, to: (LRect, f32, f32)) -> Result<()> {
        let frame = session.frame()?;
        self.drag(
            frame.declared_center(from),
            frame.declared_at(to.0, to.1, to.2),
        )
    }
}

impl PaneDrag for ScriptedPointer {
    fn drag_rects(&self, session: &Session, from: LRect, to: (LRect, f32, f32)) -> Result<()> {
        let end = scripteddrive::at_fraction(to.0, to.1, to.2);
        self.drag(session, WindowPoint::centre_of(from), end, 12)
            .map(|_| ())
    }
}

/// Drag the dock splitter above the Forms pane upward, so the panel has room.
pub fn enlarge_forms_pane(session: &Session, driver: &impl PaneDrag, ui_rect: &str) -> Result<()> {
    let trace = session.trace()?;
    let Some(body) = declared(&trace, ui_rect, PANEL_BODY) else {
        return Ok(());
    };
    // The nearest splitter whose bottom edge is at or above the panel's top.
    let Some(split) = declared_names(&trace, ui_rect, "dock.")
        .into_iter()
        .filter(|n| n.contains(".split.row."))
        .filter_map(|n| declared(&trace, ui_rect, &n))
        .filter(|r| r.max.y <= body.min.y + 1.0)
        .max_by(|a, b| a.max.y.total_cmp(&b.max.y))
    else {
        return Ok(());
    };
    // The dock the panel lives in, so the target is expressed against the
    // layout rather than as a fixed pixel offset that a different display would
    // put somewhere else.
    let Some(dock) = declared_names(&trace, ui_rect, "dock.")
        .into_iter()
        .filter(|n| n.matches('.').count() == 1)
        .filter_map(|n| declared(&trace, ui_rect, &n))
        .find(|d| d.min.x <= body.min.x + 1.0 && d.max.x + 1.0 >= body.max.x)
    else {
        return Ok(());
    };
    // From the splitter's centre to a quarter of the way down the dock: above every splitter, inside the
    // topmost pane, and far enough that the drag comfortably clears egui's
    // click/drag threshold.
    driver.drag_rects(session, split, (dock, 0.5, 0.25))?;
    session.settle(20);
    Ok(())
}

/// The fixture, relative to the engine repository's synthetic corpus.
pub const FIXTURE: &str = "forms/demo-form.pdf";

/// Resolve [`FIXTURE`] under the engine repository.
///
/// Read-only, as everything under `D:\Dev\pdfcer` is until fold-in day. The
/// harness opens it, drags in the shell's own window, and never saves.
pub fn form_fixture() -> Option<std::path::PathBuf> {
    let path = std::path::Path::new("D:/Dev/pdfcer/fixtures/synthetic").join(FIXTURE);
    path.is_file().then_some(path)
}

/// Expand the Tab-order collapsing header, which ships closed.
pub fn open_tab_order(session: &Session, driver: &impl Click, ui_rect: &str) -> Result<()> {
    let trace = session.trace()?;
    if let Some(header) = declared(&trace, ui_rect, HEADER) {
        driver.click_rect(session, header)?;
        session.settle(20);
    }
    Ok(())
}
