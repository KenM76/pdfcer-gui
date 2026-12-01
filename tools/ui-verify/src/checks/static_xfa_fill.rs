//! `a_static_xfa_fill_writes_both_copies` — on a static XFA hybrid, a value
//! filled on the canvas reaches the form's XFA copy too, and a field the XFA
//! copy lacks is said on the status bar.
//!
//! Driven off the desktop on `fixtures/static-xfa.pdf`. `Name` is bound in the
//! XFA template; its fill must trace `xfa=written`. `Other` has no template
//! field; its fill must trace `xfa=no-field` and draw the status bar's
//! fill-disclosure group. A build that dropped the engine's report traces
//! `xfa=n/a` for both, which is how this check fails.

use crate::checks::driving::{SHELL_DIAG_ENV, click_mode_segment};
use crate::checks::scripteddrive::offscreen;
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint, PageGeometry};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;
use crate::trace::Trace;

const FIXTURE: &str = "static-xfa.pdf";
const MODE: &str = "read";
const BOX_LINE: &str = "form-box";
const FOCUS_LINE: &str = "form-focus";
const FILL_LINE: &str = "form-fill-text";
const BAR_REGION: &str = "status-group:fill-disclosure";
const ENTER: &str = "Enter"; // ui-text-exempt: a key name, never displayed
const TYPED: &str = "Ada";

/// See the module documentation.
pub struct AStaticXfaFillWritesBothCopies;

impl Check for AStaticXfaFillWritesBothCopies {
    fn name(&self) -> &'static str {
        "a_static_xfa_fill_writes_both_copies"
    }

    fn defect(&self) -> &'static str {
        "filling a field on a static XFA form changes only the page's copy of the value, so \
         Acrobat, which reads the XFA copy, still shows the old one, and nothing says so"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        match drive(ctx, &mut report) {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

/// The page and canvas-space centre of the `form-box` line naming `field`.
fn box_of(trace: &Trace, field: &str) -> Option<(usize, (f64, f64))> {
    trace.events(BOX_LINE).find_map(|l| {
        if !l.get("field")?.contains(field) {
            return None;
        }
        let page: usize = l.get("page")?.parse().ok()?;
        let (min, size) = l.get("rect")?.split_once(")+(")?;
        let (x, y) = min.trim_start_matches('(').split_once(',')?;
        let (w, h) = size.trim_end_matches(')').split_once(',')?;
        let x: f64 = x.trim().parse().ok()?;
        let y: f64 = y.trim().parse().ok()?;
        let w: f64 = w.trim().parse().ok()?;
        let h: f64 = h.trim().parse().ok()?;
        Some((page, (x + w / 2.0, y + h / 2.0)))
    })
}

fn launch(ctx: &CheckContext, report: &mut CheckReport) -> Result<Driven> {
    let exe = ctx.resolve_exe().ok_or_else(|| {
        Error::new(format!(
            "no binary to drive. Pass --exe, or build the profile's default at {}.",
            ctx.profile.default_exe
        ))
    })?;
    let pdf = crate::fixture::workspace_root()
        .join("fixtures")
        .join(FIXTURE);
    if !pdf.is_file() {
        return Err(Error::new(format!(
            "the fixture is not at {}. Rebuild it with `python fixtures/static-xfa.PROVENANCE.py`.",
            pdf.display()
        )));
    }
    report.note(format!(
        "--pdf is IGNORED: this check pins {}",
        pdf.display()
    ));
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        Error::new(format!(
            "the `{}` profile declares no ui-rect trace event.",
            ctx.profile.name
        ))
    })?;
    let page: PageGeometry = crate::fixture::page_geometry(&pdf)
        .ok_or_else(|| Error::new(format!("cannot read a page size from {}.", pdf.display())))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out("static_xfa_fill.trace.txt"));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = offscreen(ctx, &mut spec, "static_xfa_fill")?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!("launched as pid {}", session.pid()));
    session.settle(40);
    click_mode_segment(&session, &pointer, ui_rect, MODE)?;
    session.settle(20);
    Ok(Driven {
        session,
        pointer,
        page,
        ui_rect,
    })
}

fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let d = launch(ctx, report)?;
    let name = match d.fill(ctx, "Name")? {
        Ok(found) => found,
        Err(failure) => return Ok(Some(failure)),
    };
    report.note(format!("bound field: `{}`", name.raw));
    if name.xfa != "written" {
        return Ok(Some(format!(
            "★★★ `{}` must carry xfa=written: `Name` is bound in the XFA template, so the \
             engine writes its XFA copy in the same step.",
            name.raw
        )));
    }
    let other = match d.fill(ctx, "Other")? {
        Ok(found) => found,
        Err(failure) => return Ok(Some(failure)),
    };
    d.pointer.gone(&d.session)?;
    report.note(format!("unbound field: `{}`", other.raw));
    if other.xfa != "no-field" {
        return Ok(Some(format!(
            "★★★ `{}` must carry xfa=no-field: `Other` has no field in the XFA template.",
            other.raw
        )));
    }
    let trace = d.session.trace()?;
    let drawn = trace
        .events(d.ui_rect)
        .any(|l| l.lineno > other.mark && l.get("name") == Some(BAR_REGION));
    if !drawn {
        return Ok(Some(format!(
            "★★★ the XFA copy of `Other` was not written and the status bar said nothing: no \
             `{BAR_REGION}` region after the fill. Trace: {}.",
            d.session.trace_path().display()
        )));
    }
    Ok(None)
}

/// One fill's trace line, its `xfa=` token, and the mark before its Enter.
struct Fill {
    raw: String,
    xfa: String,
    mark: usize,
}

/// A launched session on the fixture, in Read mode.
struct Driven {
    session: Session,
    pointer: ScriptedPointer,
    page: PageGeometry,
    ui_rect: &'static str,
}

impl Driven {
    /// Click `field`, replace its value with [`TYPED`] and press Enter. The
    /// inner `Err` is a check failure; the outer one a harness error.
    fn fill(&self, ctx: &CheckContext, field: &str) -> Result<std::result::Result<Fill, String>> {
        let (session, pointer) = (&self.session, &self.pointer);
        let trace = session.trace()?;
        let Some((box_page, (cx, cy))) = box_of(&trace, field) else {
            return Ok(Err(format!(
                "no `{BOX_LINE}` line names {field:?}: the canvas drew no fillable box for it. \
                 Trace: {}.",
                session.trace_path().display()
            )));
        };
        let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, self.page, box_page)?;
        let point = mapping.doc_to_window(DocPoint::new(box_page, cx, self.page.height_pt - cy))?;
        let focus_mark = trace.mark();
        pointer.click(session, point)?;
        session.settle(25);
        if session
            .trace()?
            .last_after(FOCUS_LINE, focus_mark)
            .is_none()
        {
            return Err(Error::new(format!(
                "clicking {field:?} placed no caret: no `{FOCUS_LINE}` line. `tab_navigation` \
                 owns canvas focus. Trace: {}.",
                session.trace_path().display()
            )));
        }
        pointer.key(session, None, "A", Some("ctrl"))?;
        pointer.type_text(session, None, TYPED)?;
        session.settle(20);
        let mark = session.trace()?.mark();
        pointer.key(session, None, ENTER, None)?;
        session.settle(30);
        let trace = session.trace()?;
        let Some(line) = trace.last_after(FILL_LINE, mark) else {
            return Ok(Err(format!(
                "typing into {field:?} and pressing Enter traced no `{FILL_LINE}` line. Trace: {}.",
                session.trace_path().display()
            )));
        };
        Ok(Ok(Fill {
            raw: line.raw.clone(),
            xfa: line.get("xfa").unwrap_or("absent").to_owned(),
            mark,
        }))
    }
}
