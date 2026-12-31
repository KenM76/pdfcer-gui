//! # `dialogs::embed::embed_plan` — the two requests one folder scan yields

use pdfcer_fontsub::font_embed_missing::{EmbedRequest, FontMatch, SuppliedFont};
use pdfcer_gui_base::fontlibrary::{Donor, Library, Match};
use pdfcer_gui_base::opendoc::OpenDoc;

/// **One planned embed: an operand, its consequence, and the rows worth
/// drawing.**
pub(super) struct Planned {
    /// What the engine says would happen, computed once. See the header.
    pub(super) plan: pdfcer_fontsub::font_embed_missing::EmbedPlan,
    /// The request the plan came from, carried so the commit sends the
    /// identical one.
    ///
    /// Carried rather than rebuilt. Rebuilding would re-scan the folders and
    /// could resolve a *different* donor — a file added to a folder while the
    /// window was open — so the operator would confirm one thing and commit
    /// another. The request is the operand; the plan is its consequence; they
    /// travel together.
    pub(super) request: EmbedRequest,
    /// The blocked rows worth drawing, by index into `plan.blocked`.
    ///
    /// NOT the whole list. Under `EmbedSelection::AllMissing` the engine
    /// reports *"every other font in the document, including the ones that are
    /// simply already embedded"* as blocked — which on an ordinary drawing is
    /// most of them. A window that listed those would put twenty rows of *"it
    /// is already embedded"* in front of the two the operator can act on.
    ///
    /// Everything else is kept, including `ProgramDeclaredButUnreadable`,
    /// which the engine's own `missing_program` flag also excludes. That one is
    /// not a font the operator has to find a file for, and it **is** a finding
    /// about their document — so it is drawn and not counted, which is exactly
    /// the distinction `missing_program` exists to let a shell draw.
    pub(super) shown: Vec<usize>,
}

impl Planned {
    /// Ask the engine what `request` would do, and pick the rows worth showing.
    pub(super) fn of(session: &pdfcer_core::edit::EditSession, request: EmbedRequest) -> Self {
        let plan = session.fonts().embed_preview(&request);
        let shown: Vec<usize> = plan
            .blocked
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                !matches!(
                    b.blocker,
                    pdfcer_fontsub::font_embed_missing::EmbedBlocker::AlreadyEmbedded
                )
            })
            .map(|(index, _)| index)
            .collect();
        Self {
            plan,
            request,
            shown,
        }
    }
}

/// The donors split by where they came from.
pub(super) struct Donors {
    /// Every donor, pdfcer's own faces included.
    pub(super) request: EmbedRequest,
    /// Only the donors that came off the operator's own disk.
    pub(super) own_only_request: EmbedRequest,
    /// The document's spelling of every font pdfcer's own copy answered.
    pub(super) own_font_faces: Vec<String>,
}

impl Donors {
    /// Probe the document for its missing fonts and find a donor for each.
    pub(super) fn split(doc: &OpenDoc, library: &Library) -> Self {
        // Every font whose program is absent, which is what the operator
        // means by "embed the fonts". `EmbedSelection::AllMissing` is the
        // engine's own spelling of it, so this shell is not deciding what
        // "missing" means.
        let mut request = EmbedRequest::all_missing();
        // The same selection, and it will receive only the donors that came off
        // the operator's own disk.
        let mut own_only_request = EmbedRequest::all_missing();
        let mut own_font_faces: Vec<String> = Vec::new();

        // TWO passes, and the first one exists because `supplied` is keyed
        // by `/BaseFont` *exactly as the file spells it* — subset tag included.
        // Only the engine knows which spellings a document carries, so the
        // shell cannot build the donor map without asking first. The probe is a
        // pure query and the request it takes supplies nothing, which makes
        // every missing font come back as `NoSourceFont` — a blocked row naming
        // precisely the string this loop needs.
        let probe = doc.session.fonts().embed_preview(&request);
        for blocked in &probe.blocked {
            if !blocked.missing_program {
                continue;
            }
            let Some(base_font) = blocked.base_font.as_deref() else {
                continue;
            };
            let Some(donor) = library.donor_for(base_font) else {
                continue;
            };
            let is_own_copy = donor.matched == Match::Bundled;
            let supplied = SuppliedFont::new(
                donor.program.to_vec(),
                donor.face_name.to_owned(),
                donor.source(),
                font_match(&donor, is_own_copy),
            );
            // THE SPLIT, AND IT IS THE WHOLE OF THE FEATURE.
            //
            // `request` gets every donor; `own_only_request` gets only the ones
            // that came off the operator's own disk. Which of the two is drawn
            // and committed is the checkbox.
            //
            // The test is `Match::Bundled`, which `Library::donor_for`
            // decides by asking **its own path map** rather than by matching on
            // the engine's rung — a name the folder walk never registered
            // cannot have come off a folder, whatever the engine calls the rung
            // it took. That is the safer of the two questions and it is why
            // this line does not need to know the engine's enum.
            if is_own_copy {
                own_font_faces.push(base_font.to_owned());
            } else {
                own_only_request
                    .supplied
                    .insert(base_font.to_owned(), supplied.clone());
            }
            request.supplied.insert(base_font.to_owned(), supplied);
        }
        // Stable, so two openings of one window list the same names in the same
        // order and a screenshot taken twice can be compared. `probe.blocked`'s
        // order is the engine's and this shell does not depend on it.
        own_font_faces.sort();
        Self {
            request,
            own_only_request,
            own_font_faces,
        }
    }
}

/// The rung the engine is told a donor answered on.
fn font_match(donor: &Donor<'_>, is_own_copy: bool) -> FontMatch {
    if is_own_copy {
        // `Bundled`, reported as itself and not folded into
        // `Alias`.
        //
        // The engine's three rungs are three materially
        // different acts and it says so: an alias is a
        // documented family equivalence reached on the
        // operator's OWN machine, and bundled means *"nothing
        // on the operator's machine was consulted."* Collapsing
        // them would tell somebody that the Arial on their disk
        // answered when what answered was a face compiled into
        // pdfcer.
        FontMatch::Bundled
    } else if donor.matched.is_inferred() {
        // `Alias` for both inferred rungs, and reporting
        // either as `Exact` would be a CORRECTNESS defect
        // rather than a cosmetic one.
        //
        // `FontMatch::is_substitute` is what the engine's
        // symbolic guard turns on, and its reason is exact: a
        // symbolic font's codes mean what its own program says
        // they mean, so a stand-in draws a different repertoire
        // rather than a different style. Claiming `Exact` for
        // the Arial that answered a document's `Helvetica`
        // would walk it straight past that guard.
        FontMatch::Alias
    } else {
        FontMatch::Exact
    }
}

/// The engine's provenance, back in this shell's own terms.
pub(super) fn rung(matched: FontMatch) -> Match {
    match matched {
        FontMatch::Exact => Match::Exact,
        FontMatch::Alias => Match::Alias,
        FontMatch::Bundled => Match::Bundled,
        // The catch-all reports the LOUDEST row, not the quietest. A rung
        // this build cannot name is one it cannot vouch for, and the honest
        // rendering of "pdfcer chose this and I do not know how" is the sentence
        // that says it is a stand-in.
        _ => Match::Bundled,
    }
}

/// Trace the window's own plan counts as it opens.
pub(super) fn trace_opened(own_only: &Planned, with_own_fonts: Option<&Planned>, offered: usize) {
    // The window's own plan counts, traced when it opens - see
    // `dialogs::unembed`'s equivalent for the argument. A window with
    // `targets=0` is correct for a document nothing on the machine can
    // answer for, and is indistinguishable from a broken button without
    // this line.
    let own_targets = with_own_fonts.map_or(0, |planned| planned.plan.targets.len());
    pdfcer_gui_foundation::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "embed-fonts-opened targets={} blocked={} shown={} supplied={} \
                 own_fonts_offered={offered} own_fonts_targets={own_targets} own_fonts_on=false",
            own_only.plan.targets.len(),
            own_only.plan.blocked.len(),
            own_only.shown.len(),
            own_only.request.supplied.len()
        )
    });
}
