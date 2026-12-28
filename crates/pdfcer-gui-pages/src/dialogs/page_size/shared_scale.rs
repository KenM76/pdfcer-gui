//! The Scale pages question *"the scaled sheets share a measurement scale with
//! sheets left alone: copy it, or reuse one already in the file?"*.
//!
//! Asked only when `PageOps::shared_measures` returns a finding for the
//! request about to be committed; an empty answer asks nothing. Reuse is
//! offered only when every finding needs the same factor, because one
//! `SharedMeasure::Reuse(id)` serves the whole request and a scale can match
//! only one factor. The candidates are `PageOps::matching_measures(factor)`.

use egui::Ui;
use pdfcer_core::pageops::{MatchingMeasure, ScaleRequest, SharedMeasure, SharedMeasureFinding};
use pdfcer_gui_base::opendoc::OpenDoc;

use crate::text::page_scale as t;

/// The "own copy" radio.
const REGION_NEW_COPY: &str = "page-size.shared.new";
/// One region per reuse candidate, indexed from zero in engine order.
const REGION_REUSE_PREFIX: &str = "page-size.shared.reuse.";

/// What the engine said about one request, and the operator's answer.
#[derive(Default)]
pub struct SharedScale {
    /// The request the findings were read for, with its shared-measure choice
    /// reset, so a change of size, mode or orientation re-asks.
    asked_for: Option<ScaleRequest>,
    findings: Vec<SharedMeasureFinding>,
    /// Reuse targets; empty unless every finding needs one factor.
    candidates: Vec<MatchingMeasure>,
    choice: SharedMeasure,
}

impl SharedScale {
    /// Re-read the engine's findings when `request` differs from the one last
    /// asked about. A refusal reads as "nothing to ask": the commit meets the
    /// same refusal in the engine's own words.
    pub fn refresh(&mut self, doc: &OpenDoc, pages: &[usize], request: &ScaleRequest) {
        let key = request.with_shared_measure(SharedMeasure::NewCopy);
        if self.asked_for == Some(key) {
            return;
        }
        let ops = doc.session.page_ops();
        let (findings, refused) = match ops.shared_measures(pages, &key) {
            Ok(found) => (found, false),
            Err(_) => (Vec::new(), true),
        };
        let factor = one_factor(&findings);
        let candidates = factor
            .and_then(|f| ops.matching_measures(f).ok())
            .unwrap_or_default();
        if let SharedMeasure::Reuse(id) = self.choice
            && !candidates.iter().any(|c| c.id == id)
        {
            self.choice = SharedMeasure::NewCopy;
        }
        *self = Self {
            asked_for: Some(key),
            findings,
            candidates,
            choice: self.choice,
        };
        self.trace(refused, factor);
    }

    /// `request` with the operator's answer; `NewCopy` when nothing is shared.
    #[must_use]
    pub fn apply(&self, request: ScaleRequest) -> ScaleRequest {
        let choice = if self.findings.is_empty() {
            SharedMeasure::NewCopy
        } else {
            self.choice
        };
        request.with_shared_measure(choice)
    }

    /// Draw the question; nothing when nothing is shared.
    pub fn show(&mut self, ui: &mut Ui) {
        if self.findings.is_empty() {
            return;
        }
        ui.add_space(4.0);
        ui.label(t::shared_question(
            self.findings.len(),
            self.outside_pages(),
        ));
        let radio = ui.radio(self.choice == SharedMeasure::NewCopy, t::shared_new_copy());
        crate::diag::ui_rect(REGION_NEW_COPY, radio.rect);
        if radio.clicked() {
            self.choice = SharedMeasure::NewCopy;
        }
        for (i, candidate) in self.candidates.iter().enumerate() {
            let pages: Vec<usize> = candidate.pages.iter().map(|p| p + 1).collect();
            let label = t::shared_reuse(candidate.unit.as_deref(), &pages);
            let reuse = SharedMeasure::Reuse(candidate.id);
            let radio = ui.radio(self.choice == reuse, label);
            crate::diag::ui_rect(&format!("{REGION_REUSE_PREFIX}{i}"), radio.rect);
            if radio.clicked() {
                self.choice = reuse;
            }
        }
        if self.candidates.is_empty() {
            ui.label(egui::RichText::new(t::shared_no_match()).small().weak());
        }
    }

    /// The sheets outside the selection that use a shared scale, counted once.
    fn outside_pages(&self) -> usize {
        let mut pages: Vec<usize> = self
            .findings
            .iter()
            .flat_map(|f| f.outside_pages.iter().copied())
            .collect();
        pages.sort_unstable();
        pages.dedup();
        pages.len()
    }

    fn trace(&self, refused: bool, factor: Option<f64>) {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-shared findings={} outside={} factor={:.6} candidates={} refused={}",
                self.findings.len(),
                self.outside_pages(),
                factor.unwrap_or(0.0),
                self.candidates.len(),
                u8::from(refused),
            )
        });
    }
}

/// The factor every finding needs, when there is exactly one.
fn one_factor(findings: &[SharedMeasureFinding]) -> Option<f64> {
    let first = findings.first()?.factor;
    findings
        .iter()
        .all(|f| f.factor.to_bits() == first.to_bits())
        .then_some(first)
}
