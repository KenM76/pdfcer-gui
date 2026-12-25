//! Sweeping text on the canvas: the bands to sweep, and what the selection
//! settled to, read from `canvas-text-selection` lines.

use crate::trace::{Trace, TraceLine};

/// `canvas-text-selection via=… page=… chars=… quads=…` — `canvas::trace`'s
/// report of what the text selection just became.
pub const TEXT_EVENT: &str = "canvas-text-selection";

/// The byte length of the selected string. `> 0` is the whole verdict.
pub const CHARS_FIELD: &str = "chars";

/// **Where to sweep, as fractions of the page box** — the two ends of each
/// candidate band.
pub const BANDS: [((f64, f64), (f64, f64)); 8] = [
    // The title block, bottom right — three sweeps at different heights,
    // because its rows are close together and a single y can fall between them.
    //
    // These three are MEASURED, not estimated. `pdfcer.exe find-text` reports
    // the box of every run on `fixtures/a1-titleblock.pdf`; the fractions below
    // are the centres of its three richest rows on a 1683.78 pt sheet:
    //
    //   0.0878 → SCALE / FIRST / ISSUE / REVISION   (y 144.66 - 151.08)
    //   0.1097 → PROJECT / NO / PHASE / AUTHOR      (y 181.51 - 187.93)
    //   0.1333 → CLIENT / STATUS                    (y 221.20 - 227.62)
    //
    // Estimated fractions land BETWEEN rows on this sheet — the rows are
    // 6.4 pt tall and 37 pt apart, so a guess has about a one-in-six chance of
    // touching one, and a miss is a SKIP rather than a failure. Re-derive with
    // `pdfcer.exe find-text --needle <word> <fixture>` if the fixture changes.
    //
    // Each starts at 0.7685 (1832.1 pt), inside the first glyph of the row,
    // which begins at x 1831.18: the PRESS end must land within one
    // line-height of a line or the sweep has no anchor and selects nothing.
    ((0.7685, 0.0878), (0.97, 0.0878)),
    ((0.7685, 0.1097), (0.97, 0.1097)),
    ((0.7685, 0.1333), (0.97, 0.1333)),
    // Across the middle of the sheet, where view labels and notes sit.
    ((0.10, 0.50), (0.90, 0.50)),
    ((0.10, 0.35), (0.90, 0.35)),
    ((0.10, 0.65), (0.90, 0.65)),
    // The top band, for documents that are prose rather than drawings.
    ((0.10, 0.88), (0.90, 0.88)),
    ((0.10, 0.78), (0.90, 0.78)),
];

/// **What the selection SETTLED to** after a gesture — the last
/// `canvas-text-selection` line, empty or not, paired with the number of such
/// lines so a caller can tell a gesture that said nothing from one that said
/// `chars=0`.
pub fn settled(trace: &Trace) -> (Option<&TraceLine>, usize) {
    let all: Vec<_> = trace.events(TEXT_EVENT).collect();
    (all.last().copied(), all.len())
}

/// The settled selection **if the gesture made one** — new since `before`, and
/// non-empty at rest. `None` covers all three ways a sweep can fail to leave
/// the operator holding text, and the caller reports which by asking
/// [`settled`] again.
pub fn settled_selection(trace: &Trace, before: usize) -> Option<&TraceLine> {
    let (line, count) = settled(trace);
    line.filter(|l| count > before && l.get_usize(CHARS_FIELD).unwrap_or(0) > 0)
}
