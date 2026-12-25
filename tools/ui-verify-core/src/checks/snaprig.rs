//! A window on `fixtures/blank-overhang.pdf`, off the desktop behind a scripted
//! pointer, with clicks on declared regions.

use crate::checks::driving::{SHELL_DIAG_ENV, declared, declared_names, list};
use crate::checks::{CheckContext, CheckReport};
use crate::coords::{PageGeometry, WindowPoint};
use crate::error::{Error, Result};
use crate::geom::LRect;
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

/// Off the desktop, so no OS input can reach it and none of his is taken.
const OFFSCREEN: &str = "-4200,-4200,1400,900";

/// The launched window and the pointer that drives it.
pub struct Rig {
    pub session: Session,
    pub pointer: ScriptedPointer,
    pub ui_rect: &'static str,
}

impl Rig {
    pub fn region(&self, name: &str) -> Result<LRect> {
        let trace = self.session.trace()?;
        declared(&trace, self.ui_rect, name).ok_or_else(|| {
            let prefix = name.rsplit_once('.').map_or(name, |(head, _)| head);
            Error::new(format!(
                "no `{name}` region. Declared under `{prefix}`: {}.",
                list(&declared_names(&trace, self.ui_rect, prefix))
            ))
        })
    }

    pub fn click(&self, region: &str) -> Result<()> {
        let rect = self.region(region)?;
        self.pointer
            .click(&self.session, WindowPoint::centre_of(rect))?;
        self.session.settle(15);
        Ok(())
    }

    /// Click `item`, opening each collapsed group under `groups` until it shows.
    pub fn click_item(&self, item: &str, groups: &str) -> Result<()> {
        if declared(&self.session.trace()?, self.ui_rect, item).is_none() {
            let collapsed: Vec<String> =
                declared_names(&self.session.trace()?, self.ui_rect, groups)
                    .into_iter()
                    .filter(|n| n.ends_with(".collapsed"))
                    .collect();
            for group in collapsed {
                self.click(&group)?;
                if declared(&self.session.trace()?, self.ui_rect, item).is_some() {
                    break;
                }
            }
        }
        self.click(item)
    }
}

/// Launch on the fixture off the desktop; `stem` names the artifacts.
pub fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
) -> Result<(Rig, PageGeometry)> {
    launch_with(ctx, report, stem, &[])
}

/// [`launch`], with `env` added to the app's environment.
pub fn launch_with(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
    env: &[(String, String)],
) -> Result<(Rig, PageGeometry)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))?;
    let pdf = crate::fixture::workspace_root()
        .join("fixtures")
        .join("blank-overhang.pdf");
    let page = crate::fixture::page_geometry(&pdf)
        .ok_or_else(|| Error::new(format!("cannot read a page size from {}.", pdf.display())))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.env
        .push((viewport_env.to_owned(), OFFSCREEN.to_owned()));
    spec.env.extend_from_slice(env);
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out(&format!("{stem}.pointer.txt")))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(45);
    Ok((
        Rig {
            session,
            pointer,
            ui_rect,
        },
        page,
    ))
}
