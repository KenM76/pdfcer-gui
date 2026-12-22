//! # `dxf` — each page's vector geometry as an ASCII DXF

use std::path::{Path, PathBuf};

use pdfcer_gui_base::editdisclosure;
use pdfcer_gui_base::opendoc::OpenDoc;

use crate::ExportDoc;

/// Write each page's vector geometry as an ASCII DXF: one page to the chosen
/// file, several to `<stem>_p<n>.dxf` beside it.
pub fn dxf(
    doc: &mut ExportDoc<'_>,
    pages: &[usize],
    options: &pdfcer_core::export::dxf::DxfOptions,
) {
    use pdfcer_gui_base::text::export_dxf as t;
    // Every page is decomposed before the picker and before any write: a page
    // that cannot be read declines the whole run, so the operator is never
    // asked where to put files that will not all arrive.
    let Some(models) = decompose_all(doc, pages) else {
        return;
    };
    let suggested = suggested_path(doc);
    let Some(chosen) = doc.save_path(&suggested, t::save_dialog_title()) else {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("export-dxf-cancelled pages={}", page_list(pages))
        });
        return;
    };
    let width = pages
        .iter()
        .map(|page| page.saturating_add(1).to_string().len())
        .max()
        .unwrap_or(1);
    let mut total = pdfcer_core::export::dxf::DxfOutcome::default();
    let mut written: Vec<PathBuf> = Vec::new();
    for (&page, model) in pages.iter().zip(&models) {
        let target = if pages.len() > 1 {
            dxf_page_path(&chosen, page, width)
        } else {
            chosen.clone()
        };
        let (text, outcome) = pdfcer_core::export::dxf::write_dxf(model, options);
        if let Err(error) = std::fs::write(&target, text.as_bytes()) {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-dxf-failed page={page} detail={error}")
            });
            let said = if written.is_empty() {
                t::export_failed(&error.to_string())
            } else {
                t::stopped_part_way(
                    page.saturating_add(1),
                    written.len(),
                    pages.len(),
                    &error.to_string(),
                )
            };
            editdisclosure::record_note(doc.edit_epoch, said);
            return;
        }
        trace_dxf_written(page, text.len(), &outcome, options, &target);
        add_outcome(&mut total, &outcome);
        written.push(target);
    }
    let notes = match written.as_slice() {
        [one] => t::exported(&one.display().to_string(), &total, options.units),
        [first, .., last] => t::exported_pages(
            written.len(),
            &first.display().to_string(),
            &last.display().to_string(),
            &total,
            options.units,
        ),
        [] => return,
    };
    // Through `record_edit_disclosure` because there is no edit to ride in on;
    // the list is joined because the slot holds one disclosure.
    editdisclosure::record_edit_disclosure(Some(editdisclosure::EditDisclosure {
        epoch: doc.edit_epoch,
        notes,
    }));
}

/// Every page in `pages` decomposed from the session's view (unsaved edits
/// included), or `None` with the refusal recorded.
fn decompose_all(doc: &OpenDoc, pages: &[usize]) -> Option<Vec<pdfcer_core::vector::PageObjects>> {
    if pages.is_empty() {
        // ui-text-exempt: diagnostic trace, never displayed
        pdfcer_gui_base::diag::trace(|| "export-dxf-declined reason=no-pages".to_owned());
        editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_base::text::export_image::no_pages().to_owned(),
        );
        return None;
    }
    let view = doc.session.view();
    let mut models = Vec::with_capacity(pages.len());
    for &page in pages {
        let decomposed = doc.pages.get(page).and_then(|target| {
            pdfcer_core::vector::decompose_page(
                &view,
                target,
                pdfcer_core::vector::Matrix::IDENTITY,
            )
            .ok()
        });
        let Some(model) = decomposed else {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-dxf-declined page={page} reason=no-decomposition")
            });
            editdisclosure::record_note(
                doc.edit_epoch,
                pdfcer_gui_base::text::export_dxf::no_geometry(page.saturating_add(1)),
            );
            return None;
        };
        models.push(model);
    }
    Some(models)
}

/// `<stem>_p<n>.dxf` beside `chosen`, `n` 1-based and zero-padded to `width`,
/// the widest page number in the run: the engine CLI's naming.
fn dxf_page_path(chosen: &Path, page: usize, width: usize) -> PathBuf {
    let stem = chosen
        .file_stem()
        .map_or_else(|| "export".to_owned(), |s| s.to_string_lossy().into_owned()); // ui-text-exempt: a fallback file name
    chosen.with_file_name(format!("{stem}_p{:0width$}.dxf", page.saturating_add(1))) // ui-text-exempt: a file name
}

/// `0,1,4`: 0-based pages as one trace field.
pub fn page_list(pages: &[usize]) -> String {
    pages
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// One page's success line.
fn trace_dxf_written(
    page: usize,
    bytes: usize,
    outcome: &pdfcer_core::export::dxf::DxfOutcome,
    options: &pdfcer_core::export::dxf::DxfOptions,
    target: &Path,
) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-dxf page={page} bytes={bytes} polylines={} circles={} arcs={} \
             splines={} skipped_text={} skipped_images={} unreadable_text={} \
             version={} splines_flattened={} units_undeclared={} path={}",
            outcome.polylines,
            outcome.circles,
            outcome.arcs,
            outcome.splines,
            outcome.skipped_text,
            outcome.skipped_images,
            outcome.unreadable_text,
            options.version.acadver(),
            outcome.splines_flattened,
            u8::from(outcome.units_undeclared),
            target.display()
        )
    });
}

/// Fold one page's counts into the run's.
fn add_outcome(
    total: &mut pdfcer_core::export::dxf::DxfOutcome,
    one: &pdfcer_core::export::dxf::DxfOutcome,
) {
    total.polylines += one.polylines;
    total.circles += one.circles;
    total.arcs += one.arcs;
    total.splines += one.splines;
    total.skipped_text += one.skipped_text;
    total.skipped_images += one.skipped_images;
    total.text_entities += one.text_entities;
    total.unreadable_text += one.unreadable_text;
    total.splines_flattened += one.splines_flattened;
    total.units_undeclared |= one.units_undeclared;
}

/// Where the save dialog opens, and what it calls the file.
fn suggested_path(doc: &OpenDoc) -> PathBuf {
    let mut path = doc.path.clone();
    let stem = path
        .file_stem()
        .map_or_else(|| "export".to_owned(), |s| s.to_string_lossy().into_owned());
    // **NOT `set_extension`, AND THE DIFFERENCE IS DATA LOSS.**
    //
    // The reasoning that makes `set_extension` look safe — *"a document called
    // `plan.rev2.pdf` has a stem of `plan.rev2`, and appending would produce
    // `plan.rev2.dxf` either way"* — is true in its first clause and does not
    // reach its conclusion. `Path::set_extension` replaces everything after
    // the **last** dot, and `plan.rev2` has one, so that call produces
    // **`plan.dxf`** and the revision is dropped.
    //
    // ⇒ Why that is a data-loss defect rather than a cosmetic one:
    // `plan.rev2.pdf` and `plan.rev3.pdf` would both suggest `plan.dxf`, so
    // exporting the second **overwrites the first**, in a save dialog whose
    // only warning is the operating system's generic "a file with that name
    // already exists". `.rev2` / `.rev3` is an ordinary CAD naming shape, and
    // the two files that collide are the two the operator is most likely to
    // want side by side. **A claim in a comment is not a test** — the test is
    // `imageexport::tests::a_dotted_document_name_keeps_its_revision`.
    //
    // `set_file_name` with the stem interpolated appends unconditionally. A
    // document with no extension at all still gains one, because the stem of
    // `plan` is `plan`.
    path.set_file_name(format!("{stem}.dxf")); // ui-text-exempt: a file extension, never displayed as prose
    path
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    /// The two suggested-name helpers, reduced to the part under test.
    fn named(document: &str, extension: &str) -> PathBuf {
        let mut path = Path::new(document).to_path_buf();
        let stem = path
            .file_stem()
            .map_or_else(|| "export".to_owned(), |s| s.to_string_lossy().into_owned());
        path.set_file_name(format!("{stem}.{extension}"));
        path
    }

    /// **A revision in the document's name survives the export.**
    #[test]
    fn a_dotted_document_name_keeps_its_revision() {
        assert_eq!(
            named("C:/d/plan.rev2.pdf", "dxf"),
            PathBuf::from("C:/d/plan.rev2.dxf"),
            "the revision must survive — `plan.rev2.pdf` and `plan.rev3.pdf` both suggesting \
             `plan.dxf` means the second export silently overwrites the first"
        );
        assert_eq!(
            named("C:/d/plan.rev2.pdf", "fdf"),
            PathBuf::from("C:/d/plan.rev2.fdf"),
            "the form-data export shares the defect and the fix"
        );
    }

    /// The ordinary case, and the one a document with no extension produces.
    #[test]
    fn an_ordinary_name_and_a_bare_one_both_gain_the_extension() {
        assert_eq!(
            named("C:/d/drawing.pdf", "dxf"),
            PathBuf::from("C:/d/drawing.dxf")
        );
        assert_eq!(named("C:/d/plan", "dxf"), PathBuf::from("C:/d/plan.dxf"));
    }

    /// Several pages are named `<stem>_p<n>.dxf`, 1-based, padded to the run's widest number.
    #[test]
    fn a_page_file_is_named_after_the_chosen_stem_and_its_page() {
        let chosen = Path::new("C:/d/plan.rev2.dxf");
        assert_eq!(
            super::dxf_page_path(chosen, 0, 1),
            PathBuf::from("C:/d/plan.rev2_p1.dxf")
        );
        assert_eq!(
            super::dxf_page_path(chosen, 8, 2),
            PathBuf::from("C:/d/plan.rev2_p09.dxf"),
            "padded so the files sort in page order"
        );
    }
}
