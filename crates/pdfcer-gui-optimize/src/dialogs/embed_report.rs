//! # `dialogs::embed::embed_report` — the scrolling report of what Embed would do

use egui::Ui;

use super::embed_plan::{Planned, rung};
use crate::text::embed as t;

/// The report, drawn from the plan the button would send.
pub(super) fn report(ui: &mut Ui, active: &Planned, own_font_faces: &[String], skipped: &[String]) {
    let plan = &active.plan;
    let shown = &active.shown;
    if !plan.targets.is_empty() {
        ui.label(t::will_embed(plan.targets.len()));
        for target in &plan.targets {
            // The document's own spelling first — that is the name
            // the operator saw in the Fonts panel and in whatever
            // told them a font was missing. The donor's advertised
            // name is only a fallback for a font with no
            // `/BaseFont` at all.
            let face = target.base_font.as_deref().unwrap_or(&target.face_name);
            ui.small(t::embed_row(face, &target.source, rung(target.matched)));
        }
        ui.small(t::size_ceiling(plan.bytes_added_uncompressed()));
        ui.add_space(8.0);
    }

    // The END-STATE number, and its wording is GATED.
    //
    // `unexplained_missing`'s own docs are explicit that a window
    // saying *"each one is listed below"* is making a claim it
    // cannot keep under a named selection, and that the failure is
    // invisible to any test that only ever sends `AllMissing` —
    // which is the only selection this window sends today. So the
    // gate is written now, while the reason for it is legible,
    // rather than when a second selection arrives and nobody
    // remembers why the sentence was worded that way.
    let unexplained = plan.unexplained_missing();
    if unexplained > 0 {
        ui.label(t::still_missing_partly_unexplained(
            plan.missing_after(),
            unexplained,
        ));
        ui.add_space(8.0);
    } else if let Some(line) = t::still_missing(plan.missing_after()) {
        ui.label(line);
        ui.add_space(8.0);
    }

    if !shown.is_empty() {
        ui.label(t::cannot_embed(shown.len()));
        for &index in shown {
            let blocked = &plan.blocked[index];
            let face = blocked.base_font.as_deref().unwrap_or_default();
            // THE PER-FONT REMEDY HAD TO LEARN ABOUT THE BOX.
            //
            // With the box unticked, a standard-14 face pdfcer
            // carries is now a `NoSourceFont` row — and that row's
            // sentence used to end *"and it is not one of the
            // fourteen pdfcer carries itself"*, which for exactly
            // these fonts would be **false**. A refusal's wording is
            // a claim about what would fix it, and the things that
            // fix it change under it; this one changed today.
            //
            // So the row is told whether pdfcer has a copy, and says
            // *"tick the box below"* when it does. It is the cheapest
            // remedy on offer and sending an operator to a folder
            // picker instead costs them the difference.
            let ours = own_font_faces.iter().any(|name| name == face);
            ui.small(t::blocked_row(face, &blocked.blocker, ours));
        }
        ui.add_space(8.0);
    }
    if !plan.unmatched.is_empty() {
        ui.small(t::unmatched(&plan.unmatched));
        ui.add_space(8.0);
    }
    // The folder scan's skips, last. They explain a missing donor
    // — *"none of your font folders holds it"* is the blocker, and
    // *"that file is 40 MB"* is why — so they belong after the
    // blockers they account for rather than before them.
    for note in skipped {
        ui.small(note);
    }
}
