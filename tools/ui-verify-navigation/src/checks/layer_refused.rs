//! `a_refused_layer_edit_says_why` — adding a layer to a document whose layer
//! settings cannot be changed without losing them writes nothing, and the
//! status bar says so.
//!
//! Design and rationale: `docs/modules/ui-verify-navigation/checks/layer_refused.md`.

use crate::checks::driving::{SHELL_DIAG_ENV, click_mode_segment, declared, repo_fixture};
use crate::checks::layer_authoring::{click, has_row, row};
use crate::checks::shared::open_from_tab;
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;

const FIXTURE: &str = "layer-config-stream.pdf";
const METHOD: &str = "Rebuild it with `python fixtures/layer-config-stream.PROVENANCE.py`.";
const OFFSCREEN: &str = "-4200,-4200,1400,900";
const PANEL_ITEM: &str = "ribbon.item.view.panel_layers";
const NEW_NAME: &str = "panel.layers.new.name";
const NEW: &str = "panel.layers.new";
const DECLINE: &str = "status-group:decline";
/// The layer the document has, and the one typed.
const HELD: &str = "Drawing";
const TYPED: &str = "Welds";

/// See the module documentation.
pub struct ARefusedLayerEditSaysWhy;

impl Check for ARefusedLayerEditSaysWhy {
    fn name(&self) -> &'static str {
        "a_refused_layer_edit_says_why"
    }

    fn defect(&self) -> &'static str {
        "adding a layer to a document whose layer settings cannot be changed safely damages them, \
         or does nothing without saying why"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
) -> Result<(Session, ScriptedPointer, &'static str)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;
    let mut spec = LaunchSpec::new(&exe, ctx.out("layer_refused.trace.txt"));
    spec.pdf = Some(repo_fixture(FIXTURE, METHOD)?);
    for (name, value) in [
        ctx.profile.diag_env,
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
    ] {
        spec.env.push((name.to_owned(), value.to_owned()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let driver = ScriptedPointer::attach(&mut spec, ctx.out("layer_refused.pointer.txt"))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(driver.path().to_path_buf());
    report.note(format!("launched as pid {}", session.pid()));
    session.settle(40);
    click_mode_segment(&session, &driver, ui_rect, "edit")?;
    session.settle(20);
    if declared(&session.trace()?, ui_rect, &row(HELD)).is_none() {
        open_from_tab(&session, &driver, ui_rect, "view", PANEL_ITEM)?;
        session.settle(24);
    }
    Ok((session, driver, ui_rect))
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, driver, ui_rect) = launch(ctx, report)?;
    if let Err(why) = click(&session, &driver, ui_rect, NEW_NAME, "no name field")? {
        return Ok(Some(why));
    }
    driver.type_text(&session, None, TYPED)?;
    session.settle(10);
    let mark = session.trace()?.mark();
    if let Err(why) = click(&session, &driver, ui_rect, NEW, "no New layer button")? {
        return Ok(Some(why));
    }
    session.settle(20);

    let trace = session.trace()?;
    if let Some(added) = trace.last_after("layer-added", mark) {
        return Ok(Some(format!(
            "a layer was written over the document's layer settings: `{}`.",
            added.raw
        )));
    }
    let Some(refused) = trace.last_after("layer-refused", mark) else {
        return Ok(Some(format!(
            "New layer was clicked and neither `layer-added` nor `layer-refused` followed. \
             Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("refused: `{}`", refused.raw));
    if refused.get("why") != Some("DataNotEditable") {
        return Ok(Some(format!(
            "the refusal is worded for another cause: `{}`.",
            refused.raw
        )));
    }
    if declared(&trace, ui_rect, DECLINE).is_none() {
        return Ok(Some(
            "the edit was refused and the status bar shows no refusal.".to_owned(),
        ));
    }
    Ok(has_row(&trace, ui_rect, TYPED)
        .then(|| format!("the edit was refused and the list shows a {TYPED:?} row.")))
}
