//! The File tab and its Save a copy command as the ribbon declares them, and a
//! tab click any `Click` driver can make.

use crate::checks::driving::{TAB_EVENT, declared, declared_names, list, shell_trace};
use crate::error::{Error, Result};
use crate::input::Click;
use crate::launch::Session;

/// The mode the tab click's failure names.
const MODE: &str = "review";

/// The tab carrying Save a copy. Shown in every mode.
pub const FILE_TAB: (&str, &str) = ("ribbon.tab.file", "file");

/// Save a copy, on the File tab.
pub const SAVE: (&str, &str) = ("ribbon.item.file.save_copy", "file.save_copy");

/// Click a ribbon tab and confirm the shell reported it: a click that produced
/// no new tab line is an error naming the likely cause, never a pass.
pub fn click_tab(
    session: &Session,
    driver: &impl Click,
    ui_rect: &str,
    (region, id): (&str, &str),
) -> Result<()> {
    let trace = session.trace()?;
    let rect = declared(&trace, ui_rect, region).ok_or_else(|| {
        Error::new(format!(
            "the application declared no `{region}` region in `{MODE}`. Either this build does \
             not show that tab in this mode, or the tab strip is too narrow and it has moved into \
             the overflow menu — which this check cannot open, because a menu's contents are not \
             published as regions. Tabs declared: {}.",
            list(&declared_names(&trace, ui_rect, "ribbon.tab."))
        ))
    })?;
    let before = shell_trace(session)?
        .events(TAB_EVENT)
        .filter(|l| l.get("tab") == Some(id))
        .count();
    driver.click_rect(session, rect)?;
    session.settle(14);
    if shell_trace(session)?
        .events(TAB_EVENT)
        .filter(|l| l.get("tab") == Some(id))
        .count()
        <= before
    {
        return Err(Error::new(format!(
            "the click on `{region}` produced no new `{TAB_EVENT} tab={id}` line. The mode click \
             DID land, so pointer input works and this is not the input channel; the likely cause \
             is that the tab moved between the frame that declared its rect and the frame that \
             received the click."
        )));
    }
    Ok(())
}
