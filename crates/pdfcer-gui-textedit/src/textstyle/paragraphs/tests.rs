//! Line spacing through the real verb, read back from the saved file.

use std::sync::Arc;

use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::BlockAlignment;
use pdfcer_gui_funnel::Funnel;

use super::*;
use crate::testpage::{fixture, reopened};
use crate::textstyle::host::{Host, Refused};

fn run_edit(
    doc: &mut OpenDoc,
    _: &str,
    _: usize,
    _: usize,
    edit: &mut dyn FnMut(&mut EditSession) -> Result<Vec<String>, Refused>,
) {
    let session = Arc::get_mut(&mut doc.session).expect("sole owner");
    if edit(session).is_ok() {
        doc.edit_epoch += 1;
    }
}

const HOST: Host = Host {
    funnel: Funnel {
        edit: run_edit,
        edit_on_page: run_edit,
        decline: |_| {},
        within_undo_depth: |_| Ok(()),
        fold_or_say: |session, pieces, kind, _| {
            assert!(session.history_mut().coalesce_last(pieces, kind), "folds");
        },
    },
    select_span: |_, _, _, _| None,
    reselect: |_, _, _| None,
    pick_font_file: || None,
};

fn set(doc: &mut OpenDoc, blocks: &[usize], spacing: LineSpacing) {
    paragraphs(
        &mut StyleDoc::new(doc, HOST),
        0,
        blocks,
        ParagraphChange::Spacing(spacing),
    );
}

/// The distances between the baselines of `block`, and its alignment and
/// width, as the page reads.
fn read(doc: &OpenDoc, block: usize) -> (Vec<f64>, BlockAlignment, f64) {
    let text = doc.provenance_page_text(0).expect("text");
    let model = engine_model::recognise(&text, &doc.session.view(), 0).expect("model");
    let lines: Vec<f64> = model.blocks()[block]
        .line_indices
        .iter()
        .map(|&line| f64::from(model.lines()[line].baseline_y))
        .collect();
    let gaps = lines.windows(2).map(|pair| pair[0] - pair[1]).collect();
    let kept = pdfcer_core::text_edit::ReflowEngine::new(&model)
        .preview(block, &ReflowRequest::new())
        .expect("lays out");
    (gaps, kept.alignment.alignment, kept.wrap_width)
}

/// Every line of `block` as the page reads: its words and where it starts.
fn lines(doc: &OpenDoc, block: usize) -> Vec<(String, f64)> {
    let text = doc.provenance_page_text(0).expect("text");
    let model = engine_model::recognise(&text, &doc.session.view(), 0).expect("model");
    model.blocks()[block]
        .line_indices
        .iter()
        .map(|&line| {
            let line = &model.lines()[line];
            let first = line.glyphs.first().and_then(|&g| model.glyph(g));
            (
                model.line_text(line),
                first.map_or(f64::NAN, |g| f64::from(g.x)),
            )
        })
        .collect()
}

/// `after` has the lines of `before`: the same words, starting at the same x.
fn assert_same_lines(before: &[(String, f64)], after: &[(String, f64)]) {
    assert_eq!(before.len(), after.len(), "{before:?} became {after:?}");
    for ((words, x), (kept, kept_x)) in before.iter().zip(after) {
        assert_eq!(words.trim_end(), kept.trim_end());
        assert!((x - kept_x).abs() < 0.05, "{words:?} moved {x} -> {kept_x}");
    }
}

fn assert_gaps(gaps: &[f64], wanted: f64) {
    assert!(!gaps.is_empty(), "the paragraph kept more than one line");
    for gap in gaps {
        assert!((gap - wanted).abs() < 0.05, "{gaps:?} wanted {wanted}");
    }
}

/// Every choice lands at its own distance in the saved file, and the
/// paragraph stays one paragraph so the next choice finds all of it.
#[test]
fn each_spacing_reads_back_from_the_saved_file() {
    let mut doc = fixture("paragraph.pdf");
    for (spacing, wanted) in [
        (LineSpacing::Multiple(2.0), 28.8),
        (LineSpacing::Multiple(1.0), 14.4),
        (LineSpacing::Multiple(1.5), 21.6),
        (LineSpacing::Multiple(1.15), 16.56),
        (LineSpacing::Exact(19.5), 19.5),
    ] {
        set(&mut doc, &[0], spacing);
        doc = reopened(&doc);
        let text = doc.provenance_page_text(0).expect("text");
        let model = engine_model::recognise(&text, &doc.session.view(), 0).expect("model");
        assert_eq!(model.blocks().len(), 1, "{spacing:?} split the paragraph");
        assert_gaps(&read(&doc, 0).0, wanted);
        let shown = paragraph::measure(&doc, 0, &[0]);
        assert_eq!(
            LineSpacing::describing(shown[0].leading, shown[0].size),
            spacing,
            "the control shows what was chosen"
        );
    }
}

/// The lines are the operator's: a spacing moves none of their words to another
/// line and no line sideways, for left-set lines and for lines set right.
#[test]
fn a_spacing_keeps_every_lines_words_and_its_place() {
    let mut doc = fixture("paragraph.pdf");
    for right in [false, true] {
        if right {
            let wanted = Some(BlockAlignment::Right);
            let mut verb = StyleDoc::new(&mut doc, HOST);
            assert!(crate::textstyle::reflow(&mut verb, 0, 0, wanted, None));
        }
        let before = lines(&doc, 0);
        assert!(before.len() > 2, "a paragraph of several lines: {before:?}");
        for spacing in [
            LineSpacing::Multiple(1.5),
            LineSpacing::Multiple(1.0),
            LineSpacing::Exact(33.0),
        ] {
            set(&mut doc, &[0], spacing);
            assert_same_lines(&before, &lines(&reopened(&doc), 0));
        }
    }
}

/// The engine's refusals of a spacing reach the operator as their own
/// sentences, not as a fault of the page.
#[test]
fn a_refused_spacing_says_which_choice_was_wrong() {
    use pdfcer_core::text_edit::ReflowError;
    let said = |error| reflow_refusal(&ReflowApplyError::Preview(error));
    assert_eq!(
        said(ReflowError::BadLeading(0.0)),
        ReflowRefusal::BadSpacing
    );
    for error in [
        ReflowError::KeepWithAlignment,
        ReflowError::KeepWithWrapWidth,
    ] {
        assert_eq!(said(error), ReflowRefusal::SpacingWithLayout);
    }
}

/// Alignment and width belong to the paragraph, not to the press.
#[test]
fn a_spacing_keeps_the_alignment_and_the_width() {
    let mut doc = fixture("paragraph.pdf");
    // Narrow enough for lines of clearly different lengths: the engine reads
    // an alignment off the edges, and near-equal lines read as Left.
    let right = Some(BlockAlignment::Right);
    let mut verb = StyleDoc::new(&mut doc, HOST);
    assert!(crate::textstyle::reflow(
        &mut verb,
        0,
        0,
        right,
        Some(150.0)
    ));
    let (_, alignment, width) = read(&doc, 0);
    assert_eq!(alignment, BlockAlignment::Right);
    set(&mut doc, &[0], LineSpacing::Multiple(1.5));
    let (gaps, kept, kept_width) = read(&reopened(&doc), 0);
    assert_gaps(&gaps, 21.6);
    assert_eq!(kept, alignment);
    assert!((kept_width - width).abs() < 0.5, "{width} -> {kept_width}");
}

/// A typed width, through the verb the Properties field and the page's width
/// grip both send: the lines re-wrap to it and keep their spacing.
#[test]
fn a_typed_width_rewraps_the_saved_paragraph_at_its_own_spacing() {
    let mut doc = fixture("paragraph.pdf");
    set(&mut doc, &[0], LineSpacing::Multiple(1.5));
    let (before, _, width) = read(&doc, 0);
    let wanted = width * 0.6;
    let applied =
        crate::textstyle::reflow(&mut StyleDoc::new(&mut doc, HOST), 0, 0, None, Some(wanted));
    assert!(applied);
    let (gaps, _, kept) = read(&reopened(&doc), 0);
    assert!(
        gaps.len() > before.len(),
        "a narrower paragraph has more lines"
    );
    assert_gaps(&gaps, 21.6);
    assert!(kept <= wanted + 0.5, "{kept} is within {wanted}");
}

/// Two paragraphs in one press are one undo step, each re-laid once.
#[test]
fn two_paragraphs_are_one_undo_step() {
    let mut doc = fixture("paragraph-two.pdf");
    let (before, ..) = read(&doc, 0);
    set(&mut doc, &[0, 1], LineSpacing::Multiple(1.0));
    let saved = reopened(&doc);
    assert_gaps(&read(&saved, 0).0, 14.4);
    assert_gaps(&read(&saved, 1).0, 14.4);

    let session = Arc::get_mut(&mut doc.session).expect("sole owner");
    session.history_mut().undo().expect("undoes");
    assert!(!session.history().can_undo(), "one press is one undo step");
    doc.edit_epoch += 1;
    assert_eq!(read(&reopened(&doc), 0).0, before);
}

/// Jobs run last-first so an earlier reflow cannot renumber a later one, and
/// a one-line paragraph is left alone beside others.
#[test]
fn the_jobs_are_last_first_and_skip_single_lines() {
    let doc = fixture("paragraph-two.pdf");
    let two = jobs(&doc, 0, &[0, 1, 0], LineSpacing::Exact(20.0));
    let order: Vec<usize> = two.iter().map(|job| job.block).collect();
    assert_eq!(order, [1, 0]);

    let doc = fixture("tail-alignment.pdf");
    let text = doc.provenance_page_text(0).expect("text");
    let model = engine_model::recognise(&text, &doc.session.view(), 0).expect("model");
    let all: Vec<usize> = (0..model.blocks().len()).collect();
    let several = jobs(&doc, 0, &all, LineSpacing::Exact(20.0));
    assert!(!several.is_empty() && several.len() < all.len());
    assert!(several.iter().all(|job| job.lines > 1));
}
