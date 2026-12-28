//! The region-export counters the snapshot-save trace reports.

use pdfcer_core::pageops::region::RegionReport;

/// `key=value` pairs for what a region export removed, and what it dropped or
/// kept because it could not place, measure or cut it (`RegionReport`'s
/// counters: glyphs, then whole objects).
#[must_use]
pub fn region_counts(report: &RegionReport) -> String {
    format!(
        // ui-text-exempt: diagnostic trace, never displayed
        "glyphs_removed={} residual={} unplaced={} unmeasured_text={} masks_kept={} masks_cut={} cells_kept={} type3_kept={}",
        report.glyphs_removed,
        u8::from(report.has_residuals()),
        report.unplaced_removed,
        report.unmeasured_text_removed,
        report.soft_masks_kept,
        report.soft_masks_cut,
        report.pattern_cells_kept,
        report.type3_procs_kept,
    )
}
