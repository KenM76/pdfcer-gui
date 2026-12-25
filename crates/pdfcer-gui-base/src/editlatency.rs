//! # `editlatency` — **which half of an edit is the one you can feel?**
//!
//! An instrument, not a feature. It exists to answer one question, and the
//! whole design of `OPERATOR_REQUESTS.md` **O63** turns on the answer.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/editlatency.md`.

#![cfg(test)]

use std::path::PathBuf;
use std::time::Instant;

/// The dense CAD drawing `BENCHMARK.md` is written about.
const DRAWING: &str = r"D:\Dev\pdfTests\ncored-benchmark-cad-drawing.pdf";

/// A smaller, ordinary page, for the contrast that makes the big number mean
/// something.
///
/// A single measurement on a hard page cannot distinguish *"this verb is slow"*
/// from *"this page is hard"*, and the two have different fixes.
fn ordinary() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/a1-titleblock.pdf")
}

/// Time one closure, repeated, and report the median in milliseconds.
fn median_ms(runs: usize, mut body: impl FnMut()) -> f64 {
    let mut samples: Vec<f64> = Vec::with_capacity(runs);
    for _ in 0..runs {
        let started = Instant::now();
        body();
        samples.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

/// Load a document, or print why it could not and return `None`.
fn load(path: &std::path::Path) -> Option<pdfcer_model::document::Document> {
    if !path.is_file() {
        println!(
            "SKIPPED: {} is not on this machine, so nothing was measured. That is not a \
             failure — this test needs a drawing that lives outside both repositories.",
            path.display()
        );
        return None;
    }
    match pdfcer_model::document::Document::load(path) {
        Ok(doc) => Some(doc),
        Err(e) => {
            println!("SKIPPED: {} would not load: {e}", path.display());
            None
        }
    }
}

/// **How long does the ENGINE take to accept one edit?**
#[test]
#[ignore = "needs the 5.6 MB CAD drawing; run with --ignored --nocapture --release"]
fn edit_latency_the_commit_half() {
    let mut measured = 0_usize;

    for (label, path) in [
        ("ordinary A1 title block", ordinary()),
        ("dense CAD site plan", PathBuf::from(DRAWING)),
    ] {
        let Some(doc) = load(&path) else { continue };

        // The load itself, for scale. It is not part of an edit's latency —
        // it happens once when the document opens — but without it the reader
        // cannot tell a slow verb from a slow file.
        let load_ms = median_ms(3, || {
            let _ = pdfcer_model::document::Document::load(&path);
        });

        // The cheapest possible session: no edit, just the construction the
        // shell does on open. If THIS is slow, every number below inherits it.
        let session_ms = median_ms(5, || {
            let _ = pdfcer_core::edit::EditSession::new(
                pdfcer_model::document::Document::load(&path).expect("it loaded a moment ago"),
            );
        });

        // The number the whole question turns on: a read-only query of the
        // page the operator is looking at.
        //
        // `EditSession::view()` is what every panel, every properties field and
        // every selection hit-test goes through, and it is the closest thing to
        // "the shell asking the engine what is on the page" that can be timed
        // without choosing one particular verb and generalising from it.
        let doc_for_view =
            pdfcer_model::document::Document::load(&path).expect("it loaded a moment ago");
        let session = pdfcer_core::edit::EditSession::new(doc_for_view);
        let view_ms = median_ms(5, || {
            let _ = session.view();
        });

        // Decomposition — the read every canvas gesture starts with.
        //
        // `page_objects` is the shell's cache over `decompose_page`, keyed on
        // `(page, edit_epoch)`, and **an edit invalidates it**. So this cost is
        // paid again after every commit, before the operator can grab anything.
        // It is part of the felt latency even though nothing draws it.
        let pages = pdfcer_model::page_tree::pages(&doc).expect("a page tree");
        let decompose_ms = median_ms(3, || {
            let view = session.view();
            let _ = pdfcer_core::vector::decompose_page(
                &view,
                &pages[0],
                pdfcer_core::vector::Matrix::IDENTITY,
            );
        });

        // THE NUMBER THE WHOLE QUESTION TURNS ON: one real edit.
        //
        // `move_objects` is the verb behind a drag-move, and it is the cheapest
        // realistic commit — it rewrites operands in place rather than
        // restructuring anything. If THIS is slow, every edit is slow and his
        // description of the fix is right as written. If it is fast, the delay
        // he can feel is downstream of the engine and lives in this shell.
        let model = {
            let view = session.view();
            pdfcer_core::vector::decompose_page(
                &view,
                &pages[0],
                pdfcer_core::vector::Matrix::IDENTITY,
            )
        };
        let subject: Vec<usize> = match &model {
            Ok(m) => (0..m.objects.len().min(1)).collect(),
            Err(_) => Vec::new(),
        };
        let move_ms = if subject.is_empty() {
            f64::NAN
        } else {
            median_ms(3, || {
                // A fresh session per sample: the second move on one session
                // measures a session that already holds staged content, which
                // is a different and easier question than the first move does.
                let doc = pdfcer_model::document::Document::load(&path).expect("it loaded");
                let mut session = pdfcer_core::edit::EditSession::new(doc);
                let _ = session.objects_mut().move_objects(0, &subject, 1.0, 1.0);
            })
        };

        println!("\n=== {label} ===");
        println!("  {:<28} {:>9.1} ms", "Document::load", load_ms);
        println!(
            "  {:<28} {:>9.1} ms",
            "EditSession::new (+load)", session_ms
        );
        println!("  {:<28} {:>9.3} ms", "EditSession::view", view_ms);
        println!("  {:<28} {:>9.1} ms", "decompose_page", decompose_ms);
        println!(
            "  {:<28} {:>9.1} ms",
            "move_objects (+load+session)", move_ms
        );
        println!("  (pages: {})", doc_page_count(&doc));
        measured += 1;
    }

    assert!(
        measured > 0,
        "nothing was measured at all — both documents were missing, so this run told you \
         NOTHING about the program. A test that can only report one outcome cannot detect the \
         thing it was added to detect."
    );
}

/// How many pages, for the header line.
fn doc_page_count(doc: &pdfcer_model::document::Document) -> usize {
    pdfcer_model::page_tree::pages(doc).map_or(0, |p| p.len())
}
