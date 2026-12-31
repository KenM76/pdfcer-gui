//! # `canvas::annotband` — a select marquee over markups, links and ce dimensions
//!
//! Runs after the content marquee on the same release. Page content and
//! annotations cannot be selected together (`SelectionState` holds one or
//! the other), so a band that caught content keeps the content, as it always
//! has, and the status line says which annotations were left out and how to
//! band them alone. A band that caught no content selects the annotations it
//! caught, combined with Shift (add) and Ctrl (subtract) as the content band
//! is.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/annotband.md`.

use crate::marquee::Combine;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::pick::PickFilter;
use pdfcer_gui_base::selectionstate::SelectionState;
use pdfcer_gui_foundation::pagespace::PageRect;

/// Combine a completed select band's annotations into `selection`.
///
/// `band` is the band in canvas space and whether it is a crossing band.
pub fn band_select(
    doc: &OpenDoc,
    caps: &Capabilities,
    pick: &PickFilter,
    page: usize,
    band: (PageRect, bool),
    combine: Combine,
    selection: &mut SelectionState,
) {
    if !caps.author_markup || !doc.annotations_visible() {
        return;
    }
    let (rect, crossing) = band;
    let hits: Vec<_> = crate::selection::annot::in_band(doc, page, rect, crossing)
        .into_iter()
        .filter(|h| crate::selection::annot::pickable(pick, caps, &h.target))
        .collect();
    let caught = hits.len();
    let kept = if !selection.entries().is_empty() {
        if caught > 0 {
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch,
                pdfcer_gui_base::text::pick::annotations_left_out(caught),
            );
        }
        "content"
    } else if hits.is_empty() && combine != Combine::Replace {
        return;
    } else {
        selection.band_annots(hits, crate::marquee::merge(combine));
        "annots"
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "annot-band page={page} caught={caught} merge={} crossing={crossing} kept={kept} \
             selected={}",
            combine.label(),
            selection.annots().len()
        )
    });
}
