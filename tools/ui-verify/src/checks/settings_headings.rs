//! `settings_headings_legible` — the regression test for **D2**.
//!
//! Design and rationale: `docs/modules/ui-verify/checks/settings_headings.md`.

use crate::checks::legibility;
use crate::checks::{Check, CheckContext};
use crate::error::Result;
use crate::image::Image;
use crate::report::CheckReport;

/// See the module documentation.
pub struct SettingsHeadingsLegible;

/// The region set this check asks a profile for.
const SET: &str = "settings_headings";

/// The prefix the application publishes each collapsible heading's rect under.
const HEADING_PREFIX: &str = "settings.heading.";

/// How this check describes what it looked for, when it found nothing.
const CONVENTION: &str = "settings dialog heading regions (`settings.heading.<group>`)";

impl Check for SettingsHeadingsLegible {
    fn name(&self) -> &'static str {
        "settings_headings_legible"
    }

    fn defect(&self) -> &'static str {
        "D2 — the theme assigns widgets.active.fg_stroke a near-white but never \
         assigns widgets.active.bg_fill, so CollapsingHeader headings and dock tab \
         labels render near-white on light grey"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        let mut report = CheckReport::new(self.name(), self.defect());
        match assess(ctx, &mut report) {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }
}

fn assess(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    // Offline mode first: it needs no binary, so a run that has an image and
    // no application still produces a verdict. A PNG cannot declare its own
    // regions, so no trace is consulted — passed as an explicit `None` so the
    // SKIP reason cannot imply anything about a trace nobody read.
    if let Some(path) = &ctx.image {
        report.note(format!("asserting against the image {}", path.display()));
        let plan = legibility::resolve_set(ctx.profile, SET, Some(path), None)
            .map_err(crate::error::Error::new)?;
        let image = Image::load_png(path)?;
        return Ok(legibility::assess(
            &image,
            &plan,
            ctx.contrast_threshold,
            report,
        ));
    }

    //
    // The reason it skipped was correct when written and had gone stale twice
    // over: *"the new application has no Settings dialog at S2"* — it has had
    // one since 2026-08-17 — and *"neither known binary accepts a scripted way
    // in"*, which stopped being the blocker the moment the dialog landed with
    // a ribbon control that can be clicked.
    //
    // That is worth a sentence rather than a quiet deletion, because a SKIP
    // whose reason has expired is the most comfortable kind of untested code:
    // it reports honestly, it is not a failure, and nothing ever revisits it.
    // This one guarded **D2**, which is the defect that justified building the
    // harness — headings rendering at about 1.1:1 against a 3:1 floor.
    let exe = ctx.resolve_exe().ok_or_else(|| {
        crate::error::Error::new(format!(
            "no binary to drive and no --image to assert against. Pass --exe, or build the profile's default at {}, or point the check at a captured screenshot.",
            ctx.profile.default_exe
        ))
    })?;
    if !ctx.allow_input {
        return Err(crate::error::Error::new(
            "input is disabled (--no-input). This check has to click the Settings control open before there is a heading to measure. Reported as SKIPPED rather than passed: a check that did not run has learned nothing.",
        ));
    }
    let ui_rect = ctx.profile.vocab.ui_rect_event.ok_or_else(|| {
        crate::error::Error::new(format!(
            "the `{}` profile declares no ui-rect trace event, so the application cannot say where its headings are.",
            ctx.profile.name
        ))
    })?;

    let mut spec = crate::launch::LaunchSpec::new(&exe, ctx.out("settings_headings.trace.txt"));
    spec.pdf = ctx.pdf.clone();
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env.push((
        crate::checks::driving::SHELL_DIAG_ENV.0.to_owned(),
        crate::checks::driving::SHELL_DIAG_ENV.1.to_owned(),
    ));
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();

    let session = crate::launch::Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.note(format!(
        "launched {} as pid {}",
        exe.display(),
        session.pid()
    ));
    report.artifact(session.trace_path().to_path_buf());
    session.settle(40);

    let driver = crate::input::Driver::new(session.window());
    open_settings(&session, &driver, ui_rect, report)?;

    // The headings only exist once the dialog is up, so the plan is resolved
    // from the trace taken AFTER it opened — not from the launch trace, which
    // is the ordering mistake that would report "no headings declared" about a
    // dialog that had not been asked to appear yet.
    let trace = session.trace()?;
    let frame = crate::checks::driving::frame_of(&session, &trace, ui_rect, "dialog:settings")?;
    let png = ctx.out("settings_headings.png");
    let image = crate::capture::frame_to_png(&session, &frame, &png)?;
    report.artifact(png);

    // The regions this check is about: every `settings.heading.<key>` the
    // dialog declared. One per collapsible header, so each is measured against
    // ITS OWN background — D2 was a foreground/background pairing, and a
    // pairing only exists once something is drawn.
    let declared_regions = ctx.profile.vocab.declared_regions(&trace);
    // A REGION BELOW THE FOLD IS NOT A REGION THIS CHECK CAN MEASURE, and
    // leaving that out produced a confident 1.53:1 about a heading that renders
    // perfectly well.
    //
    // The application declares a heading it has laid out, and a `ScrollArea`
    // lays out what is past its bottom edge as readily as what is above it. The
    // rect is therefore honest and the pixels at it are not the heading: they
    // are whatever is under the window, sampled through a rectangle that has
    // been clamped to the capture's edge.
    //
    // **A measurement of the wrong surface is indistinguishable from a
    // measurement of a broken one.** That is the same sentence the capture
    // fix above carries, and this is its second instance in one afternoon: the
    // first was the wrong WINDOW, this is the wrong part of the right one.
    // Tested on the RAW rect, NOT through `logical_to_capture_pixels`, and
    // the first version of this filter made exactly that mistake and changed
    // nothing. That conversion **clamps to the client area** — which is right
    // for aiming a sampler and fatal for asking whether something is inside it,
    // because a rect past the bottom edge comes back sitting exactly ON the
    // bottom edge and passes every containment test written against it.
    let (client_w, client_h) = frame.client_size;
    let logical_w = client_w as f32 / frame.scale;
    let logical_h = client_h as f32 / frame.scale;
    let visible = |r: crate::geom::LRect| -> bool {
        r.min.x >= 0.0
            && r.min.y >= 0.0
            && r.max.x <= logical_w
            && r.max.y <= logical_h
            && r.max.x > r.min.x
            && r.max.y > r.min.y
    };
    let trace_regions = legibility::TraceRegions {
        matched: declared_regions
            .iter()
            .filter(|r| r.name.starts_with(HEADING_PREFIX))
            .filter(|r| visible(r.rect))
            .map(|r| legibility::PlannedRegion {
                name: r.name.clone(),
                area: legibility::RegionArea::Pixels(label_ink(
                    &image,
                    frame.logical_to_capture_pixels(r.rect),
                )),
            })
            .collect(),
        declared: declared_regions.iter().map(|r| r.name.clone()).collect(),
        convention: CONVENTION,
    };
    // A named limit: only headings in view are declared, and the scroll is not
    // driven (a child viewport defeated four attempts). D2 was theme-wide, so
    // the first heading shows it. Whether every group draws needs its own check.
    report.note(format!(
        "measures the {} heading(s) currently IN VIEW; the dialog scrolls and this check does not drive the scroll, so headings below the fold are not measured. D2 was a theme-wide foreground/background pairing and would show on the first heading as readily as the last",
        trace_regions.matched.len()
    ));

    let plan = legibility::resolve_set(ctx.profile, SET, None, Some(&trace_regions))
        .map_err(crate::error::Error::new)?;
    Ok(legibility::assess(
        &image,
        &plan,
        ctx.contrast_threshold,
        report,
    ))
}

/// **Get the Settings dialog on screen**, by whichever route this window
/// offers.
fn open_settings(
    session: &crate::launch::Session,
    driver: &crate::input::Driver,
    ui_rect: &str,
    report: &mut CheckReport,
) -> crate::error::Result<()> {
    use crate::checks::driving::{declared, declared_names, declared_or_in_overflow, list};

    const ITEM: &str = "ribbon.item.file.settings";

    let item = declared_or_in_overflow(session, driver, ui_rect, ITEM)?.ok_or_else(|| {
        crate::error::Error::new(format!(
            "`{ITEM}` was not on the band, in any collapsed group, or in the overflow, so there is no route to the Settings dialog on this window. Ribbon regions declared: {}.",
            list(&declared_names(&session.trace().unwrap_or_default(), ui_rect, "ribbon."))
        ))
    })?;
    report.note(
        "reached the Settings control through `declared_or_in_overflow`, which tries the band, then each collapsed group's popup, then the overflow. At the harness's 1100 pt window it is usually the second of those: the pdfcer group is the last on the File tab and collapses first.",
    );
    driver.click_at(session.frame()?.declared_center(item))?;
    session.settle(24);

    // Assert the dialog actually appeared before measuring anything.
    //
    // Without this the contrast pass would run against a window with no
    // dialog, find no heading regions, and report whatever `resolve_set` makes
    // of an empty set — a verdict about nothing, dressed as a verdict about
    // D2. The dialog declares its own body rect precisely so a harness can ask
    // this question.
    let trace = session.trace()?;
    if declared(&trace, ui_rect, "dialog:settings").is_none() {
        return Err(crate::error::Error::new(format!(
            "the Settings control was clicked and no `dialog:settings` region appeared, so the dialog did not open and there is nothing to measure. Regions declared beginning `dialog`: {}.",
            list(&declared_names(&trace, ui_rect, "dialog"))
        )));
    }
    report.note("the Settings dialog is open and declared its own body rect");
    Ok(())
}

/// The heading's own text, or its whole row when nothing is drawn there: a
/// row-wide rect under-samples a short word (`pixels::ink_extent`), and an empty
/// row must still reach the uniformity verdict.
fn label_ink(image: &crate::image::Image, row: crate::geom::PixRect) -> crate::geom::PixRect {
    crate::pixels::ink_extent(image, row).unwrap_or(row)
}
