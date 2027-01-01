//! New text's preview against the same text committed, saved and reopened.

use std::sync::Arc;

use pdfcer_core::text_edit::BlockAlignment;
use pdfcer_gui_foundation::linespacing::LineSpacing;

use super::*;
use crate::TextEditKind;
use crate::testpage::{opened, reopened};

const TEXT: &str = "Several plain words that a narrow box has to wrap onto more lines than one.";
const BOX: Anchor = Anchor::Box {
    llx: 72.0,
    lly: 300.0,
    urx: 232.0,
    ury: 500.0,
};

fn blank() -> OpenDoc {
    opened(pdfcer_gui_base::blank::document().expect("blank").0)
}

fn draft(anchor: Anchor, text: &str) -> Draft {
    Draft {
        page: 0,
        kind: TextEditKind::Add,
        anchor,
        text: text.to_owned(),
        caret: 0,
        mark: None,
        seeded: false,
    }
}

fn pen(alignment: BlockAlignment, spacing: LineSpacing) -> TextPen {
    TextPen {
        alignment,
        spacing,
        ..TextPen::default()
    }
}

/// Commit `draft` with `pen` through the commit's request, save, reopen, and
/// return where each visible glyph sits, line by line.
fn committed(draft: &Draft, pen: TextPen) -> Vec<(f64, f64)> {
    let mut doc = blank();
    let placed = placed(draft, pen).expect("new text");
    let (req, _) = request(&placed, Some(doc.pages[0].crop_box));
    Arc::get_mut(&mut doc.session)
        .expect("sole owner")
        .text_mut()
        .add_text(&req)
        .expect("places");
    let doc = reopened(&doc);
    let text = doc.provenance_page_text(0).expect("text");
    let mut at: Vec<(f64, f64)> = text
        .runs
        .iter()
        .flat_map(|run| &run.glyphs)
        .map(|g| (g.precise.x, g.precise.y))
        .collect();
    sort(&mut at);
    at
}

fn sort(at: &mut [(f64, f64)]) {
    at.sort_by(|a, b| {
        (-(a.1 * 100.0).round())
            .total_cmp(&-(b.1 * 100.0).round())
            .then(a.0.total_cmp(&b.0))
    });
}

/// The distinct baselines, top first.
fn baselines(at: &[(f64, f64)]) -> Vec<f64> {
    let mut lines: Vec<f64> = at.iter().map(|p| p.1).collect();
    lines.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    lines
}

/// Where the preview draws each glyph, in the same order.
fn previewed(draft: &Draft, pen: TextPen) -> Vec<(f64, f64)> {
    let shaped = shape(&blank(), draft, pen).expect("lays out");
    assert_eq!(shaped.stops.len(), draft.text.chars().count() + 1);
    assert!(shaped.outlines.iter().any(Option::is_some), "it has ink");
    let drawn: Vec<char> = draft.text.chars().collect();
    let mut at: Vec<(f64, f64)> = shaped
        .stops
        .iter()
        .zip(&drawn)
        .filter(|(_, ch)| !ch.is_whitespace())
        .map(|(p, _)| (p.x, p.y))
        .collect();
    sort(&mut at);
    at
}

/// Every alignment and spacing chosen before typing is in the saved text, and
/// the preview put the letters where the file has them.
#[test]
fn a_dragged_box_is_set_as_the_pen_says_and_as_it_was_previewed() {
    for (alignment, spacing, wanted) in [
        (BlockAlignment::Left, LineSpacing::Multiple(1.0), 14.4),
        (BlockAlignment::Center, LineSpacing::Multiple(1.5), 21.6),
        (BlockAlignment::Right, LineSpacing::Multiple(2.0), 28.8),
        (BlockAlignment::Justified, LineSpacing::Exact(17.0), 17.0),
    ] {
        let pen = TextPen {
            size_pt: 12.0,
            ..pen(alignment, spacing)
        };
        let draft = draft(BOX, TEXT);
        let file = committed(&draft, pen);
        let lines = baselines(&file);
        assert!(lines.len() > 2, "it wraps");
        for pair in lines.windows(2) {
            assert!((pair[0] - pair[1] - wanted).abs() < 0.05, "{lines:?}");
        }
        let seen = previewed(&draft, pen);
        for at in &seen {
            assert!(
                file.iter()
                    .any(|f| (f.0 - at.0).abs() < 0.05 && (f.1 - at.1).abs() < 0.05),
                "{alignment:?}: {at:?} is not where the file has a letter"
            );
        }
        let first = seen[0].0;
        let indented = first > 73.0;
        let moves = matches!(alignment, BlockAlignment::Center | BlockAlignment::Right);
        assert_eq!(indented, moves, "{alignment:?} starts at {first}");
    }
}

/// Lines typed from a click, a blank one among them, keep the pen's spacing.
#[test]
fn lines_typed_from_a_click_are_spaced_as_the_pen_says() {
    let pen = TextPen {
        size_pt: 10.0,
        ..pen(BlockAlignment::Left, LineSpacing::Multiple(2.0))
    };
    let draft = draft(Anchor::Origin { x: 100.0, y: 600.0 }, "one\n\nthree");
    let lines = baselines(&committed(&draft, pen));
    assert_eq!(lines.len(), 2);
    assert!((lines[0] - lines[1] - 48.0).abs() < 0.05, "{lines:?}");
    assert_eq!(baselines(&previewed(&draft, pen)).len(), 2);
}

/// One line from a click is drawn at the click, whatever the sheet's size.
#[test]
fn one_line_is_drawn_at_the_click_past_the_scratch_sheet() {
    let (x, y) = (2400.0, 1500.0);
    let shaped = shape(
        &blank(),
        &draft(Anchor::Origin { x, y }, "ab"),
        TextPen::default(),
    )
    .expect("lays out");
    assert!((shaped.stops[0].x - x).abs() < 0.01 && (shaped.stops[0].y - y).abs() < 0.01);
    assert!(shaped.stops[1].x > x);
}

/// The preview carries the pen's opacity, and covers nothing with paper.
#[test]
fn new_text_shows_the_pens_opacity() {
    let pen = TextPen {
        opacity: 0.4,
        ..TextPen::default()
    };
    let shaped = shape(&blank(), &draft(BOX, "words"), pen).expect("lays out");
    assert_eq!(shaped.fresh, Some(0.4));
}

/// Nothing typed is nothing to lay out: the editor box stands in.
#[test]
fn an_empty_draft_has_no_layout() {
    assert!(shape(&blank(), &draft(BOX, ""), TextPen::default()).is_err());
}
