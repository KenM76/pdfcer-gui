//! # `actions::merge` — **Combine several PDFs into one new file**
//!
//! `OPERATOR_REQUESTS.md` row **O68**, in the operator's words:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/actions/merge.md`.

use std::path::{Path, PathBuf};

use pdfcer_core::pageops::AssembleReport;
use pdfcer_gui_base::opendoc::Status;

/// **Combine `sources`, in order, into a new document at `target`.**
pub fn write_merge(status: &Status, sources: &[PathBuf], target: &Path) {
    use pdfcer_model::document::Document;

    // The revision the sentence is stamped with, or `None` with nothing open.
    // Both status-row channels take an `&OpenDoc`, so a merge run from an empty
    // window reports only to the trace; closing that needs a document-free
    // disclosure slot in the status row, not a change here.
    let epoch = match status {
        Status::Open(doc) => Some(doc.edit_epoch),
        _ => None,
    };
    let say = |note: String| {
        if let Some(epoch) = epoch {
            pdfcer_gui_base::editdisclosure::record_note(epoch, note);
        }
    };

    if sources.is_empty() {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "merge-files-declined reason=no-sources".to_owned()
        });
        return;
    }

    // 1. Open every source. Held in a `Vec` for the whole call because a
    //    `DocumentView` borrows the `Document` it came from, so the documents
    //    have to outlive the views — which is why this is two loops rather
    //    than one `map`.
    let Some(documents) = load_sources(sources, &say) else {
        return;
    };

    let views: Vec<_> = documents.iter().map(Document::view).collect();

    // 2. The titles and the file names.
    let (titles, files) = titles_and_files(sources);

    // 3. The merge itself.
    let (bytes, report) = match pdfcer_core::pageops::merge(&views, &titles, &files) {
        Ok(pair) => pair,
        Err(error) => {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "merge-files-failed n={} detail={error}",
                    sources.len()
                )
            });
            say(crate::text::merge::failed().to_owned());
            return;
        }
    };

    // 4. The write.
    if let Err(error) = std::fs::write(target, &bytes) {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "merge-files-failed path={target:?} bytes={} detail={error}",
                bytes.len()
            )
        });
        say(crate::text::merge::failed().to_owned());
        return;
    }

    trace_merged(target, sources.len(), bytes.len(), &report);

    // 5. The disclosure, off-canvas. See this module's header on rule 4: the
    //    page view of the open document is untouched by a merge and must
    //    remain so, and what the operator is owed is a sentence rather than a
    //    mark on a page that has nothing to do with the file just written.
    say(merged_note(sources.len(), &report));
}

/// Every source opened, in order; `None` (traced and said) at the first that
/// will not open.
fn load_sources(
    sources: &[PathBuf],
    say: &dyn Fn(String),
) -> Option<Vec<pdfcer_model::document::Document>> {
    use pdfcer_model::document::Document;

    let mut documents: Vec<Document> = Vec::with_capacity(sources.len());
    for path in sources {
        match Document::load(path) {
            Ok(doc) => documents.push(doc),
            Err(error) => {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        "merge-files-failed path={path:?} detail={error}"
                    )
                });
                // The whole merge stops rather than the unreadable source
                // being skipped. A combine that silently produced a document
                // missing one of the files the operator chose is the worst
                // available outcome: it succeeds, it writes, and the loss is
                // invisible until somebody counts the pages.
                say(crate::text::merge::failed_source(path));
                return None;
            }
        }
    }

    Some(documents)
}

/// Per-source bookmark titles and the file names cross-file bookmarks are
/// matched against.
fn titles_and_files(sources: &[PathBuf]) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    // The titles, which are what make per-source bookmarks appear.
    //
    // `OutlinePolicy::PerSource` fires only when `titles` is non-empty, so
    // supplying these is not cosmetic — it is the difference between a combined
    // document with a top-level bookmark per source and one with no outline at
    // all. The file **stem** rather than the full name, because the extension
    // in a bookmark title is noise.
    let titles = names(sources, Path::file_stem);

    // The FILE NAMES, a different list from the titles above: these are what
    // re-point a cross-file bookmark.
    //
    // A bookmark in one source that opens another of the files being merged is
    // repointed at that file's pages inside the combined document, and
    // `AssembleReport::outline_items_relinked` counts how many. Passing `&[]`
    // here compiles and drops every such bookmark silently, so this argument is
    // load-bearing rather than decorative.
    //
    // The full file NAME, not the stem: it is matched against a `/Launch` or
    // `/GoToR` file specification written by whoever authored the bookmark, and
    // that specification carries the extension.
    let files = names(sources, Path::file_name);

    (titles, files)
}

/// One byte string per source: the part of its path `part` picks.
fn names(sources: &[PathBuf], part: fn(&Path) -> Option<&std::ffi::OsStr>) -> Vec<Vec<u8>> {
    sources
        .iter()
        .map(|p| {
            part(p)
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
                .into_bytes()
        })
        .collect()
}

/// The `merge-files` trace line for a written merge.
fn trace_merged(target: &Path, sources: usize, bytes: usize, report: &AssembleReport) {
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            //
            // `sources=` beside `pages=` for the reason `extract`'s line gives
            // about the ink trail: a build that combined the wrong set — two
            // files where three were chosen — writes a perfectly good PDF, and
            // these two fields are the only things in the line that would
            // differ. `path` is Debug-quoted so a Windows path with a space in
            // it cannot make every field after it unreadable.
            "merge-files path={target:?} sources={} pages={} bytes={} ce_dims_carried={} ce_dims_as_lines={} ce_groups_carried={} ce_groups_matched={} ce_groups_renamed={}",
            sources,
            report.pages,
            bytes,
            report.ce_dimensions_carried,
            report.ce_dimensions_as_lines.iter().sum::<usize>(),
            report.ce_dimension_groups_carried,
            report.ce_dimension_groups_matched,
            report.ce_dimension_groups_renamed,
        )
    });
}

/// The off-canvas sentence for a written merge.
fn merged_note(sources: usize, report: &AssembleReport) -> String {
    let mut note = crate::text::merge::merged(sources, report.pages, report.page_label_ranges);
    if let Some(links) = crate::text::structlinks::repointed(
        report.structure_links_to_pages,
        report.structure_links_to_first_page,
        0,
        report.struct_tree_dropped,
    ) {
        note.push(' ');
        note.push_str(&links);
    }
    if let Some(ce) = crate::text::cedimcopy::copied(&report.into()) {
        note.push(' ');
        note.push_str(&ce);
    }
    note
}
