//! # `markup::ink` — freehand, and the hundreds of points nobody asked
//! for
//!
//! Design and rationale: `docs/modules/pdfcer-gui-markuptools/markup/ink.md`.

use pdfcer_gui_foundation::pagespace::PagePt;
use pdfcer_model::page_tree::Page;

use super::{Geometry, MarkupKind};
use crate::markup::Phase;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;

/// Where the trail lives between the frames of one drag.
// ui-text-exempt: an `egui::Id` source string, never displayed.
const INK_MEMORY_KEY: &str = "pdfcer-markup-ink-trail";

/// **The simplification tolerance of the SHIPPED pen**, in PDF points — the
/// largest distance a removed point may have lain from the line that replaced
/// it.
pub const SIMPLIFY_TOLERANCE_PTS: f32 = (super::PEN_WIDTH_PTS as f32) / 4.0;

/// The pointer trail of one freehand drag, in **canvas space**.
#[derive(Debug, Clone, PartialEq)]
struct Trail {
    /// Every distinct position the pointer has been at, in order, including the
    /// press origin as the first entry.
    points: Vec<PagePt>,
}

/// Read the trail without creating one.
fn read(ctx: &egui::Context) -> Option<Trail> {
    ctx.data_mut(|d| d.get_temp::<Trail>(egui::Id::new(INK_MEMORY_KEY)))
}

/// Write the trail back.
fn store(ctx: &egui::Context, trail: Trail) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(INK_MEMORY_KEY), trail));
}

/// Forget the trail.
fn clear(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<Trail>(egui::Id::new(INK_MEMORY_KEY)));
}

/// **Keep the trail alive exactly while a freehand drag is** — §2's derived
/// lifetime, in one line. `freehand` is whether the active drag draws a
/// freehand kind.
pub fn sync(ctx: &egui::Context, freehand: bool) {
    if !freehand && read(ctx).is_some() {
        clear(ctx);
    }
}

/// **Everything one frame of a freehand drag is resolved against.**
pub struct Stroke<'a> {
    /// Where the trail is stored between the frames of this drag.
    pub ctx: &'a egui::Context,
    /// Which markup kind is armed. Checked rather than assumed — see [`drag`]'s
    /// family guard.
    pub kind: MarkupKind,
    /// Where the button went down, in canvas space. Seeded as the trail's first
    /// point; see [`drag`]'s section on why it is appended rather than used as
    /// an anchor.
    pub from: PagePt,
    /// Where the pointer is now, in canvas space.
    pub to: PagePt,
    /// Draw the trail, or commit the stroke.
    pub phase: Phase,
    /// The page the stroke is authored onto.
    pub page_index: usize,
    /// That page, for the canvas→PDF transform. `None` when the frame has none,
    /// which is refused rather than authored.
    pub page: Option<&'a Page>,
}

/// Apply one frame of a freehand drag: extend the trail, or commit the stroke.
pub fn drag(
    pen: super::pen::Pen,
    stroke: Stroke<'_>,
    actions: &mut Vec<Action>,
) -> Option<Vec<PagePt>> {
    let Stroke {
        ctx,
        kind,
        from,
        to,
        phase,
        page_index,
        page,
    } = stroke;
    if !kind.is_freehand() {
        return None;
    }
    let mut trail = read(ctx).unwrap_or_else(|| Trail { points: vec![from] });
    // Distinct positions only — §3.1. A stationary pointer under a held button
    // reports `dragged` on every frame, and each of those would otherwise be two
    // more `Real`s in `/InkList` and one more `l` in the appearance stream.
    if trail.points.last() != Some(&to) {
        trail.points.push(to);
    }
    let raw = trail.points.len();
    // The PEN's tolerance, not the shipped constant — §3.2's rule.
    //
    // `SIMPLIFY_TOLERANCE_PTS` is a `const` derived from the pen's *default*
    // 2 pt width. At a 0.25 pt pen — the width that exists to match a CAD
    // sheet's own linework — a fixed 0.5 pt tolerance is four times the
    // stroke's half-width, so the simplified centreline can leave the body of
    // the stroke entirely and the operator gets a visibly different curve from
    // the one they drew. See `Pen::simplify_tolerance_pts` for the table.
    //
    // Read here rather than inside `simplify`, so that function stays a pure
    // `(points, tolerance)` and its measurement tests can sweep the tolerance
    // without constructing a pen.
    let kept = simplify(&trail.points, f64::from(pen.simplify_tolerance_pts()));
    store(ctx, trail);

    if phase == Phase::InFlight {
        return Some(kept);
    }

    // From here on the gesture is over: the trail must not survive into the next
    // stroke whatever happens below, including every refusal.
    clear(ctx);
    commit(pen, kind, page_index, page, &kept, raw, actions);
    None
}

/// Author the finished stroke `kept` (simplified from `raw` distinct points),
/// or decline it.
fn commit(
    pen: super::pen::Pen,
    kind: MarkupKind,
    page_index: usize,
    page: Option<&Page>,
    kept: &[PagePt],
    raw: usize,
    actions: &mut Vec<Action>,
) {
    let Some(page) = page else {
        super::decline(kind, page_index, super::Refusal::NoPage);
        return;
    };
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(kept.len());
    for at in kept {
        let Some(point) = super::vertex::page_point(*at, page) else {
            super::decline(kind, page_index, super::Refusal::DegeneratePage);
            return;
        };
        points.push(point);
    }
    // `/Ink` has no `/LE`, so a stroke with arrowheads is a `/PolyLine`.
    let (kind, geometry) = if pen.has_arrowheads() {
        (MarkupKind::PolyLine, Geometry::Vertices(points))
    } else {
        (kind, Geometry::Strokes(vec![points]))
    };
    match super::action(kind, page_index, geometry, pen) {
        Ok(raised) => {
            super::trace_commit(
                kind,
                page_index,
                // ui-text-exempt: diagnostic trace, never displayed in the UI.
                //
                // `raw` BESIDE `kept` — §3.3. A build whose simplification did
                // nothing at all would emit an otherwise identical line, and the
                // only external evidence that this feature works is the two
                // numbers differing. It is also how the *real* retention figure
                // in §3.3 is obtained, as opposed to the synthetic one.
                &format!("raw={raw} kept={} freehand=1", kept.len()),
            );
            actions.push(raised);
        }
        Err(reason) => super::decline(kind, page_index, reason),
    }
}

/// Paint the freehand trail.
pub fn draw_preview(
    painter: &egui::Painter,
    map: &PageMapping,
    trail: &[PagePt],
    pen: super::pen::Pen,
) {
    if trail.len() < 2 {
        return;
    }
    // DOCUMENT COLOUR: the pen, read from the one place `spec` reads it.
    let stroke = egui::Stroke::new(
        super::pen_px(map, pen),
        super::pen_color(MarkupKind::Ink, pen),
    );
    let screen: Vec<egui::Pos2> = trail.iter().map(|p| map.to_screen(*p)).collect();
    painter.add(egui::Shape::line(screen, stroke));
}

/// **Ramer–Douglas–Peucker**, iteratively.
#[must_use]
fn simplify(points: &[PagePt], tolerance: f64) -> Vec<PagePt> {
    // `is_nan()` beside `<= 0.0` rather than `!(tolerance > 0.0)`, which says the
    // same thing and which clippy refuses on a partially ordered type. A NaN
    // tolerance would make every comparison below false and silently keep every
    // point, which is a simplification that did nothing wearing a green test.
    if points.len() < 3 || tolerance <= 0.0 || tolerance.is_nan() {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0_usize, points.len() - 1)];
    while let Some((first, last)) = stack.pop() {
        if last <= first + 1 {
            continue;
        }
        let (mut worst, mut worst_at) = (0.0_f64, first);
        for (i, p) in points.iter().enumerate().take(last).skip(first + 1) {
            let d = distance_to_segment(*p, points[first], points[last]);
            if d > worst {
                worst = d;
                worst_at = i;
            }
        }
        if worst > tolerance {
            keep[worst_at] = true;
            stack.push((first, worst_at));
            stack.push((worst_at, last));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

/// Perpendicular distance from `p` to the segment `a`–`b`.
fn distance_to_segment(p: PagePt, a: PagePt, b: PagePt) -> f64 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 <= 0.0 || len2.is_nan() {
        return (p - a).length();
    }
    let t = (((p - a).x * ab.x + (p - a).y * ab.y) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = SIMPLIFY_TOLERANCE_PTS as f64;

    /// A trail shaped like a hand-drawn stroke: a sweeping arc with two
    /// lateral disturbances on it, sampled at 60 Hz for four seconds.
    fn hand_drawn_trail(n: usize) -> Vec<PagePt> {
        (0..n)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let t = i as f64 / (n as f64 - 1.0);
                let angle = t * std::f64::consts::PI * 0.75;
                let (x, y) = (200.0 + 160.0 * angle.cos(), 200.0 + 160.0 * angle.sin());
                // The slow wander, across the direction of travel.
                let wander = (t * 47.0).sin() * 1.2;
                // …and the fast jitter: a cheap deterministic hash of the sample
                // index, mapped to ±0.3 pt. Deterministic so the numbers §3.3
                // quotes can be re-measured.
                #[allow(clippy::cast_precision_loss)]
                let hashed = ((i as u32).wrapping_mul(2_654_435_761) >> 8) % 601;
                #[allow(clippy::cast_precision_loss)]
                let jitter = (hashed as f64 / 1000.0) - 0.3;
                // Applied along the RADIAL direction, which for a circular arc
                // is the normal — i.e. across the direction of travel. The first
                // version of this fixture used `(sin, -cos)`, which is the
                // *tangent*, so both disturbances merely re-spaced the samples
                // along a path whose shape they never changed; RDP removed them
                // almost for free and the fixture flattered the tolerance. The
                // measurement is only worth quoting because that was caught by
                // computing the retention independently and finding it too good.
                let off = wander + jitter;
                PagePt::new(x + off * angle.cos(), y + off * angle.sin())
            })
            .collect()
    }

    /// **The measured retention at the shipped tolerance, and the bound RDP
    /// promises.**
    #[test]
    fn the_measured_retention_at_the_shipped_tolerance() {
        let trail = hand_drawn_trail(240);
        assert_eq!(trail.len(), 240, "the fixture is 4 s at 60 Hz");

        let mut previous = usize::MAX;
        for tolerance in [0.125_f64, 0.25, 0.5, 1.0, 2.0] {
            let kept = simplify(&trail, tolerance);
            // Property 1: every dropped point lay within `tolerance` of the
            // polyline that replaced it. Measured against the SIMPLIFIED
            // polyline, which is the thing that is actually drawn.
            let worst = trail
                .iter()
                .map(|p| {
                    kept.windows(2)
                        .map(|w| distance_to_segment(*p, w[0], w[1]))
                        .fold(f64::INFINITY, f64::min)
                })
                .fold(0.0_f64, f64::max);
            assert!(
                worst <= tolerance + 1e-3,
                "tolerance {tolerance}: a point lay {worst} from the simplified polyline, \
                 which breaks the bound the shipped tolerance is derived from"
            );
            // Property 2: monotonic.
            assert!(
                kept.len() <= previous,
                "tolerance {tolerance} kept {} where {previous} were kept at a tighter one",
                kept.len()
            );
            previous = kept.len();
            // Printed, not merely asserted, so the figures quoted in the module
            // header's section 3.3 can be RE-MEASURED rather than trusted:
            // `cargo test -p pdfcer-gui --lib the_measured_retention -- --nocapture`.
            // A number in prose that nobody can reproduce is the shape of claim
            // this project has had to correct four times.
            eprintln!(
                // ui-text-exempt: a test measurement, printed to the test
                // harness's stderr and never to an operator.
                "ink-simplify tolerance={tolerance} kept={} of {} worst={worst}",
                kept.len(),
                trail.len()
            );
            if (tolerance - TOLERANCE).abs() < 1e-6 {
                // The shipped value. Asserted as a band rather than an exact
                // count: the figure quoted in section 3.3 is what this fixture
                // produces, and a fixture-sensitive equality would fail on a
                // compiler that rounds `sin` one ulp differently.
                assert!(
                    kept.len() < trail.len() / 4,
                    "at the shipped tolerance {tolerance} pt the trail retained {} of {} \
                     points ({}%), which is not the reduction section 3.3 records",
                    kept.len(),
                    trail.len(),
                    kept.len() * 100 / trail.len()
                );
                assert!(
                    worst > tolerance / 2.0,
                    "at the shipped tolerance the worst deviation was only {worst} pt, so this \
                     fixture is not exercising the bound and the table in section 3.3 is \
                     measuring an easier curve than it claims — which is exactly how the first \
                     version of this fixture was wrong"
                );
                assert!(
                    kept.len() >= 8,
                    "at the shipped tolerance the trail retained only {} points, which is a \
                     simplification that has eaten the stroke rather than tidied it",
                    kept.len()
                );
            }
        }
        // The ends always survive: a stroke that lost its first or last point
        // would start or stop somewhere the operator did not.
        let kept = simplify(&trail, TOLERANCE);
        assert_eq!(kept.first(), trail.first());
        assert_eq!(kept.last(), trail.last());
    }

    /// A straight run collapses to its two ends, and a zero tolerance keeps
    /// everything — the two extremes that say the algorithm is doing anything at
    /// all.
    #[test]
    fn a_straight_run_collapses_and_a_zero_tolerance_keeps_everything() {
        let straight: Vec<PagePt> = (0..50)
            .map(|i| PagePt::new(i as f64 * 3.0, 100.0))
            .collect();
        assert_eq!(simplify(&straight, TOLERANCE).len(), 2);
        assert_eq!(simplify(&straight, 0.0).len(), 50);
        assert_eq!(simplify(&straight, -1.0).len(), 50);
        // Fewer than three points has nothing to remove.
        let two = vec![PagePt::ZERO, PagePt::new(10.0, 10.0)];
        assert_eq!(simplify(&two, 100.0), two);
    }

    /// **A hairpin keeps its point**, which is what distinguishes the segment
    /// distance from the line distance.
    #[test]
    fn a_hairpin_keeps_its_apex_where_an_infinite_line_would_lose_it() {
        let hairpin = vec![
            PagePt::new(0.0, 0.0),
            PagePt::new(50.0, 0.0),
            PagePt::new(100.0, 0.0),
            PagePt::new(50.0, 0.0),
            PagePt::new(0.0, 0.0),
        ];
        let kept = simplify(&hairpin, TOLERANCE);
        assert!(
            kept.contains(&PagePt::new(100.0, 0.0)),
            "the fold's apex was deleted: {kept:?}"
        );
        // …and the distance function is why.
        let apex = PagePt::new(100.0, 0.0);
        let (a, b) = (PagePt::ZERO, PagePt::ZERO);
        assert!(distance_to_segment(apex, a, b) > 99.0);
    }

    /// **A stationary pointer contributes one point, not one per frame.**
    #[test]
    fn a_stationary_pointer_contributes_one_point() {
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        let at = PagePt::new(40.0, 40.0);
        for _ in 0..50 {
            let _ = drag(
                crate::markup::pen::Pen::default(),
                Stroke {
                    ctx: &ctx,
                    kind: MarkupKind::Ink,
                    from: at,
                    to: at,
                    phase: Phase::InFlight,
                    page_index: 0,
                    page: None,
                },
                &mut actions,
            );
        }
        let trail = read(&ctx).expect("a trail exists");
        assert_eq!(
            trail.points.len(),
            1,
            "fifty identical frames produced {} points",
            trail.points.len()
        );
        assert!(actions.is_empty());
    }

    /// **The trail is derived, so every way a drag can end discards it.**
    #[test]
    fn every_way_a_drag_can_end_discards_the_trail() {
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        for step in 0..5 {
            let _ = drag(
                crate::markup::pen::Pen::default(),
                Stroke {
                    ctx: &ctx,
                    kind: MarkupKind::Ink,
                    from: PagePt::ZERO,
                    to: PagePt::new(step as f64 * 10.0, 5.0),
                    phase: Phase::InFlight,
                    page_index: 0,
                    page: None,
                },
                &mut actions,
            );
        }
        assert!(read(&ctx).is_some(), "a trail is in flight");

        // Still in flight: nothing is discarded.
        sync(&ctx, MarkupKind::Ink.is_freehand());
        assert!(read(&ctx).is_some());

        // Escaped, interrupted, or simply over — all three are `None`.
        sync(&ctx, false);
        assert!(read(&ctx).is_none(), "the trail must not outlive its drag");

        // …and another kind of drag is not this one, so a band started after an
        // interrupted stroke does not inherit its points.
        let _ = drag(
            crate::markup::pen::Pen::default(),
            Stroke {
                ctx: &ctx,
                kind: MarkupKind::Ink,
                from: PagePt::ZERO,
                to: PagePt::new(9.0, 9.0),
                phase: Phase::InFlight,
                page_index: 0,
                page: None,
            },
            &mut actions,
        );
        sync(&ctx, MarkupKind::Rectangle.is_freehand());
        assert!(read(&ctx).is_none());
    }

    /// A non-freehand kind is refused here, exactly as a non-band kind is refused
    /// by [`super::band::drag`] — the two guards are the two halves of one
    /// routing rule, and a build that lost the routing would otherwise author a
    /// one-segment `/Ink` for every rectangle drawn.
    #[test]
    fn a_non_freehand_kind_is_refused_by_the_freehand_gesture() {
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        for kind in [
            MarkupKind::Rectangle,
            MarkupKind::Highlight,
            MarkupKind::Polygon,
        ] {
            assert_eq!(
                drag(
                    crate::markup::pen::Pen::default(),
                    Stroke {
                        ctx: &ctx,
                        kind,
                        from: PagePt::ZERO,
                        to: PagePt::new(10.0, 10.0),
                        phase: Phase::InFlight,
                        page_index: 0,
                        page: None,
                    },
                    &mut actions,
                ),
                None,
                "{kind:?}"
            );
        }
        assert!(actions.is_empty());
        assert!(read(&ctx).is_none());
    }

    /// **The preview draws the points that will be committed**, not the raw
    /// trail.
    #[test]
    fn the_preview_is_the_simplified_trail_that_will_be_authored() {
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        let trail = hand_drawn_trail(120);
        let mut last = None;
        for (i, p) in trail.iter().enumerate() {
            last = drag(
                crate::markup::pen::Pen::default(),
                Stroke {
                    ctx: &ctx,
                    kind: MarkupKind::Ink,
                    from: trail[0],
                    to: *p,
                    phase: Phase::InFlight,
                    page_index: 0,
                    page: None,
                },
                &mut actions,
            );
            assert!(last.is_some(), "frame {i} drew nothing");
        }
        let previewed = last.expect("a preview");
        let raw = read(&ctx).expect("a trail").points;
        assert!(
            previewed.len() < raw.len(),
            "the preview drew every raw point ({} of {})",
            previewed.len(),
            raw.len()
        );
        assert_eq!(
            previewed,
            simplify(&raw, TOLERANCE),
            "the preview must be the exact polyline the release authors"
        );
    }

    /// The tolerance is derived from the pen and stays so — a test rather than a
    /// comment, because §3.2's whole claim is that the two move together.
    #[test]
    fn the_tolerance_is_half_the_pens_half_width() {
        #[allow(clippy::cast_possible_truncation)]
        let half_width = (super::super::PEN_WIDTH_PTS as f32) / 2.0;
        assert!(
            (SIMPLIFY_TOLERANCE_PTS - half_width / 2.0).abs() < 1e-6,
            "the simplified centreline must stay strictly inside the drawn stroke"
        );
    }

    /// **The guarantee holds at EVERY width the operator can set**, not just
    /// at the shipped one.
    #[test]
    fn the_guarantee_holds_at_every_width_the_operator_can_set() {
        use super::super::pen::{MAX_WIDTH_PTS, MIN_WIDTH_PTS, Pen};

        // The two ends and the shipped middle. The ends are what matter: a
        // derivation that had been pinned to the default would pass at the
        // middle and fail at both ends, which is exactly the shape of the
        // defect.
        for width in [MIN_WIDTH_PTS, super::super::PEN_WIDTH_PTS, MAX_WIDTH_PTS] {
            let pen = Pen {
                width_pts: width,
                ..Pen::default()
            };
            #[allow(clippy::cast_possible_truncation)]
            let half_width = width / 2.0;
            let tolerance = f64::from(pen.simplify_tolerance_pts());
            assert!(
                (tolerance - half_width / 2.0).abs() < 1e-6,
                "at a {width} pt pen the tolerance is {tolerance} pt but the \
                 half-width is {half_width} pt — the simplified centreline can \
                 leave the stroke it is meant to stay inside"
            );
        }
    }

    /// **The guarantee holds at EVERY detail setting**: the loosest tolerance
    /// is the half-width, never beyond it.
    #[test]
    fn the_guarantee_holds_at_every_detail_setting() {
        use super::super::pen::{MAX_DETAIL, MAX_WIDTH_PTS, MIN_DETAIL, MIN_WIDTH_PTS, Pen};
        for width in [MIN_WIDTH_PTS, super::super::PEN_WIDTH_PTS, MAX_WIDTH_PTS] {
            for detail in MIN_DETAIL..=MAX_DETAIL {
                let pen = Pen {
                    width_pts: width,
                    detail,
                    ..Pen::default()
                };
                #[allow(clippy::cast_possible_truncation)]
                let half_width = width / 2.0;
                let tolerance = f64::from(pen.simplify_tolerance_pts());
                assert!(
                    (0.0..=half_width + 1e-6).contains(&tolerance),
                    "detail {detail} at {width} pt gives {tolerance} pt, outside 0..={half_width}"
                );
            }
        }
    }

    /// The shipped constant and the shipped pen agree.
    #[test]
    fn the_shipped_constant_matches_the_shipped_pen() {
        assert!(
            (SIMPLIFY_TOLERANCE_PTS - super::super::pen::Pen::default().simplify_tolerance_pts())
                .abs()
                < 1e-6,
            "§3.3's measurements are quoted against a tolerance the shipped \
             build no longer uses"
        );
    }
}
