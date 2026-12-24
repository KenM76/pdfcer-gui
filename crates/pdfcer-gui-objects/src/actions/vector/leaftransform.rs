//! Commit `VectorAction::TransformLeavesInForm`: scale or rotate objects drawn
//! inside a placed drawing, as one undo entry.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objects/actions/vector/leaftransform.md`.

use pdfcer_core::vector::{Matrix, TransformOptions};

use pdfcer_gui_base::opendoc::OpenDoc;

/// Transform `leaves` on `page` by the page-space `matrix`.
pub(super) fn apply(
    host: &crate::actions::Host,
    doc: &mut OpenDoc,
    page: usize,
    leaves: &[usize],
    matrix: Matrix,
    keep_line_weight: bool,
) {
    if leaves.is_empty() {
        return;
    }
    let mut reach = None;
    host.edit.run_on_page(
        doc,
        "transform-leaves-in-form",
        page,
        leaves.len(),
        |session| {
            session
                .objects_mut()
                .transform_objects_in_form(
                    page,
                    leaves,
                    matrix,
                    TransformOptions::default().with_scale_stroke_width(!keep_line_weight),
                )
                .map(|outcome| {
                    reach = Some((
                        outcome.invocations,
                        outcome.pages,
                        outcome.stroke_width_changed.len(),
                    ));
                    outcome.disclosures
                })
        },
    );
    let Some((invocations, pages, weight_scaled)) = reach else {
        return;
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "transform-leaves-in-form-applied page={page} leaves={} invocations={invocations} \
             pages={pages} keep_weight={keep_line_weight} weight_scaled={weight_scaled} \
             m=[{:.4} {:.4} {:.4} {:.4} {:.2} {:.2}]",
            pdfcer_gui_base::diag::index_list(leaves),
            matrix.a,
            matrix.b,
            matrix.c,
            matrix.d,
            matrix.e,
            matrix.f,
        )
    });
}
