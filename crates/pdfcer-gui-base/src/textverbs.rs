//! # `textverbs` — the verbs that re-shape a page's own text
//!
//! Every variant here has the page's existing text as its subject: the caret
//! commit, the free-text commit, the restyle and the reflow.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/textverbs.md`.

/// The verbs that re-shape a page's own text.
#[derive(Debug, Clone, PartialEq)]
pub enum TextAction {
    /// **Re-wrap a paragraph to its own box.** `OPERATOR_REQUESTS.md`
    /// **O54**.
    ///
    /// Raised by `edit.reflow_block` and by nothing else. It accumulates like
    /// its neighbours — see this module's header, and the test that keeps that
    /// claim honest.
    ///
    /// It carries a **block** index, not a run, and the index is numbered in
    /// the engine's *relaxed* recognition — `reflow_recognition_options()`, the
    /// list `reflow_block` itself builds — never the caret's default one. The
    /// two recognitions group the same page's runs into different numbers of
    /// paragraphs, so passing a default-recognition index here re-wraps the
    /// wrong paragraph. The mapping is made in exactly one place,
    /// `canvas::textedit::reflow::block_of_run`; do not re-derive it.
    Reflow {
        /// The 0-based page.
        page: usize,
        /// Which paragraph on it.
        block: usize,
        /// The column to wrap to, in points; `None` keeps the block's own.
        width: Option<f64>,
    },
    /// **Enter was pressed where a line break cannot go**, and why —
    /// `OPERATOR_REQUESTS.md` **O127**, defect 2.
    ///
    /// Raised by `canvas::textedit::edits` when the caret's line could not be
    /// opened into its paragraph, and by nothing else. It changes **no
    /// document**: it exists solely to carry a sentence from a keystroke
    /// handler to the status bar.
    ///
    /// # Why a keystroke needs an `Action` to say something
    ///
    /// Because of a module boundary that is worth keeping. `pdfcer_gui_statusbar::decline`
    /// is `pub(super)` inside `pdfcer_gui::app`, with its own note saying why:
    ///
    /// > *"a decline is written by the one dispatcher and read by the one
    /// > bar."*
    ///
    /// `canvas::textedit::keys` is neither, and widening that visibility so a
    /// keystroke could reach the store directly would trade a real invariant
    /// for two saved lines. An `Action` is the channel this shell already has
    /// for *"something in the canvas happened and `pdfcer_gui::app` must react"* —
    /// the same one every commit, every markup and every move travels on.
    ///
    /// It carries the cause only; the sentence is in the catalog.
    EnterCannotSplit(crate::text::textedit::EnterRefusal),
    /// **Replace a paragraph's whole text**: the commit of a draft Enter
    /// opened on a line's paragraph (`EditSession::edit_block_text`). `block`
    /// is numbered in `reflow_recognition_options()`, as for [`Self::Reflow`];
    /// `run` is the line the draft was opened from, which names the refusal.
    CommitBlock {
        /// The 0-based page.
        page: usize,
        /// The run the draft was opened from.
        run: usize,
        /// Which paragraph.
        block: usize,
        /// Its new text; `\n` is a paragraph break.
        text: String,
    },
    /// **Replace a recognised paragraph's words**
    /// (`EditSession::edit_recognised_block_text`): unchanged words stay
    /// where they are, each changed word is fitted to the box of the word it
    /// replaces. `block` is numbered among the page's recognised text only.
    CommitRecognised {
        /// The 0-based page.
        page: usize,
        /// Which recognised paragraph.
        block: usize,
        /// Its new text; line breaks mean nothing.
        text: String,
    },
    /// **A key was pressed that the caret's run cannot spell** — the
    /// pre-commit half of `OPERATOR_REQUESTS.md` **O140/O141**, 2026-09-09.
    ///
    /// Raised by `canvas::textedit::keys` when
    /// `canvas::textedit::repertoire::sieve` drops a character, and by nothing
    /// else. Like [`Self::EnterCannotSplit`] it changes **no document**: the
    /// keystroke has already been declined by the time this is raised, and this
    /// exists solely to carry the sentence — and the offer — across the
    /// `pdfcer_gui::app` boundary. The same module-visibility argument applies
    /// verbatim; see that variant's docs.
    ///
    /// # Why this one carries fields when its neighbour carries none
    ///
    /// Because there are two surfaces to feed, not one. The status bar gets a
    /// sentence that names the character; `panels::properties::refusedchar`
    /// gets the character *and* the face it was refused against, and offers the
    /// faces that could type it. `EnterCannotSplit` has a sentence to say and no
    /// panel to feed, so it carries only its cause.
    ///
    /// `base_font` is the run's `/BaseFont` — the font's own name, `SUBSET+…`
    /// tag and all — because that is what the chooser is replacing and what its
    /// candidate list is measured against. It is **not** the `/Resources /Font`
    /// key.
    ///
    /// # The one thing this variant must never become
    ///
    /// A mark on the page. The draft is left alive and the text in it renders
    /// exactly as it did before the refused key — no red, no strike, no
    /// placeholder glyph, nothing standing in for the character that did not
    /// arrive. **R8b rule 4**: applied content renders as saved content will,
    /// and the disclosure lives off-canvas. What the operator sees is that the
    /// letter did not appear and a sentence in the bar saying why, which is the
    /// same shape every other refusal in this shell takes.
    KeyRefused {
        /// The 0-based page the draft is on.
        page: usize,
        /// The run the caret is in — the same index the repertoire was measured
        /// for, so the offer and the measurement cannot disagree.
        run: usize,
        /// The first character the run's font cannot spell.
        character: char,
        /// Whether the font draws `character` with more than one code
        /// (`RunRepertoire::ambiguous`) rather than lacks it.
        two_ways: bool,
        /// The run's `/BaseFont`, which is the face the offer replaces.
        base_font: String,
    },
    /// **Set the alignment of whole paragraphs** — `OPERATOR_REQUESTS.md`
    /// O271. Each block is re-laid by the engine's block reflow with the given
    /// alignment; block indices are numbered as for [`Self::Reflow`] and come
    /// from `canvas::textedit::reflow::blocks_of_runs`.
    Align {
        /// The 0-based page.
        page: usize,
        /// The paragraphs, in the relaxed recognition's numbering.
        blocks: Vec<usize>,
        /// The alignment wanted.
        alignment: pdfcer_core::text_edit::BlockAlignment,
    },
    /// **Restyle a character range** — O273. `from..to` is in page-text
    /// positions as extracted when the gesture was made; `expected` is the text
    /// they covered then. Apply re-extracts and declines if the range no longer
    /// reads `expected`, so a stale range never restyles the wrong letters.
    SpanStyle {
        /// The 0-based page.
        page: usize,
        /// The range's start, inclusive.
        from: pdfcer_core::text_edit::TextPosition,
        /// The range's end, exclusive.
        to: pdfcer_core::text_edit::TextPosition,
        /// The characters the range covered when the gesture was made.
        expected: String,
        /// What to change.
        change: crate::editactions::StyleChange,
    },
    /// **Underline or strike a character range** — O273. The line is
    /// drawn as page content under the glyphs' quads, computed at apply time
    /// from a fresh extraction; it does not move with the text.
    Decorate {
        /// The 0-based page.
        page: usize,
        /// The range's start, inclusive.
        from: pdfcer_core::text_edit::TextPosition,
        /// The range's end, exclusive.
        to: pdfcer_core::text_edit::TextPosition,
        /// The characters the range covered when the gesture was made.
        expected: String,
        /// Which line.
        kind: Decoration,
    },
}

/// The two drawn text decorations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decoration {
    /// A line under the baseline.
    Underline,
    /// A line through the middle of the letters.
    Strikethrough,
}

#[cfg(test)]
mod tests {
    //! The header's load-bearing claim, made falsifiable.
    //!
    //! This module exists for one assertion, because the claim is about a
    //! branch dependency: prose here cannot notice the engine changing, and a
    //! test run against the pinned engine can.

    /// **Add, then reflow: the engine composes them, and the added run
    /// survives.**
    #[test]
    fn the_three_text_verbs_compose() {
        use pdfcer_core::text_edit::{AddTextRequest, ReflowRequest};

        const ADDED: &str = "composition probe";

        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/paragraph.pdf");
        let doc = pdfcer_model::document::Document::load(std::path::Path::new(path))
            .expect("fixtures/paragraph.pdf must load");
        let mut session = pdfcer_core::edit::EditSession::new(doc);

        // --- 1. add a run, which creates the extra content stream -----------
        let add = AddTextRequest::new(0, (72.0, 72.0), ADDED);
        session
            .text_mut()
            .add_text(&add)
            .expect("adding a 12-pt Helvetica run to a plain fixture must be accepted");

        // --- 2. reflow the fixture's one paragraph, same session -------------
        let reflow = session.text_mut().reflow_block(0, 0, &ReflowRequest::new());
        let report = match reflow {
            Ok(report) => report,
            Err(e) => panic!(
                "THE GUARD IS BACK, or a new one is. `reflow_block` refused a page that had \
                 text added to it this session: {e}\n\
                 \n\
                 This is the exact behaviour `request_G015` had removed at engine 025d703d, and \
                 the module header above states its absence as a property of the program. If \
                 the engine has deliberately reinstated it, this test and that header are what \
                 must change — together, and with the pin named."
            ),
        };

        // --- 3. the added run must still be on the page ---------------------
        //
        // Read back through the session's own view rather than a saved file:
        // the claim is about what the operator sees in an unsaved session,
        // which is where the loss would have happened.
        let view = session.view();
        let pages = pdfcer_model::page_tree::pages_in(&view).expect("a page tree");
        let text = pdfcer_text::text_extract::extract_page_view(
            &view,
            &pages[0],
            0,
            &pdfcer_text::text_extract::ExtractOptions::default(),
        )
        .expect("the page must still extract after a reflow");
        let survived = text.runs.iter().any(|r| r.text.contains(ADDED));
        assert!(
            survived,
            "SILENT DATA LOSS. The reflow was ACCEPTED (lines {} -> {}) and the run added \
             before it is no longer on the page. That is the failure the removed guard \
             existed to prevent, and it is worse than the refusal: nothing told the \
             operator. Runs now on the page: {:?}",
            report.lines_before,
            report.lines_after,
            text.runs
                .iter()
                .map(|r| r.text.as_str())
                .collect::<Vec<_>>()
        );
    }
}
