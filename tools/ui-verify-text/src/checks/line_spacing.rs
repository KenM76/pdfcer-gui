//! Line spacing and paragraph width set from the UI, off the desktop through
//! the scripted pointer, each judged by its trace and by the baselines in the
//! saved file:
//!
//! - `the_ribbon_spaces_the_paragraph_at_the_caret`
//! - `properties_takes_an_exact_spacing_and_a_width`
//! - `new_text_takes_the_pens_alignment_and_spacing`
//!
//! Design and rationale: `docs/modules/ui-verify-text/checks/line_spacing.md`.

use std::path::Path;

use crate::checks::addtextdrive::{self, press};
use crate::checks::driving::{declared, declared_in, repo_fixture};
use crate::checks::worddrive::{Driven, IN_WORD, launch_invoking};
use crate::checks::{Check, CheckContext};
use crate::coords::{CanvasMapping, DocPoint};
use crate::error::{Error, Result};
use crate::fixture::streams;
use crate::report::CheckReport;

const FIXTURE: &str = "paragraph.pdf";
/// Inside the third line.
const IN_PARAGRAPH: (f64, f64) = (120.0, 671.0);
const FORMAT_TAB: &str = "ribbon.tab.format"; // ui-text-exempt: a trace region name, never displayed
const FONT_COLLAPSED: &str = "ribbon.group.format.font.collapsed"; // ui-text-exempt: a trace region name, never displayed
const RIBBON: &str = "ribbon.linespacing"; // ui-text-exempt: a trace region name, never displayed
const PROPERTIES_BODY: &str = "dock.body.file.properties"; // ui-text-exempt: a trace region name
const PROPERTIES_TAB: &str = "dock.tab.file.properties"; // ui-text-exempt: a trace region name
const PANEL: &str = "properties.text.linespacing"; // ui-text-exempt: a trace region name, never displayed
const WIDTH: &str = "properties.text.parawidth"; // ui-text-exempt: a trace region name, never displayed
const PEN_ALIGN: &str = "properties.tool.text_pen_align"; // ui-text-exempt: a trace region name, never displayed
const PEN_SPACING: &str = "properties.tool.text_pen_spacing"; // ui-text-exempt: a trace region name, never displayed
const SPACED: &str = "text-spacing-applied"; // ui-text-exempt: a trace event name, never displayed
const WIDTH_TYPED: &str = "text-width-typed"; // ui-text-exempt: a trace event name, never displayed
/// The narrower width typed over the fixture's paragraph, in points.
const NARROW: f64 = 180.0;
/// What the trace says of a paragraph re-spaced with its six lines kept.
const LINES_KEPT: &str = "6->6"; // ui-text-exempt: a trace field value, never displayed
/// A box on `paragraph.pdf` below its text: top left and bottom right.
const NEW_BOX: [(f64, f64); 2] = [(100.0, 500.0), (260.0, 320.0)];
/// Blank paper where the committing click lands.
const AWAY: (f64, f64) = (450.0, 200.0);
/// Words the fixture does not use, enough of them to wrap in [`NEW_BOX`].
const WORDS: &str = "Quartz jumbles vex qualms; jovial wizards quickly mix fizzy brew";

/// What a drive found: `Err` is a failure of the program.
type Found = Result<std::result::Result<String, String>>;

macro_rules! check {
    ($ty:ident, $name:literal, $defect:literal, $drive:path) => {
        /// See the module documentation.
        pub struct $ty;

        impl Check for $ty {
            fn name(&self) -> &'static str {
                $name
            }

            fn defect(&self) -> &'static str {
                $defect
            }

            fn run(&self, ctx: &CheckContext) -> CheckReport {
                let mut report = CheckReport::new(self.name(), self.defect());
                match $drive(ctx, &mut report) {
                    Ok(Ok(note)) => {
                        report.note(&note);
                        report.pass()
                    }
                    Ok(Err(failure)) => report.fail(failure),
                    Err(why) => report.from_error(&why),
                }
            }
        }
    };
}

check!(
    TheRibbonSpacesTheParagraphAtTheCaret,
    "the_ribbon_spaces_the_paragraph_at_the_caret",
    "the Format tab has no line spacing, or choosing one leaves the saved lines where they were \
     or moves words from one line to another",
    drive_ribbon
);
check!(
    PropertiesTakesAnExactSpacingAndAWidth,
    "properties_takes_an_exact_spacing_and_a_width",
    "Properties has no exact line spacing or no paragraph width, or one typed does not reach \
     the saved file",
    drive_properties
);
check!(
    NewTextTakesThePensAlignmentAndSpacing,
    "new_text_takes_the_pens_alignment_and_spacing",
    "the alignment or line spacing chosen before typing new text is not in the text saved",
    drive_new_text
);

/// Format tab, Line spacing, 1.5: the paragraph's saved baselines are 21.6
/// points apart, and each line has the words and the left edge it had.
fn drive_ribbon(ctx: &CheckContext, report: &mut CheckReport) -> Found {
    let invoke = "mode.edit,edit.text"; // ui-text-exempt: command ids, never displayed
    let (d, pdf) = launch_invoking(ctx, report, "line-spacing-ribbon", FIXTURE, invoke)?;
    if let Err(why) = d.caret_at(IN_PARAGRAPH)? {
        return Ok(Err(why));
    }
    d.click(FORMAT_TAB)?;
    if !d.declares(RIBBON)? && d.declares(FONT_COLLAPSED)? {
        d.click(FONT_COLLAPSED)?;
    }
    d.click(RIBBON)?;
    d.click(&format!("{RIBBON}.preset.1.5"))?;
    d.session.settle(40);
    if let Err(why) = spaced(&d, report, "x1.5")? {
        return Ok(Err(why));
    }
    save(&d)?;
    let source = repo_fixture(FIXTURE, "It is checked in.")?;
    let (before, after) = (last_text_lines(&source)?, last_text_lines(&pdf)?);
    if let Err(why) = same_lines(&before, &after) {
        return Ok(Err(why));
    }
    let lines: Vec<f64> = after.iter().map(|l| l.y).collect();
    Ok(even(&lines, 21.6, before.len()).map(|()| {
        "1.5 on the Format tab set the caret's paragraph 21.6 pt between baselines, every line \
         keeping its words"
            .to_owned()
    }))
}

/// Properties: an exact 20 points, then a width of [`NARROW`]; the saved
/// paragraph has more lines, still 20 points apart.
fn drive_properties(ctx: &CheckContext, report: &mut CheckReport) -> Found {
    let invoke = "mode.edit,file.properties,edit.text"; // ui-text-exempt: command ids, never displayed
    let (d, pdf) = launch_invoking(ctx, report, "line-spacing-properties", FIXTURE, invoke)?;
    if let Err(why) = d.caret_at(IN_WORD)? {
        return Ok(Err(why));
    }
    if !d.declares(PROPERTIES_BODY)? {
        d.click(PROPERTIES_TAB)?;
    }
    d.click(PANEL)?;
    type_number(&d, &format!("{PANEL}.exact"), "20")?;
    if let Err(why) = spaced(&d, report, "20pt")? {
        return Ok(Err(why));
    }
    if !d.declares(WIDTH)? {
        d.click_page(IN_WORD)?;
    }
    type_number(&d, WIDTH, &NARROW.to_string())?;
    let trace = d.session.trace()?;
    let Some(typed) = trace.events(WIDTH_TYPED).last() else {
        return Ok(Err(format!(
            "a width typed into `{WIDTH}` sent nothing: no `{WIDTH_TYPED}` line. Trace: {}.",
            d.path()
        )));
    };
    report.note(&typed.raw);
    save(&d)?;
    let lines = baselines_of_last_stream(&pdf)?;
    Ok(even(&lines, 20.0, 7).map(|()| {
        format!("20 pt and a {NARROW} pt width typed in Properties are in the saved file")
    }))
}

/// Right alignment and double spacing on the text pen, then a dragged box of
/// words: previewed in the pen's face, and saved as chosen.
fn drive_new_text(ctx: &CheckContext, report: &mut CheckReport) -> Found {
    let pdf = ctx.out("line-spacing-new.pdf");
    let source = crate::fixture::workspace_root()
        .join("fixtures")
        .join(FIXTURE);
    std::fs::copy(&source, &pdf).map_err(|e| Error::new(format!("copying {FIXTURE}: {e}")))?;
    let (session, pointer) = addtextdrive::launch(ctx, report, &pdf, "line-spacing-new")?;
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile names no ui-rect trace event."))?;
    if declared(&session.trace()?, ui_rect, PROPERTIES_BODY).is_none() {
        press(&session, &pointer, ui_rect, PROPERTIES_TAB)?;
    }
    for region in [
        PEN_ALIGN.to_owned(),
        format!("{PEN_ALIGN}.right"),
        PEN_SPACING.to_owned(),
        format!("{PEN_SPACING}.preset.2"),
    ] {
        press(&session, &pointer, ui_rect, &region)?;
    }
    let trace = session.trace()?;
    let Some(size) = trace
        .last("text-pen")
        .filter(|l| l.get("align") == Some("right") && l.get("spacing") == Some("x2"))
        .and_then(|l| l.get("size")?.parse::<f64>().ok())
    else {
        return Ok(Err(format!(
            "the pen did not take right alignment and double spacing; the last `text-pen` line \
             is {:?}.",
            trace.last("text-pen").map(|l| l.raw.clone())
        )));
    };
    let page = crate::fixture::page_geometry(&pdf)
        .ok_or_else(|| Error::new("could not read a page size from the fixture."))?;
    let mapping = CanvasMapping::from_trace(&trace, &ctx.profile.vocab, page, 0)?;
    let at = |(x, y): (f64, f64)| mapping.doc_to_window(DocPoint::new(0, x, y));
    pointer.drag(&session, at(NEW_BOX[0])?, at(NEW_BOX[1])?, 8)?;
    session.settle(20);
    pointer.type_text(&session, None, WORDS)?;
    session.settle(30);
    let previewed = session
        .trace()?
        .last("text-edit-shaped")
        .is_some_and(|l| l.get("tier") == Some("New") && l.get("shaped") == Some("1"));
    if !previewed {
        return Ok(Err(format!(
            "the typed box was not drawn in the pen's own face: no \
             `text-edit-shaped .. shaped=1 .. tier=New`. Trace: {}.",
            session.trace_path().display()
        )));
    }
    pointer.click(&session, at(AWAY)?)?;
    session.settle(30);
    pointer.key(&session, None, "S", Some("ctrl"))?;
    session.settle(40);
    pointer.gone(&session)?;
    let Some(lines) = placed_lines(&pdf, |body| body.contains("Quartz"))? else {
        return Ok(Err(
            "the saved file has no stream with the typed words".to_owned()
        ));
    };
    report.note(format!("saved lines: {lines:?}"));
    let edges: Vec<f64> = lines.iter().map(|l| l.0).collect();
    if edges.iter().all(|x| (x - edges[0]).abs() < 0.5) {
        return Ok(Err(format!(
            "right-aligned lines of different lengths all start at {:.1}",
            edges[0]
        )));
    }
    let ys: Vec<f64> = lines.iter().map(|l| l.1).collect();
    Ok(even(&ys, size * 1.2 * 2.0, 3)
        .map(|()| "the pen's right alignment and double spacing are in the saved text".to_owned()))
}

/// Open the drag field `region` with a click, which selects its number, and
/// type `number` over it.
fn type_number(d: &Driven, region: &str, number: &str) -> Result<()> {
    let trace = d.session.trace()?;
    let viewport = declared_in(&trace, d.ui_rect, region).and_then(|(_, vp)| vp);
    d.click(region)?;
    d.pointer
        .type_text(&d.session, viewport.as_deref(), number)?;
    d.pointer
        .key(&d.session, viewport.as_deref(), "Enter", None)?;
    d.session.settle(40);
    Ok(())
}

/// The last spacing applied was `token`, to one paragraph, which kept its lines.
fn spaced(
    d: &Driven,
    report: &mut CheckReport,
    token: &str,
) -> Result<std::result::Result<(), String>> {
    let trace = d.session.trace()?;
    let last = trace.events(SPACED).last();
    if let Some(line) = last {
        report.note(&line.raw);
        if line.get("spacing") == Some(token) && line.get("blocks") == Some("1/1") {
            let lines = line.get("lines");
            return Ok((lines == Some(LINES_KEPT)).then_some(()).ok_or_else(|| {
                format!("setting only the spacing re-wrapped the paragraph: lines {lines:?}")
            }));
        }
    }
    let declined = trace.last("reflow-declined").map(|l| l.raw.clone());
    Ok(Err(format!(
        "the caret's paragraph was not set to {token}: last `{SPACED}` {:?}, last decline \
         {declined:?}. Trace: {}.",
        last.map(|l| l.raw.clone()),
        d.path()
    )))
}

/// Settle the draft by clicking blank paper, and save in place.
fn save(d: &Driven) -> Result<()> {
    d.click_page(AWAY)?;
    d.pointer.key(&d.session, None, "S", Some("ctrl"))?;
    d.session.settle(40);
    let trace = d.session.trace()?;
    d.pointer.gone(&d.session)?;
    trace
        .events("save-in-place")
        .any(|l| l.get("outcome") == Some("ok"))
        .then_some(())
        .ok_or_else(|| Error::new(format!("the save did not finish. Trace: {}.", d.path())))
}

/// The baselines of the page's text as last saved.
fn baselines_of_last_stream(pdf: &Path) -> Result<Vec<f64>> {
    Ok(placed_lines(pdf, |body| body.contains(" Tf"))?
        .unwrap_or_default()
        .into_iter()
        .map(|(_, y)| y)
        .collect())
}

/// One line of text as a content stream places it.
#[derive(Debug, PartialEq)]
struct TextLine {
    x: f64,
    y: f64,
    words: Vec<String>,
}

/// The lines of the last text stream of `pdf`, in order.
fn last_text_lines(pdf: &Path) -> Result<Vec<TextLine>> {
    let bytes =
        std::fs::read(pdf).map_err(|e| Error::new(format!("reading {}: {e}", pdf.display())))?;
    Ok(streams(&bytes)
        .into_iter()
        .map(|body| String::from_utf8_lossy(&body).into_owned())
        .rfind(|body| body.contains(" Tf"))
        .map(|body| text_lines(&body))
        .unwrap_or_default())
}

/// The lines of `body`: every `(...) Tj`, which has no escaped brackets, under
/// the `Tm` before it.
fn text_lines(body: &str) -> Vec<TextLine> {
    let mut lines: Vec<TextLine> = Vec::new();
    for shown in body.split_inclusive(") Tj") {
        let Some((placing, text)) = shown.split_once('(') else {
            continue;
        };
        if let Some(&(x, y)) = line_origins(placing).last()
            && lines.last().is_none_or(|l| (l.y - y).abs() > 0.5)
        {
            let words = Vec::new();
            lines.push(TextLine { x, y, words });
        }
        if let (Some(line), Some(text)) = (lines.last_mut(), text.strip_suffix(") Tj")) {
            let words = text.split_whitespace().map(str::to_owned);
            line.words.extend(words);
        }
    }
    lines
}

/// Every line has the words and the left edge it had; only its height moved.
fn same_lines(before: &[TextLine], after: &[TextLine]) -> std::result::Result<(), String> {
    let same = before.len() == after.len()
        && before
            .iter()
            .zip(after)
            .all(|(b, a)| b.words == a.words && (b.x - a.x).abs() < 0.1);
    (same && !before.is_empty()).then_some(()).ok_or_else(|| {
        format!("spacing the paragraph changed its lines: {before:?} became {after:?}")
    })
}

/// Where each line of the last stream `wanted` accepts is placed.
fn placed_lines(pdf: &Path, wanted: impl Fn(&str) -> bool) -> Result<Option<Vec<(f64, f64)>>> {
    let bytes = std::fs::read(pdf).map_err(|e| Error::new(format!("reading the save: {e}")))?;
    Ok(streams(&bytes)
        .into_iter()
        .map(|body| String::from_utf8_lossy(&body).into_owned())
        .filter(|body| wanted(body))
        .last()
        .map(|body| line_origins(&body)))
}

/// The origin of every `Tm` in `body` that starts a new line of text.
fn line_origins(body: &str) -> Vec<(f64, f64)> {
    let words: Vec<&str> = body.split_whitespace().collect();
    let mut lines: Vec<(f64, f64)> = Vec::new();
    for (i, _) in words.iter().enumerate().filter(|(_, w)| **w == "Tm") {
        let number = |back: usize| i.checked_sub(back).and_then(|at| words[at].parse().ok());
        let (Some(x), Some(y)) = (number(2), number(1)) else {
            continue;
        };
        let y: f64 = y;
        if lines.last().is_none_or(|(_, last)| (last - y).abs() > 0.5) {
            lines.push((x, y));
        }
    }
    lines
}

/// At least `least` baselines, every one `gap` points below the one before.
fn even(lines: &[f64], gap: f64, least: usize) -> std::result::Result<(), String> {
    let even = lines
        .windows(2)
        .all(|pair| (pair[0] - pair[1] - gap).abs() < 0.1);
    (even && lines.len() >= least).then_some(()).ok_or_else(|| {
        format!("the saved baselines must be {gap} pt apart over {least} lines or more: {lines:?}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_are_one_per_line_and_judged_by_their_gap() {
        let body = "BT /F1 12 Tf 1 0 0 1 72 700 Tm (a) Tj 1 0 0 1 90 700 Tm (b) Tj \
                    1 0 0 1 72 680 Tm [(c) 10 (d)] TJ 1 0 0 1 72 660 Tm (e) Tj ET";
        let lines = line_origins(body);
        assert_eq!(lines, [(72.0, 700.0), (72.0, 680.0), (72.0, 660.0)]);
        let ys: Vec<f64> = lines.iter().map(|l| l.1).collect();
        assert!(even(&ys, 20.0, 3).is_ok());
        assert!(even(&ys, 20.0, 4).is_err());
        assert!(even(&ys, 16.0, 3).is_err());
    }

    #[test]
    fn lines_moved_apart_are_the_same_and_rewrapped_or_lost_ones_are_not() {
        let at = |y: [u32; 2], a: &str, b: &str| {
            text_lines(&format!(
                "BT /F1 12 Tf 1 0 0 1 72 {} Tm ({a}) Tj 1 0 0 1 72 {} Tm ({b}) Tj ET",
                y[0], y[1]
            ))
        };
        let source = at([700, 684], "one two", "three four");
        assert_eq!(source.len(), 2);
        assert!(same_lines(&source, &at([700, 678], "one two", "three four")).is_ok());
        assert!(same_lines(&source, &at([700, 678], "one two three", "four")).is_err());
        assert!(same_lines(&source, &source[..1]).is_err());
        assert!(same_lines(&[], &[]).is_err());
    }

    /// The fixture the ribbon drive compares against is read as its six lines.
    #[test]
    fn the_fixture_reads_as_six_lines_of_words() {
        let path = crate::fixture::workspace_root()
            .join("fixtures")
            .join(FIXTURE);
        let lines = last_text_lines(&path).expect("the fixture is checked in");
        assert_eq!(lines.len(), 6, "{lines:?}");
        assert!(
            lines
                .iter()
                .all(|l| !l.words.is_empty() && (l.x - 72.0).abs() < 0.1)
        );
    }
}
