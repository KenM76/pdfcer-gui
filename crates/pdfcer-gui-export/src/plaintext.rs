//! # `text` — the words on one or more pages written out as a plain text file

use crate::text::export_text as t;
use pdfcer_gui_base::diag::trace;
use pdfcer_gui_base::editdisclosure;
use pdfcer_gui_base::exporttext::{self, Assembled, TextExportPlan};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_text::block_layout::LayoutDiagnostics;
use pdfcer_text::text_extract::ExtractedText;

use crate::ExportDoc;

/// The pages in the plan's order, one-based, with the extraction they came
/// from and, for reading order, its layout counters.
struct Ordered {
    /// One-based page numbers: the only consumers are operator sentences and
    /// marker lines, and a conversion done at each point of display is one
    /// that gets forgotten at one of them.
    pages: Vec<(usize, String)>,
    extracted: ExtractedText,
    layout: Option<LayoutDiagnostics>,
}

/// **Write the words on one or more pages out as a plain text file.**
pub fn text(doc: &mut ExportDoc<'_>, plan: &TextExportPlan) {
    if plan.pages.is_empty() {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-text-declined reason=no-pages".to_owned()
        });
        editdisclosure::record_note(doc.edit_epoch, t::no_pages().to_owned());
        return;
    }
    let Some(ordered) = extract(doc, plan) else {
        return;
    };
    let assembled = exporttext::assemble(&ordered.pages, plan.separator);
    // The refusal comes before the picker: an empty file is never offered.
    if assembled.characters == 0 {
        refuse_empty(doc.edit_epoch, &ordered);
        return;
    }

    let suggested = exporttext::suggested_path(&doc.path);
    let Some(target) = doc.save_path(&suggested, t::save_dialog_title()) else {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-text-cancelled".to_owned()
        });
        return;
    };
    let bytes = exporttext::encode(&assembled.text, plan);
    match std::fs::write(&target, &bytes) {
        Ok(()) => {
            trace_written(plan, &ordered, &assembled, bytes.len());
            let shown = target.display().to_string();
            let notes = receipt(plan, &ordered, &assembled, &shown);
            editdisclosure::record_notes(doc.edit_epoch, notes);
        }
        Err(error) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-text-failed reason=write detail={error}")
            });
            editdisclosure::record_note(doc.edit_epoch, t::export_failed(&error.to_string()));
        }
    }
}

/// Extract the plan's pages and put them in its order; `None` after recording
/// the failure.
///
/// Through the settings funnel, never `ExtractOptions::default()`: the
/// operator's word-gap and `/ActualText` settings decide what the exported
/// string SAYS, and a file that disagreed with the clipboard would be two
/// answers.
fn extract(doc: &OpenDoc, plan: &TextExportPlan) -> Option<Ordered> {
    let options = doc
        .settings
        .extract_options()
        .with_ocr_layer(plan.ocr_layer);
    let extracted = match pdfcer_text::text_extract::extract_pages_view(
        &doc.session.view(),
        &plan.pages,
        &options,
    ) {
        Ok(extracted) => extracted,
        Err(error) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-text-failed reason=extract detail={error}")
            });
            editdisclosure::record_note(doc.edit_epoch, t::extract_failed(&error.to_string()));
            return None;
        }
    };
    Some(match plan.order {
        pdfcer_gui_prefs::exportoptions::TextOrder::AsDrawn => Ordered {
            pages: extracted
                .pages
                .iter()
                .map(|page| (page.page_index.saturating_add(1), page.plain_text()))
                .collect(),
            extracted,
            layout: None,
        },
        pdfcer_gui_prefs::exportoptions::TextOrder::Reading => {
            let (pages, layout) = reading_order(&doc.pages, extracted);
            let pdfcer_text::block_layout::DocumentLayout {
                text, diagnostics, ..
            } = layout;
            Ordered {
                pages,
                extracted: text,
                layout: Some(diagnostics),
            }
        }
    })
}

/// The refusal for pages with no words at all.
///
/// The counters that change what "no text" MEANS are appended to the refusal
/// rather than replacing it: a document of scans and a document of
/// Identity-H-without-ToUnicode both come out empty, and they need different
/// things done to them.
fn refuse_empty(epoch: u64, ordered: &Ordered) {
    trace(|| {
        format!(
            "export-text-refused reason=no-text pages={} unreadable={}", // ui-text-exempt: diagnostic trace
            ordered.pages.len(),
            ordered.extracted.diagnostics.pages_unreadable
        )
    });
    let mut notes = vec![t::no_text_at_all(ordered.pages.len())];
    notes.extend(honesty_notes(&ordered.extracted.diagnostics));
    editdisclosure::record_notes(epoch, notes);
}

/// The `export-text` line for a written file.
fn trace_written(plan: &TextExportPlan, ordered: &Ordered, assembled: &Assembled, bytes: usize) {
    let layout = ordered.layout.as_ref();
    trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-text pages={} chars={} bytes={bytes} empty={} separator={:?} \
             bom={} crlf={:?} order={} inferred={} left_out={} recognised={}",
            ordered.pages.len(),
            assembled.characters,
            assembled.empty_pages.len(),
            plan.separator,
            u8::from(plan.byte_order_mark),
            plan.line_endings,
            pdfcer_gui_prefs::prefs::exporting::text_order_key(plan.order),
            layout.map_or(0, |d| d.inferred()),
            layout.map_or(0, running_left_out),
            exporttext::ocr_layer_key(plan.ocr_layer),
        )
    });
}

/// The written file's receipt: the file first (`record_notes`' rule, the
/// sentence read if only one is), then departures from the clipboard's own
/// bytes and the counters, each only when it happened.
fn receipt(
    plan: &TextExportPlan,
    ordered: &Ordered,
    assembled: &Assembled,
    shown: &str,
) -> Vec<String> {
    let mut notes = vec![t::wrote(shown, ordered.pages.len(), assembled.characters)];
    notes.extend(t::wrote_with(
        plan.byte_order_mark,
        matches!(
            plan.line_endings,
            pdfcer_gui_prefs::exportoptions::LineEndings::Windows
        ),
    ));
    notes.extend(t::recognised_receipt(plan.ocr_layer));
    if assembled.markers_added > 0 {
        notes.push(t::marker_lines_added(assembled.markers_added));
    }
    if !assembled.empty_pages.is_empty() {
        notes.push(t::pages_without_text(&assembled.empty_pages));
    }
    if let Some(diagnostics) = &ordered.layout {
        let left_out = running_left_out(diagnostics);
        if left_out > 0 {
            notes.push(t::running_text_left_out(left_out));
        }
        if diagnostics.inferred() > 0 || diagnostics.multi_column_pages > 0 {
            notes.push(t::reading_order_inferred(
                diagnostics.inferred(),
                diagnostics.multi_column_pages,
            ));
        }
    }
    notes.extend(honesty_notes(&ordered.extracted.diagnostics));
    notes
}

/// Each extracted page in `block_layout` reading order: one block per line,
/// a blank line between blocks, running headers, footers and page numbers
/// left out. Pairs with one-based page numbers, as `assemble` expects.
fn reading_order(
    pages: &[pdfcer_model::page_tree::Page],
    extracted: pdfcer_text::text_extract::ExtractedText,
) -> (
    Vec<(usize, String)>,
    pdfcer_text::block_layout::DocumentLayout,
) {
    use pdfcer_text::block_layout::{self, BlockKind, LayoutOptions, PageGeometry};

    // Geometry per EXTRACTED page, by its own index: `layout_text` pairs
    // `geometry[i]` with `text.pages[i]`, and the export may skip pages.
    let geometry: Vec<PageGeometry> = extracted
        .pages
        .iter()
        .map(|page| {
            pages.get(page.page_index).map_or(
                PageGeometry::new(
                    pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, 612.0, 792.0),
                    0,
                ),
                |page| PageGeometry::new(page.crop_box, page.rotate),
            )
        })
        .collect();
    let layout = block_layout::layout_text(extracted, &geometry, &LayoutOptions::default());
    let text = layout
        .pages
        .iter()
        .map(|page| {
            let blocks: Vec<String> = page
                .blocks
                .iter()
                .filter(|block| {
                    !matches!(
                        block.kind,
                        BlockKind::RunningHeader | BlockKind::RunningFooter | BlockKind::PageNumber
                    )
                })
                .map(|block| block.text(page))
                .collect();
            (page.page_index.saturating_add(1), blocks.join("\n\n"))
        })
        .collect();
    (text, layout)
}

/// How many blocks reading order left out as running text.
fn running_left_out(diagnostics: &pdfcer_text::block_layout::LayoutDiagnostics) -> usize {
    diagnostics
        .running_headers
        .saturating_add(diagnostics.running_footers)
        .saturating_add(diagnostics.page_numbers)
}

/// The four counters from `TextDiagnostics` that change what an operator
/// should do next, worded — or nothing, when all four are zero.
pub fn honesty_notes(diagnostics: &pdfcer_text::text_extract::TextDiagnostics) -> Vec<String> {
    use crate::text::export_text as t;

    let mut notes = Vec::new();
    let unreadable_fonts = diagnostics
        .identity_fonts_without_to_unicode
        .saturating_add(diagnostics.type3_fonts_without_to_unicode);
    if unreadable_fonts > 0 {
        notes.push(t::unreadable_fonts(
            diagnostics.identity_fonts_without_to_unicode,
            diagnostics.type3_fonts_without_to_unicode,
        ));
    }
    if diagnostics.ladder_failures > 0 {
        notes.push(t::undecodable_characters(
            diagnostics.ladder_failures,
            diagnostics.codes_total,
        ));
    }
    // The fourth counter — read this helper's header before adding a fifth.
    // It earns its place on the same test the other three pass: a Type 3 font
    // may omit its own `/Resources` and inherit the page's (§7.8.3), so a page
    // pdfcer had to assume an empty set for is a candidate explanation for text
    // that came out short. Without it, that export is indistinguishable from a
    // scan.
    if diagnostics.pages_resources_defaulted > 0 {
        notes.push(t::pages_resources_defaulted(
            usize::try_from(diagnostics.pages_resources_defaulted).unwrap_or(usize::MAX),
        ));
    }
    if diagnostics.pages_unreadable > 0 {
        // `usize` for the sentence: the counter is a `u64` because a document
        // may be arbitrarily long, and a page count that does not fit a `usize`
        // is a document that could not have been opened.
        notes.push(t::pages_unreadable(
            usize::try_from(diagnostics.pages_unreadable).unwrap_or(usize::MAX),
        ));
    }
    notes
}
