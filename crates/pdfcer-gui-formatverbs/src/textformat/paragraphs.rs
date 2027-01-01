//! The commands on whole paragraphs: the four alignments and line spacing.

use pdfcer_core::text_edit::BlockAlignment;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::status::TextStyleRefusal;
use pdfcer_gui_base::text::textedit::ReflowRefusal;
use pdfcer_gui_base::textverbs::TextAction;
use pdfcer_gui_decline as decline;
use pdfcer_gui_foundation::linespacing::{ParagraphChange, alignment_token};
use pdfcer_gui_textedit::{Anchor, Draft, paragraph};

/// The line-spacing command.
// ui-text-exempt: a registered command id, never displayed.
pub(super) const LINE_SPACING: &str = "format.line_spacing";

/// What `id` asks of whole paragraphs. Line spacing takes the choice its
/// control parked; with none parked there is nothing to do.
fn change_of(ctx: &egui::Context, id: &str) -> Option<ParagraphChange> {
    // ui-text-exempt: registered command ids, never displayed.
    Some(match id {
        "format.align_left" => ParagraphChange::Align(BlockAlignment::Left),
        "format.align_centre" => ParagraphChange::Align(BlockAlignment::Center),
        "format.align_right" => ParagraphChange::Align(BlockAlignment::Right),
        "format.align_justify" => ParagraphChange::Align(BlockAlignment::Justified),
        LINE_SPACING => ParagraphChange::Spacing(paragraph::take_parked(ctx)?),
        _ => return None,
    })
}

/// Route `id` when it is one of this file's; `false` when it is not.
pub(super) fn dispatch(
    ctx: &egui::Context,
    doc: &OpenDoc,
    id: &str,
    actions: &mut Vec<Action>,
) -> bool {
    match change_of(ctx, id) {
        Some(change) => change_paragraphs(ctx, doc, id, change, actions),
        None => return id == LINE_SPACING,
    }
    true
}

/// The runs a press acts on: the open draft's, the sweep's, or the selected
/// object's. The flag says a draft has to be closed first. `None` when there
/// are none, once the reason is on the status line.
fn runs_meant(ctx: &egui::Context, doc: &OpenDoc, id: &str) -> Option<(usize, Vec<usize>, bool)> {
    match pdfcer_gui_textedit::read(ctx) {
        Some(Draft {
            anchor: Anchor::Run { run, .. } | Anchor::Block { run, .. },
            page,
            ..
        }) => return Some((page, vec![run], true)),
        Some(_) => {
            super::refuse(id, TextStyleRefusal::NewText);
            return None;
        }
        None => {}
    }
    let live = doc
        .text_selection
        .as_ref()
        .filter(|s| s.live(doc.edit_epoch) && !s.is_empty());
    if let Some(selection) = live {
        return Some((selection.page, selection.runs(doc.edit_epoch), false));
    }
    let operand = pdfcer_gui_textedit::operand::resolve(doc);
    if operand.is_none() {
        decline::record_reflow(ReflowRefusal::NeedsCaret);
    }
    operand.map(|operand| (operand.page, operand.runs, false))
}

/// Change the caret's paragraph, or every paragraph the selection touches.
fn change_paragraphs(
    ctx: &egui::Context,
    doc: &OpenDoc,
    id: &str,
    change: ParagraphChange,
    actions: &mut Vec<Action>,
) {
    let Some((page, runs, draft)) = runs_meant(ctx, doc, id) else {
        return;
    };
    let blocks = pdfcer_gui_textedit::reflow::blocks_of_runs(doc, page, &runs);
    if blocks.is_empty() {
        decline::record_reflow(ReflowRefusal::NoBlock);
        return;
    }
    if draft {
        pdfcer_gui_textedit::settle(ctx, actions);
    }
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        match change {
            ParagraphChange::Align(alignment) => format!(
                "text-align-resolved page={page} alignment={} blocks={blocks:?}",
                alignment_token(alignment)
            ),
            ParagraphChange::Spacing(spacing) => format!(
                "text-spacing-resolved page={page} spacing={} blocks={blocks:?}",
                spacing.token()
            ),
        }
    });
    actions.push(Action::Text(TextAction::Paragraphs {
        page,
        blocks,
        change,
    }));
}

#[cfg(test)]
mod tests {
    use pdfcer_core::edit::EditSession;
    use pdfcer_core::text_edit::TextPosition;
    use pdfcer_gui_canvas::textsel::{self, PageContext};
    use pdfcer_gui_foundation::linespacing::LineSpacing;
    use pdfcer_model::{document::Document, page_tree};

    use super::*;

    /// The fixture paragraph with a few letters of it selected.
    fn swept() -> OpenDoc {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/paragraph.pdf");
        let document = Document::load(&path).expect("the fixture loads");
        let pages = page_tree::pages(&document).expect("pages");
        let mut doc = OpenDoc::new("page.pdf".into(), EditSession::new(document), pages);
        let selection = {
            let text = doc.provenance_page_text(0).expect("text");
            let page = PageContext::new(&text, &doc.pages[0], 0, doc.edit_epoch);
            textsel::span(&page, TextPosition::new(0, 0), TextPosition::new(0, 3)).expect("span")
        };
        doc.text_selection = Some(selection);
        doc
    }

    /// The parked choice reaches the swept paragraph once; the command alone,
    /// with no choice made, changes nothing.
    #[test]
    fn a_parked_spacing_is_asked_of_the_swept_paragraph_once() {
        let (ctx, doc) = (egui::Context::default(), swept());
        let mut actions = Vec::new();
        paragraph::park(&ctx, LineSpacing::Multiple(1.5));
        assert!(dispatch(&ctx, &doc, LINE_SPACING, &mut actions));
        assert!(dispatch(&ctx, &doc, LINE_SPACING, &mut actions));
        let [
            Action::Text(TextAction::Paragraphs {
                page,
                blocks,
                change,
            }),
        ] = &actions[..]
        else {
            panic!("one action"); // ui-text-exempt: test panic, never displayed
        };
        assert_eq!((*page, &blocks[..]), (0, &[0][..]));
        assert_eq!(
            *change,
            ParagraphChange::Spacing(LineSpacing::Multiple(1.5))
        );
    }
}
