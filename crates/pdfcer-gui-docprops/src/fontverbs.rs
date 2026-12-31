//! # `fontverbs` — the document-level font verbs
//!
//! Two: embedding the font programs a document references but does not carry,
//! and removing the ones it does.
//!
//! ## Why this is its own module rather than an arm in `apply`
//!
//! Not size — `apply.rs` had room. It is that a font edit is the one mutation
//! in this shell whose **operand was resolved outside the engine**: the donor
//! bytes came off the operator's disk, chosen by `app::fonts` against a folder
//! list the operator maintains. Every other verb here takes an operand the
//! document already contained.
//!
//! That has a consequence worth keeping next to the code: the shell is
//! responsible for the honesty of the match, and nothing in `pdfcer-core`
//! re-derives it. `SuppliedFont::matched` is the shell's own statement of how
//! it reached the donor, and the engine's symbolic guard turns on exactly that
//! value — `FontMatch::is_substitute`, which refuses an inferred donor for a
//! symbolic face. A shell that reported every donor as `Exact` would therefore
//! disable a correctness check inside the engine from the outside.
//! `pdfcer_gui_fontembed::dialogs::embed` carries that mapping and this module carries the reason it
//! must not be moved.
//!
//! ## The plan comes back from the commit, and it is the reported one
//!
//! `embed_fonts` returns the `EmbedPlan` it acted on rather than a count, and
//! the disclosure is built from *that* value, never from the one the dialog
//! showed. The two are computed by the same function from the same request, so
//! they will agree — and building the report from the returned one means they
//! cannot silently stop agreeing.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-docprops/fontverbs.md`.

use pdfcer_edit_error::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

/// **Embed every font the request names, as one undoable command.**
pub fn embed(
    funnel: Funnel<EditError>,
    doc: &mut OpenDoc,
    request: &pdfcer_fontsub::font_embed_missing::EmbedRequest,
) {
    let supplied = request.supplied.len();
    funnel.run(doc, "embed-fonts", 0, supplied, |session| {
        session.fonts_mut().embed_fonts(request).map(|plan| {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    // `-applied`, per the convention `forms::import_data`
                    // records at length: `vector_edit` writes its own
                    // `embed-fonts …` line for the same edit, and a driven
                    // check taking `.last()` on a shared name reads the wrong
                    // one and then reports failure about a gesture that worked.
                    "embed-fonts-applied embedded={} bytes={} missing_before={} \
                     missing_after={} substituted={}",
                    plan.targets.len(),
                    plan.bytes_added_uncompressed(),
                    plan.missing_before,
                    plan.missing_after(),
                    plan.substitutes_any()
                )
            });
            pdfcer_gui_fontembed::text::embed::embedded_disclosure(
                plan.targets.len(),
                plan.missing_after(),
                plan.substitutes_any(),
            )
        })
    });
}

/// **Remove every embedded font program the request names, as one undoable
/// command.**
pub fn unembed(
    funnel: Funnel<EditError>,
    doc: &mut OpenDoc,
    request: &pdfcer_fontsub::font_unembed::UnembedRequest,
) {
    funnel.run(doc, "unembed-fonts", 0, 1, |session| {
        session.fonts_mut().unembed_fonts(request).map(|plan| {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    // `-applied`, per the convention `forms::import_data`
                    // records: `vector_edit` writes its own bare-named line for
                    // the same edit, and `.last()` on a shared name reads the
                    // wrong one.
                    "unembed-fonts-applied removed={} blocked={} bytes={} renamed={}",
                    plan.targets.len(),
                    plan.blocked.len(),
                    plan.bytes_reclaimable(),
                    plan.renames_any()
                )
            });
            pdfcer_gui_fontembed::text::unembed::removed_disclosure(
                plan.targets.len(),
                plan.bytes_reclaimable(),
                plan.renames_any(),
            )
        })
    });
}
