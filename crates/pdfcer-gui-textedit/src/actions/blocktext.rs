//! # `actions::blocktext` — committing a paragraph's whole text
//!
//! The body of `TextAction::CommitBlock`: one `EditSession::edit_block_text`,
//! one undo entry, through the edit funnel. A refusal is worded by the
//! family it belongs to — a text refusal as a caret commit's, a block refusal
//! as a reflow's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/actions/blocktext.md`.

use pdfcer_core::text_edit::BlockEditError;

use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

use super::Host;

/// Replace paragraph `block` on `page` with `text`, opened from line `run`.
pub fn commit(
    host: Host,
    doc: &mut OpenDoc,
    page: usize,
    (run, block): (usize, usize),
    text: &str,
) {
    let options = crate::promote::options(doc);
    host.block.run(doc, "edit-block-text", page, 1, |session| {
        session
            .text_mut()
            .edit_block_text(page, block, text, &options)
            .inspect_err(|error| match error {
                BlockEditError::Text(e) => {
                    (host.edit_text_refused)(page, run, true, e);
                }
                BlockEditError::Block(e) => {
                    (host.block.decline)(Declined::Reflow(crate::textstyle::reflow_refusal(e)));
                }
                // The funnel's generic refusal stands.
                _ => {}
            })
            .map(|report| {
                let paragraphs = text.split('\n').count();
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "edit-block-text-applied page={page} block={block} lines={}->{} \
                         paragraphs={paragraphs} glyphs_added={}",
                        report.lines_before,
                        report.lines_after,
                        report.glyphs_added.len()
                    )
                });
                report.disclosures
            })
    });
}

/// Rewrite recognised paragraph `block` on `page` as `text`, word by word.
pub fn commit_recognised(host: Host, doc: &mut OpenDoc, page: usize, block: usize, text: &str) {
    let options = crate::promote::options(doc).edit;
    host.block
        .run(doc, "edit-recognised-text", page, 1, |session| {
            session
                .text_mut()
                .edit_recognised_block_text(page, block, text, &options)
                .inspect_err(|error| match error {
                    BlockEditError::Text(e) => {
                        (host.edit_text_refused)(page, 0, true, e);
                    }
                    BlockEditError::Block(e) => {
                        (host.block.decline)(Declined::Reflow(crate::textstyle::reflow_refusal(e)));
                    }
                    _ => {}
                })
                .map(|report| {
                    crate::diag::trace(|| {
                        // ui-text-exempt: diagnostic trace, never displayed
                        format!(
                            "edit-recognised-text-applied page={page} block={block} kept={} \
                         replaced={} deleted={} merged={} clamped={}",
                            report.words_kept,
                            report.words_replaced,
                            report.words_deleted,
                            report.words_merged,
                            report.fits.iter().filter(|f| f.clamped).count()
                        )
                    });
                    report.disclosures
                })
        });
}
