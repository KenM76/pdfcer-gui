//! # `dialogs::redact::report` — the measured report
//!
//! What will be removed, what was verified, and what could not be: the
//! scrolling body of the Prepared phase, above the gates.

use egui_shell::theme::Theme;
use pdfcer_core::redact::RedactionReport;

use super::destination::Destination;
use super::{FOOTER_RESERVE, PreparedRedaction, REGION_DIALOG, REPORT_FLOOR};
use crate::redact::disclosures;
use crate::text::redact as t;

/// The heading, the permanence statement, and the scrolling report.
pub(super) fn report(
    ui: &mut egui::Ui,
    theme: &Theme,
    prepared: &PreparedRedaction,
    residuals: &[String],
    destination: Destination,
) {
    ui.label(t::report_heading());
    ui.add_space(6.0);
    // The permanence statement is FIRST in the body and in the warning role —
    // never fine print, never below the counts. It is the one sentence a
    // reader who takes in nothing else must take in.
    let permanence = match destination {
        Destination::OpenDocument => t::permanence_statement_deferred(),
        // Content goes, no file moves — a combination neither neighbour
        // describes. See `permanence_statement_now`.
        Destination::OpenDocumentNow => t::permanence_statement_now(),
        Destination::NewFile => t::permanence_statement(false),
        Destination::ReplaceOriginal => t::permanence_statement(true),
    };
    ui.label(egui::RichText::new(permanence).color(theme.palette.danger));
    ui.add_space(6.0);
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt(REGION_DIALOG)
        .auto_shrink([false, true])
        .max_height((ui.available_height() - FOOTER_RESERVE).max(REPORT_FLOOR))
        .show(ui, |ui| {
            removal(ui, theme, &prepared.report);
            proof(ui, theme, prepared);
            remaining(ui, theme, &prepared.report, residuals);
        });
}

/// What the removal took: the counts, then the removed text itself.
fn removal(ui: &mut egui::Ui, theme: &Theme, report: &RedactionReport) {
    ui.label(t::will_remove_heading());
    ui.add_space(4.0);
    ui.label(t::removal_summary(
        report.marks_applied,
        report.pages_redacted,
        report.glyphs_removed,
        report.content_streams_rewritten,
    ));
    let mut line = |shown: bool, text: String| {
        if shown {
            ui.add_space(4.0);
            ui.label(text);
        }
    };
    line(
        report.annotations_removed > 0,
        t::annotations_removed(report.annotations_removed),
    );
    line(
        report.info_strings_scrubbed > 0,
        t::info_scrubbed(report.info_strings_scrubbed),
    );
    // …and what the SAME sweep found in the rest of the file, directly
    // beneath: the engine counts the two halves apart so a shell can say which
    // half a number came from.
    disclosures::sweep(ui, report);
    removal_detail(ui, report);
    // WHAT, rather than how much: a count cannot be checked against an
    // intention (O217). Last in the block because it alone can run to hundreds
    // of lines, and the counts must stay above the fold.
    disclosures::removed_text(ui, theme, report);
    ui.add_space(4.0);
    ui.label(t::single_revision_note());
}

/// The image, vector and container counts, each drawn only when non-zero.
fn removal_detail(ui: &mut egui::Ui, report: &RedactionReport) {
    let mut line = |shown: bool, text: String| {
        if shown {
            ui.add_space(4.0);
            ui.label(text);
        }
    };
    line(
        report.images_cleared > 0 || report.images_removed > 0,
        t::images_destroyed(
            report.images_cleared,
            report.images_removed,
            report.images_overcovered,
        ),
    );
    // A different claim: the same picture is still on the other pages, and
    // "I redacted the logo" is not "the logo is gone from this file".
    line(
        report.images_cloned_shared > 0,
        t::images_shared_copied(report.images_cloned_shared),
    );
    // The drawn geometry cut out: on a CAD sheet this is the count that makes
    // "the drawing under the box is gone" a statement, not an assumption.
    line(
        report.vector_paths_cut > 0,
        t::vector_paths_cut_line(report.vector_paths_cut, report.vector_paths_dropped),
    );
    line(
        report.containers_decomposed > 0,
        t::containers_decomposed(report.containers_decomposed, report.objects_promoted),
    );
}

/// The proof: "verified" only from a clean verification that checked
/// something, then what it could not reach and what it found clean.
fn proof(ui: &mut egui::Ui, theme: &Theme, prepared: &PreparedRedaction) {
    let verification = &prepared.verification;
    if verification.is_clean() && verification.strings_checked > 0 {
        ui.add_space(8.0);
        ui.label(t::verified_line(verification.strings_checked));
    }
    proof_limits(ui, theme, verification);
    // With the proof rather than the counts: evidence that a check ran, the
    // difference between "nothing to do" and "checked, clean".
    disclosures::checked_clean(ui, theme, &prepared.report);
}

/// What will be left: by the operator's choice (notice weight, so a scope
/// does not read as a fault), then what could not be removed (danger, last).
fn remaining(ui: &mut egui::Ui, theme: &Theme, report: &RedactionReport, residuals: &[String]) {
    disclosures::left_by_choice(ui, theme, report);
    if !residuals.is_empty() {
        ui.add_space(10.0);
        ui.separator();
        ui.label(egui::RichText::new(t::residual_heading()).color(theme.palette.danger));
        ui.add_space(4.0);
        for line in residuals {
            ui.label(egui::RichText::new(line).color(theme.palette.danger));
            ui.add_space(4.0);
        }
    }
    ui.add_space(10.0);
    ui.separator();
    ui.label(egui::RichText::new(t::scope_reminder()).color(theme.palette.text_muted));
    // Last, and collapsed: `residual_sweep_line` promises the object numbers
    // are "at the foot of this report", and this is the foot.
    disclosures::overlays(ui, theme, report);
    disclosures::engine_notes(ui, theme, report);
}

/// What the proof could not reach: strings too short to search for, streams it
/// could not decode, output it could not parse, page text it could not read
/// back. Each stops the word *verified*.
fn proof_limits(
    ui: &mut egui::Ui,
    theme: &Theme,
    verification: &crate::redact::AbsenceVerification,
) {
    let mut lines = Vec::new();
    if verification.strings_too_short > 0 {
        lines.push(t::verification_limit_line(verification.strings_too_short));
    }
    if verification.streams_undecoded > 0 {
        lines.push(t::proof_unsearched_line(verification.streams_undecoded));
    }
    if verification.output_unparsed {
        lines.push(t::proof_unparsed_line().to_owned());
    }
    if verification.text_unextracted {
        lines.push(t::proof_unextracted_line().to_owned());
    }
    for line in lines {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(line).color(theme.palette.text_muted));
    }
}
