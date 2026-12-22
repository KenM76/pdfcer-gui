//! # `tables` — the tables on one or more pages written as CSV or a workbook
//!
//! Takes the tables a tagged PDF states when its tree is followed
//! (`pdfcer_gui_base::taggedexport`), else runs
//! `pdfcer_core::table_detect::detect_tables_in_pages` on the plan's pages,
//! and writes one CSV per table or one workbook through the engine's Excel and
//! OpenDocument writers, with the plan's sheet grouping and number reading.
//! Every inference (an aligned table, a guessed header, a merged cell, a cell
//! written as a number) is counted in the receipt, off-canvas (R8b).

use std::path::{Path, PathBuf};

use pdfcer_core::export::ods::{self, OdsOptions};
use pdfcer_core::export::xlsx::{self, XlsxOptions};
use pdfcer_core::table_detect::{
    self, BoundarySource, HeaderEvidence, Table, TableCell, TableOptions,
};
use pdfcer_gui_base::diag::trace;
use pdfcer_gui_base::editdisclosure;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_gui_base::tableexport::{self, CellSpec, Grid, TableExportPlan, TableFormat};
use pdfcer_gui_base::taggedexport::{self as tagged, Structured};
use pdfcer_gui_base::text::export_tables as t;

use crate::ExportDoc;

/// One table ready to write: its name parts and its grid.
struct Named {
    /// 1-based page number.
    page: usize,
    /// 1-based position among the tables on its page.
    nth: usize,
    grid: Grid,
}

/// What a workbook writer reported; all zero for CSV.
#[derive(Default)]
struct Book {
    /// Sheets written.
    sheets: usize,
    /// Cells written as numbers.
    numbers: usize,
    /// Cells kept as text because their value depends on the convention.
    ambiguous: usize,
}

/// The counts the receipt reports, over the exported tables only.
#[derive(Default)]
struct Counts {
    aligned: usize,
    headers: usize,
    merged: usize,
}

/// The tables found on the plan's pages, and what the finding has to say.
struct Found {
    tables: Vec<Table>,
    /// Pages skipped as too dense to detect on.
    dense: usize,
    /// Pages that could not be read.
    unreadable: usize,
    /// The structure tree's sentences, when the file is tagged.
    tree_notes: Vec<String>,
    /// The structure tree's trace fields.
    tree_trace: String,
}

/// A workbook or CSV run's result: the first file written, what a workbook
/// reported, and the format's own disclosures.
struct Written {
    first: Result<PathBuf, String>,
    book: Book,
    format_notes: Vec<String>,
}

/// **Write the tables on the plan's pages out as CSV, XLSX or ODS.**
pub fn tables(doc: &mut ExportDoc<'_>, plan: &TableExportPlan) {
    if plan.pages.is_empty() {
        editdisclosure::record_note(
            doc.edit_epoch,
            pdfcer_gui_base::text::export_text::no_pages().to_owned(),
        );
        return;
    }
    let Some(found) = find(doc, plan) else {
        return;
    };
    let mut counts = Counts::default();
    let tables = named_tables(&found.tables, &mut counts);
    if tables.is_empty() {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "export-tables-refused reason=no-tables pages={}", // ui-text-exempt: diagnostic trace
                plan.pages.len()
            )
        });
        let mut notes = vec![t::no_tables(plan.pages.len())];
        notes.extend(found.tree_notes);
        notes.extend(page_notes(found.dense, found.unreadable));
        editdisclosure::record_notes(doc.edit_epoch, notes);
        return;
    }

    let suggested = tableexport::suggested_path(&doc.path, plan.format);
    let Some(target) = doc.save_path(&suggested, t::save_dialog_title()) else {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-tables-cancelled".to_owned()
        });
        return;
    };
    let written = write_tables(plan, &target, &found.tables, &tables);
    match written.first {
        Ok(ref first) => {
            trace_written(plan, &found, &counts, &written.book, tables.len(), first);
            let notes = receipt(plan, found, &counts, written, tables.len());
            editdisclosure::record_notes(doc.edit_epoch, notes);
        }
        Err(detail) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-tables-failed reason=write detail={detail}")
            });
            editdisclosure::record_note(doc.edit_epoch, t::export_failed(&detail));
        }
    }
}

/// The tables on the plan's pages: the structure tree's when a tagged file's
/// tree is followed, else detected; `None` after recording a failure.
fn find(doc: &OpenDoc, plan: &TableExportPlan) -> Option<Found> {
    let options = doc.settings.extract_options();
    let view = doc.session.view();
    // An untagged file skips the tree read, which extracts every page.
    let structured: Option<Structured> = pdfcer_core::structure_tree::has_structure_tree(&view)
        .then(|| {
            tagged::lay_out(
                &view,
                &doc.pages,
                &options,
                Some(&plan.pages),
                tagged::StructureSource::Auto,
            )
            .ok()
        })
        .flatten();
    let found = match structured.as_ref().filter(|s| s.followed()) {
        Some(tree) => Ok((tree.tables.clone(), 0, 0)),
        None => table_detect::detect_tables_in_pages(
            &view,
            &plan.pages,
            &options,
            &TableOptions::default(),
        )
        .map(|found| {
            let dense = found.diagnostics.pages_over_limit;
            let unreadable = found.diagnostics.pages_unreadable();
            (found.tables, dense, unreadable)
        }),
    };
    let (tables, dense, unreadable) = match found {
        Ok(found) => found,
        Err(error) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-tables-failed reason=detect detail={error}")
            });
            editdisclosure::record_note(doc.edit_epoch, t::detect_failed(&error.to_string()));
            return None;
        }
    };
    Some(Found {
        tables,
        dense,
        unreadable,
        tree_notes: structured
            .as_ref()
            .map(|s| tagged::notes(&s.report))
            .unwrap_or_default(),
        tree_trace: structured.as_ref().map_or_else(
            || "structure=untagged".to_owned(),
            |s| tagged::trace_fields(&s.report),
        ), // ui-text-exempt: a trace field, never displayed
    })
}

/// Write `tables` in the plan's format: one CSV per table, or one workbook of
/// `found` through the engine's writer.
fn write_tables(
    plan: &TableExportPlan,
    target: &Path,
    found: &[Table],
    tables: &[Named],
) -> Written {
    let mut book = Book::default();
    let mut format_notes = Vec::new();
    let first = match plan.format {
        TableFormat::Csv => write_csv(target, tables),
        TableFormat::Xlsx => write_workbook(target, || {
            let options = XlsxOptions::default()
                .with_sheets(plan.sheets.engine())
                .with_numbers(plan.numbers.engine());
            xlsx::write_xlsx(found, &options)
        })
        .map(|report| {
            book = Book {
                sheets: report.sheets,
                numbers: report.numbers,
                ambiguous: report.ambiguous_numbers,
            };
            format_notes = workbook_notes(
                report.ambiguous_numbers,
                report.characters_dropped,
                report.cells_truncated,
                report.cells_beyond_limits,
            );
            target.to_path_buf()
        }),
        TableFormat::Ods => write_workbook(target, || {
            let options = OdsOptions::default()
                .with_sheets(plan.sheets.engine())
                .with_numbers(plan.numbers.engine());
            ods::write_ods(found, &options)
        })
        .map(|report| {
            book = Book {
                sheets: report.sheets,
                numbers: report.numbers,
                ambiguous: report.ambiguous_numbers,
            };
            format_notes = workbook_notes(
                report.ambiguous_numbers,
                report.characters_dropped,
                0,
                report.cells_beyond_limits,
            );
            target.to_path_buf()
        }),
    };
    Written {
        first,
        book,
        format_notes,
    }
}

/// The `export-tables` line for a written run.
fn trace_written(
    plan: &TableExportPlan,
    found: &Found,
    counts: &Counts,
    book: &Book,
    tables: usize,
    first: &Path,
) {
    let (dense, unreadable, tree_trace) = (found.dense, found.unreadable, &found.tree_trace);
    trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-tables format={} tables={tables} aligned={} headers={} merged={} \
             numbers={} ambiguous={} sheets={} sheet_option={} number_option={} \
             dense={dense} unreadable={unreadable} {tree_trace} first={}",
            plan.format.extension(),
            counts.aligned,
            counts.headers,
            counts.merged,
            book.numbers,
            book.ambiguous,
            book.sheets,
            plan.sheets.key(),
            plan.numbers.key(),
            first.display(),
        )
    });
}

/// A written run's receipt: the file first, then each count that is not zero.
fn receipt(
    plan: &TableExportPlan,
    found: Found,
    counts: &Counts,
    mut written: Written,
    tables: usize,
) -> Vec<String> {
    let shown = written
        .first
        .as_ref()
        .map(|first| first.display().to_string())
        .unwrap_or_default();
    let book = &written.book;
    let mut notes = vec![if plan.format == TableFormat::Csv {
        t::wrote_csv(&shown, tables)
    } else {
        t::wrote_workbook(&shown, tables, book.sheets)
    }];
    if book.numbers > 0 {
        notes.push(t::numbers_written(book.numbers));
    }
    notes.append(&mut written.format_notes);
    if counts.aligned > 0 {
        notes.push(t::aligned_tables(counts.aligned));
    }
    if counts.headers > 0 {
        notes.push(t::headers_guessed(counts.headers));
    }
    if counts.merged > 0 {
        notes.push(t::merged_cells(counts.merged));
    }
    notes.extend(found.tree_notes);
    notes.extend(page_notes(found.dense, found.unreadable));
    notes
}

/// The page-level disclosures, when there is anything to say.
fn page_notes(dense: usize, unreadable: usize) -> Vec<String> {
    let mut notes = Vec::new();
    if dense > 0 {
        notes.push(t::pages_too_dense(dense));
    }
    if unreadable > 0 {
        notes.push(t::pages_unreadable(unreadable));
    }
    notes
}

/// The detected tables, in the engine's order (page, then top to bottom),
/// each numbered within its page, with the inference counts gathered.
fn named_tables(all: &[Table], counts: &mut Counts) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    for table in all {
        let Table {
            page_index,
            source,
            rows,
            columns,
            cells,
            header_rows,
            header_evidence,
            ..
        } = table;
        let page = page_index.saturating_add(1);
        let nth = out.iter().filter(|n| n.page == page).count() + 1;
        if *source == BoundarySource::Aligned {
            counts.aligned += 1;
        }
        // A tagged header is stated by the file, not guessed.
        if header_evidence.is_some_and(|e| e != HeaderEvidence::Tagged) && *header_rows > 0 {
            counts.headers += 1;
        }
        let specs: Vec<CellSpec<'_>> = cells
            .iter()
            .map(
                |TableCell {
                     row,
                     col,
                     row_span,
                     col_span,
                     text,
                     ..
                 }| CellSpec {
                    row: *row,
                    col: *col,
                    row_span: *row_span,
                    col_span: *col_span,
                    text,
                },
            )
            .collect();
        let grid = tableexport::grid(rows.len(), columns.len(), *header_rows, &specs);
        counts.merged += grid.merges.len();
        out.push(Named { page, nth, grid });
    }
    out
}

/// One CSV per table. With one table the picked path is the file; with more,
/// each is a sibling named for its page and position. Returns the first path.
fn write_csv(target: &Path, tables: &[Named]) -> Result<PathBuf, String> {
    let mut first = None;
    for table in tables {
        let path = if tables.len() == 1 {
            target.to_path_buf()
        } else {
            tableexport::csv_sibling(target, table.page, table.nth)
        };
        std::fs::write(&path, tableexport::csv_bytes(&table.grid)).map_err(|e| e.to_string())?;
        first.get_or_insert(path);
    }
    first.ok_or_else(String::new)
}

/// Writes the package `write` produces to `target`, returning what the
/// writer reported.
fn write_workbook<O: Workbook>(
    target: &Path,
    write: impl FnOnce() -> Result<O, pdfcer_core::export::PackageError>,
) -> Result<O::Report, String> {
    let (bytes, report) = write().map_err(|e| e.to_string())?.into_parts();
    std::fs::write(target, bytes).map_err(|e| e.to_string())?;
    Ok(report)
}

/// A written workbook, as its bytes and its writer's report.
trait Workbook {
    type Report;
    fn into_parts(self) -> (Vec<u8>, Self::Report);
}

impl Workbook for xlsx::XlsxOutput {
    type Report = xlsx::XlsxReport;
    fn into_parts(self) -> (Vec<u8>, Self::Report) {
        (self.bytes, self.report)
    }
}

impl Workbook for ods::OdsOutput {
    type Report = ods::OdsReport;
    fn into_parts(self) -> (Vec<u8>, Self::Report) {
        (self.bytes, self.report)
    }
}

/// What a workbook writer changed or left out, as receipt lines. The
/// OpenDocument writer truncates nothing (ODF has no cell length limit), so
/// it passes zero for `truncated`.
fn workbook_notes(
    ambiguous: usize,
    dropped: usize,
    truncated: usize,
    beyond_limits: usize,
) -> Vec<String> {
    let mut notes = Vec::new();
    if ambiguous > 0 {
        notes.push(t::ambiguous_numbers(ambiguous));
    }
    if dropped > 0 {
        notes.push(t::characters_dropped(dropped));
    }
    if truncated > 0 {
        notes.push(t::cells_truncated(truncated));
    }
    if beyond_limits > 0 {
        notes.push(t::cells_beyond_limits(beyond_limits));
    }
    notes
}
