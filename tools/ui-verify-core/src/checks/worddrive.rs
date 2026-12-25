//! Launching on a copy of a fixture with a tool armed, off the desktop,
//! behind a scripted pointer, and the caret, click and region verbs the
//! text-edit checks drive that session with.

use crate::checks::driving::{SHELL_DIAG_ENV, declared, declared_in, declared_names, list};
use crate::checks::{CheckContext, CheckReport};
use crate::coords::{CanvasMapping, DocPoint, WindowPoint};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};

const OFFSCREEN: &str = "-4200,-4200,1400,900";
const INVOKE: &str = "mode.edit,edit.text";
const FIXTURE: &str = "paragraph.pdf";
/// Inside `drawing`, the second word of the first line.
pub const IN_WORD: (f64, f64) = (112.0, 703.0);
const CARET: &str = "text-edit-caret"; // ui-text-exempt: a trace event name, never displayed

/// The launched program, its pointer, and the page mapping.
pub struct Driven {
    pub session: Session,
    pub pointer: ScriptedPointer,
    mapping: CanvasMapping,
    pub ui_rect: &'static str,
}

/// Launch on a copy of `paragraph.pdf` with the Text tool armed in Edit, off
/// the desktop, with a scripted pointer.
pub fn launch(ctx: &CheckContext, report: &mut CheckReport, stem: &str) -> Result<Driven> {
    launch_on(ctx, report, stem, FIXTURE).map(|(driven, _)| driven)
}

/// [`launch`] on a copy of `fixtures/<fixture>`; also answers the copy's path.
pub fn launch_on(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
    fixture: &str,
) -> Result<(Driven, std::path::PathBuf)> {
    launch_invoking(ctx, report, stem, fixture, INVOKE)
}

/// [`launch_on`], running the commands `invoke` names (comma-separated ids)
/// at startup instead of arming the Text tool.
pub fn launch_invoking(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
    fixture: &str,
    invoke: &str,
) -> Result<(Driven, std::path::PathBuf)> {
    launch_with_env(ctx, report, (stem, fixture), invoke, &[])
}

/// [`launch_invoking`] with `env` added to the program's environment.
pub fn launch_with_env(
    ctx: &CheckContext,
    report: &mut CheckReport,
    (stem, fixture): (&str, &str),
    invoke: &str,
    env: &[(&str, &str)],
) -> Result<(Driven, std::path::PathBuf)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))?;
    let source = crate::fixture::workspace_root()
        .join("fixtures")
        .join(fixture);
    let doc = ctx.out(&format!("{stem}.pdf"));
    std::fs::copy(&source, &doc).map_err(|e| Error::new(format!("copying {fixture}: {e}")))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(doc.clone());
    for (k, v) in [
        ctx.profile.diag_env,
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
        ("PDFCER_DIAG_INVOKE", invoke),
    ]
    .iter()
    .chain(env)
    {
        spec.env.push(((*k).to_owned(), (*v).to_owned()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out(&format!("{stem}.pointer.txt")))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(45);
    let page = crate::fixture::page_geometry(&doc)
        .ok_or_else(|| Error::new(format!("could not read a page size from {fixture}.")))?;
    let mapping = CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, page, 0)?;
    let driven = Driven {
        session,
        pointer,
        mapping,
        ui_rect,
    };
    Ok((driven, doc))
}

impl Driven {
    /// Click at a page point and require a caret.
    pub fn caret_at(&self, at: (f64, f64)) -> Result<std::result::Result<(), String>> {
        let before = self.session.trace()?.events(CARET).count();
        self.pointer.click(
            &self.session,
            self.mapping.doc_to_window(DocPoint::new(0, at.0, at.1))?,
        )?;
        self.session.settle(20);
        if self.session.trace()?.events(CARET).count() == before {
            return Ok(Err(format!(
                "a click at ({}, {}) on the paragraph opened no caret: no new `{CARET}` line. \
                 Trace: {}.",
                at.0,
                at.1,
                self.session.trace_path().display()
            )));
        }
        Ok(Ok(()))
    }

    /// Click at a page point on page 0.
    pub fn click_page(&self, at: (f64, f64)) -> Result<()> {
        self.pointer.click(
            &self.session,
            self.mapping.doc_to_window(DocPoint::new(0, at.0, at.1))?,
        )?;
        self.session.settle(20);
        Ok(())
    }

    /// Whether the last frame declared `region`.
    pub fn declares(&self, region: &str) -> Result<bool> {
        Ok(declared(&self.session.trace()?, self.ui_rect, region).is_some())
    }

    /// Click a declared region.
    pub fn click(&self, region: &str) -> Result<()> {
        let trace = self.session.trace()?;
        let (rect, viewport) = declared_in(&trace, self.ui_rect, region).ok_or_else(|| {
            let prefix = region.rsplit_once('.').map_or(region, |(head, _)| head);
            Error::new(format!(
                "no `{region}` region. Declared under `{prefix}`: {}.",
                list(&declared_names(&trace, self.ui_rect, prefix))
            ))
        })?;
        self.pointer.click_in(
            &self.session,
            viewport.as_deref(),
            WindowPoint::centre_of(rect),
        )?;
        self.session.settle(15);
        Ok(())
    }

    pub fn path(&self) -> String {
        self.session.trace_path().display().to_string()
    }
}
