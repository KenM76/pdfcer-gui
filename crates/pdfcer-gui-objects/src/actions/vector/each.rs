//! Commit the per-object vector actions: each object in a list gets its own
//! move or matrix, in one engine call, one undo step, all-or-nothing.

#[cfg(doc)]
use super::VectorAction;

/// Commit [`VectorAction::MoveEach`]: one `move_objects_each` call, so one
/// plan, one undo step, and all-or-nothing: a refusal moves none of them.
/// The engine picks the rewrite per object kind (operands for paths and text,
/// a `q cm Q` wrap for images).
pub(super) fn move_each(
    host: &crate::actions::Host,
    doc: &mut pdfcer_gui_base::opendoc::OpenDoc,
    page: usize,
    moves: &[(usize, f64, f64)],
    gesture: &'static str,
) {
    let n = moves.len();
    let mut moved = 0_usize;
    host.edit.run_on_page(doc, "move-each", page, n, |session| {
        let said = session.objects_mut().move_objects_each(page, moves)?;
        moved = n;
        Ok::<_, pdfcer_core::edit::EditError>(said)
    });
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        let asked: Vec<String> = moves
            .iter()
            .map(|(i, dx, dy)| format!("{i}:{dx:.1},{dy:.1}"))
            .collect();
        format!(
            "move-each-applied gesture={gesture} page={page} moved={moved} of={n} moves={}",
            asked.join(";")
        )
    });
}

/// Commit [`VectorAction::MoveEachInForm`]: one `move_objects_each_in_form`
/// call, one undo step, all-or-nothing.
pub(super) fn move_each_in_form(
    host: &crate::actions::Host,
    doc: &mut pdfcer_gui_base::opendoc::OpenDoc,
    page: usize,
    moves: &[(usize, f64, f64)],
    gesture: &'static str,
) {
    let n = moves.len();
    let mut moved = 0_usize;
    host.edit
        .run_on_page(doc, "move-each-in-form", page, n, |session| {
            let outcome = session
                .objects_mut()
                .move_objects_each_in_form(page, moves)?;
            moved = n;
            Ok::<_, pdfcer_core::edit::EditError>(outcome.disclosures)
        });
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("move-each-in-form-applied gesture={gesture} page={page} moved={moved} of={n}")
    });
}

/// Commit [`VectorAction::TransformEach`]: one `transform_objects_each` call,
/// so one plan, one undo step, and all-or-nothing.
pub(super) fn transform_each(
    host: &crate::actions::Host,
    doc: &mut pdfcer_gui_base::opendoc::OpenDoc,
    page: usize,
    transforms: &[(usize, pdfcer_core::vector::Matrix)],
    gesture: &'static str,
) {
    let n = transforms.len();
    let mut transformed = 0_u64;
    host.edit
        .run_on_page(doc, "transform-each", page, n, |session| {
            session
                .objects_mut()
                .transform_objects_each(
                    page,
                    transforms,
                    pdfcer_core::vector::TransformOptions::default(),
                )
                .map(|outcome| {
                    transformed = outcome.objects_transformed;
                    outcome.disclosures
                })
        });
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        let asked: Vec<String> = transforms
            .iter()
            .map(|(i, m)| {
                format!(
                    "{i}:{:.4},{:.4},{:.4},{:.4},{:.1},{:.1}",
                    m.a, m.b, m.c, m.d, m.e, m.f
                )
            })
            .collect();
        format!(
            "transform-each-applied gesture={gesture} page={page} transformed={transformed} of={n} m={}",
            asked.join(";")
        )
    });
}
