//! # `text::redact` — this crate's share of the `redact` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-redact/text/redact.md`.

pub use pdfcer_gui_base::text::redact::*;

/// The heading over the marking controls.
#[must_use]
pub fn mark_heading() -> &'static str {
    "Mark content for removal"
}

/// Its tooltip.
///
/// Names the reversibility explicitly, since marking an entire page in one
/// click is easy to do by accident.
#[must_use]
pub fn mark_whole_page_tooltip() -> &'static str {
    "Mark this entire page for redaction. Nothing is removed until you apply, and you can take the mark off again from the list below or with Undo."
}

/// Why *Mark whole page* is greyed — `OPERATOR_REQUESTS.md` O77.
#[must_use]
pub fn mark_whole_page_disabled() -> &'static str {
    "This document has no pages to mark."
}

/// The label beside the search field.
#[must_use]
pub fn search_label() -> &'static str {
    "Text:"
}

/// The control that searches and marks every hit.
#[must_use]
pub fn search_button() -> &'static str {
    "Find & mark"
}

/// Its tooltip, in both states.
///
/// The disabled form explains what would enable it, rather than leaving a dead
/// control unexplained.
#[must_use]
pub fn search_button_tooltip(has_query: bool) -> &'static str {
    if has_query {
        "Finds this text on every page and adds a mark over each match, for you to review before applying."
    } else {
        "Type the text you want marked first — there is nothing to search for."
    }
}

/// The label on the literal-versus-pattern switch.
#[must_use]
pub fn match_mode_label() -> &'static str {
    "Match:"
}

/// The literal half of that switch.
#[must_use]
pub fn match_literal() -> &'static str {
    "Exact text"
}

/// Its tooltip.
#[must_use]
pub fn match_literal_tooltip() -> &'static str {
    "Find this text exactly as typed, ignoring upper and lower case."
}

/// The pattern half of that switch.
#[must_use]
pub fn match_pattern() -> &'static str {
    "Pattern"
}

/// Its tooltip.
#[must_use]
pub fn match_pattern_tooltip() -> &'static str {
    "Find every run SHAPED like what you type — for example ###-##-#### marks every social-security number on every page in one action. Use this when you know the shape but not the values."
}

/// **The census line above the mark list.**
#[must_use]
pub fn marks_count(count: usize) -> String {
    if count == 0 {
        "No redaction marks in this document. Nothing is marked, and nothing has been removed."
            .to_owned()
    } else {
        format!(
            "{count} pending redaction mark(s) — the content underneath them is STILL IN THIS FILE until you apply."
        )
    }
}

/// The tooltip on a mark row.
///
/// Says what clicking it does; the row is a navigation control, not a
/// selection.
#[must_use]
pub fn mark_row_tooltip() -> &'static str {
    "Go to this page so you can see what the mark covers."
}

/// The control that takes one mark off.
#[must_use]
pub fn mark_remove() -> &'static str {
    "Remove"
}

/// Its tooltip.
///
/// The second half is the whole point: removing a MARK is not undoing a
/// redaction, because no redaction happened.
#[must_use]
pub fn mark_remove_tooltip() -> &'static str {
    "Remove this mark. It was never applied, so nothing in the document changes and nothing is recovered — the content it covers was there all along."
}

/// The control that opens the apply report.
///
/// The label promises a **report**, not an apply, because the click that opens
/// it must not feel like the click that commits.
#[must_use]
pub fn review_and_apply() -> &'static str {
    "Review & apply redactions…"
}

/// Its tooltip, in both states.
#[must_use]
pub fn review_and_apply_tooltip(can_apply: bool) -> &'static str {
    if can_apply {
        "Opens a report of exactly what will be permanently removed, and of anything pdfcer could not remove. Nothing is written until you confirm there."
    } else {
        "Mark at least one region first — there is nothing to apply."
    }
}

/// The dialog's title.
#[must_use]
pub fn apply_title() -> &'static str {
    "Apply redactions — permanent removal"
}

/// **The removal summary — the measured centrepiece of the report.**
#[must_use]
pub fn removal_summary(regions: u64, pages: usize, glyphs: u64, streams: u64) -> String {
    format!(
        "{regions} marked region(s) across {pages} page(s): {glyphs} character(s) deleted from {streams} page content stream(s), and the marks themselves removed."
    )
}

/// The annotation line, shown only when the count is non-zero.
#[must_use]
pub fn annotations_removed(count: u64) -> String {
    format!(
        "{count} annotation object(s) will be removed in total: the redaction marks themselves, plus any annotation that overlapped a marked region — an annotation sitting over redacted content can carry a copy of it in its own appearance or text."
    )
}

/// The document-information line, shown only when the count is non-zero.
#[must_use]
pub fn info_scrubbed(count: u64) -> String {
    format!(
        "{count} document-information entr(y/ies) contained the redacted text and will be scrubbed of it."
    )
}

/// The object-stream line, shown only when the count is non-zero.
///
/// ISO 32000-1 §7.5.7: a removed object must not survive compressed inside a
/// container.
#[must_use]
pub fn containers_decomposed(containers: u64, promoted: u64) -> String {
    format!(
        "{containers} compressed object container(s) will be taken apart ({promoted} object(s) moved out of them), so no removed object can survive inside one."
    )
}

/// **The single-revision line — engine rule R35 in operator language.**
#[must_use]
pub fn single_revision_note() -> &'static str {
    // 2026-09-04: *"the file that is written"* rather than *"the new file"*,
    // because it may not be a new one — the operator can now choose to replace
    // the document he opened, and on that path this sentence carries MORE
    // weight rather than less: replacing a file that had five earlier revisions
    // with a single-revision rewrite is precisely the property that makes the
    // replacement safe, and is the opposite of what `file.save` does.
    "The file that is written will be a single revision. Any earlier revision of this document — which would still hold the un-redacted content — is not carried into it."
}

/// The verification line's honest companion when some removed strings were too
/// short for a whole-file byte search to mean anything.
#[must_use]
pub fn verification_limit_line(too_short: usize) -> String {
    format!(
        "{too_short} removed piece(s) were too short (under 4 characters) for any search to say anything useful — a single letter or digit is on every page of every document — so pdfcer could not verify those. The removal itself is still reported above."
    )
}

/// **The mark covers a raster image, and those pixels will be DESTROYED** —
/// `OPERATOR_REQUESTS.md` O103.
#[must_use]
pub fn mark_covers_image(images: usize) -> String {
    format!(
        "This region covers part of {images} image(s) — those pixels will be destroyed, not hidden. The mark is authored either way."
    )
}

/// The heading for the residual section — the part that makes the feature
/// honest.
#[must_use]
pub fn residual_heading() -> &'static str {
    "⚠  Read before continuing — the following will still be in the saved file:"
}

/// **What happened to the raster images under the regions** — `pdfcer-core`
/// v0.26.0, `Pass 245.0`.
#[must_use]
pub fn images_destroyed(cleared: u64, removed: u64, over_covered: u64) -> String {
    let mut line = String::new();
    if removed > 0 {
        line.push_str(&format!(
            "{removed} image(s) were covered completely and have been removed from the file. "
        ));
    }
    if cleared > 0 {
        line.push_str(&format!(
            "{cleared} image(s) had the covered pixels destroyed and overwritten — not hidden, and not recoverable. "
        ));
    }
    if over_covered > 0 {
        line.push_str(&format!(
            "{over_covered} of them sit at an angle, so a rectangle slightly larger than the one you drew was cleared."
        ));
    }
    line.trim_end().to_owned()
}

/// **A shared image was copied so the other pages keep theirs** — the
/// disclosure the engine asks for when one image object is painted in more than
/// one place.
#[must_use]
pub fn images_shared_copied(count: u64) -> String {
    format!(
        "{count} of those image(s) are also used elsewhere in the document. Only the marked placement was changed — the same picture is still on the other pages, because you did not mark those."
    )
}

/// **Marks that were left in the document unapplied** — `RedactionReport::marks_retained`.
#[must_use]
pub fn marks_retained_line(count: u64) -> String {
    format!(
        "⚠  {count} region(s) were NOT redacted — the image under them could not be decoded, so pdfcer left the mark in place rather than pretend. What you marked there is still in the saved file. The unapplied mark is still on the page, so you can find it again."
    )
}

/// **Vector geometry crossing a region that could not be cut.**
#[must_use]
pub fn vector_paths_residual_line(count: u64) -> String {
    format!(
        "⚠  {count} drawn line(s) or shape(s) cross a redacted region and could not be cut, so their geometry is still in the saved file underneath the black box. On a drawing that outline can be as identifying as the text was."
    )
}

/// **The clip whose outline had to be kept after its ink was cut.**
#[must_use]
pub fn vector_clips_kept_line(count: u64) -> String {
    format!(
        "⚠  {count} shape(s) crossing a redacted region were also being used to crop what is drawn after them, so pdfcer removed their ink but had to keep their outline — changing it would have cropped the rest of the page. Nothing of them is visible; the outline is still in the file."
    )
}

/// **The drawn geometry that was cut out of the regions** — `pdfcer-core`
/// v0.27.0.
#[must_use]
pub fn vector_paths_cut_line(cut: u64, dropped: u64) -> String {
    if dropped > 0 {
        format!(
            "{cut} drawn line(s) or shape(s) crossing a region were cut at its edge so nothing of them is left inside it — {dropped} of those lay entirely within a region and were deleted."
        )
    } else {
        format!(
            "{cut} drawn line(s) or shape(s) crossing a region were cut at its edge, so nothing of them is left inside it."
        )
    }
}

/// One residual line when materialising the operator's unsaved edits had to
/// promote objects out of an object stream (engine rule R38).
#[must_use]
pub fn promotion_line(count: usize) -> String {
    format!(
        "⚠  {count} object(s) had to be moved out of a compressed container in order to write your unsaved edits, and the container keeps its own copy of their previous value. Page content is never stored that way, so this cannot hold redacted text — but it is a leftover of your edits and is reported rather than passed over."
    )
}

/// The scope reminder — what redaction does **not** touch.
///
/// Named so an operator does not read "redacted" as "sanitised".
#[must_use]
pub fn scope_reminder() -> &'static str {
    "This removes what your marks cover. It does not sweep the document for unrelated hidden data: metadata history, embedded files, scripts or hidden layers that no mark touches are not part of this operation."
}

/// **The extra acknowledgement, shown ONLY when the report has a residual
/// section.**
#[must_use]
pub fn residual_acknowledgement_checkbox() -> &'static str {
    "I have read the items above, I understand they will NOT be removed, and I still want to apply the redactions that can be completed."
}

/// The mandatory confirmation.
///
/// Its wording targets the exact misunderstanding this feature exists to
/// prevent.
#[must_use]
pub fn confirm_checkbox() -> &'static str {
    "I understand this permanently removes the underlying content, not just the visible marks."
}

/// **The no-shortcut disclosure, in the dialog's footer.**
#[must_use]
pub fn no_shortcut_note() -> &'static str {
    "There is deliberately no keyboard shortcut for this button. It is the one action in pdfcer that ends in a change nothing can undo, so it takes a deliberate click."
}

/// The line shown once a clean redaction is on disk.
///
/// "Verified" is earned here — the absence proof ran on these exact bytes, and
/// ran again between the buffer and the write. The last clause corrects the
/// learned Undo expectation rather than leaving it to be assumed (rule 3).
#[must_use]
/// 2026-09-04: `replaced` is what the last clause turns on. *"The document
/// you still have open is unchanged"* is a reassurance when a copy was written
/// and a **falsehood** when the open file was the one replaced — and on that
/// path the operator is owed the opposite fact, which is stranger than it
/// sounds and which nothing else on screen would tell them: the window in front
/// of them still shows the marks and the content, because the session was not
/// touched, while the file those bytes came from no longer contains either.
pub fn applied_clean(file_name: &str, regions: u64, pages: usize, replaced: bool) -> String {
    if replaced {
        format!(
            "Redacted — {file_name} has been replaced, {regions} region(s) across {pages} page(s) removed, and verified absent from it. That file cannot be un-redacted. ⚠  The window you are looking at still shows the marks and the content underneath them, because this destination writes a file and leaves the document you have open exactly as it was — close it and open {file_name} again to see what is now in the file."
        )
    } else {
        format!(
            "Redacted and saved to {file_name} — {regions} region(s) across {pages} page(s) removed, and verified absent from the saved file. That file cannot be un-redacted; the document you still have open is unchanged."
        )
    }
}

/// The line shown once a redaction that had acknowledged residuals is on disk.
#[must_use]
pub fn applied_with_residuals(
    file_name: &str,
    regions: u64,
    residuals: usize,
    replaced: bool,
) -> String {
    if replaced {
        format!(
            "⚠  Redacted — {file_name} has been replaced and {regions} region(s) removed, but {residuals} item(s) could NOT be removed and are still in it. Do not treat it as fully redacted; see the report you acknowledged for what and why. The window you are looking at still shows the marks — close it and open {file_name} again to see what is now in the file."
        )
    } else {
        format!(
            "⚠  Redacted and saved to {file_name} — {regions} region(s) removed, but {residuals} item(s) could NOT be removed and are still in that file. Do not treat it as fully redacted; see the report you acknowledged for what and why."
        )
    }
}

/// What the heading means, said once so no control below has to repeat it.
#[must_use]
pub const fn appearance_intro() -> &'static str {
    "Marks are outlined in red while you review them. These settings are what \
     replaces the content when you apply, and they are recorded on each mark \
     as you make it — so changing them affects the next mark, not the ones \
     already in the list."
}

/// One fill's name.
#[must_use]
pub const fn fill_option_label(fill: crate::redactlook::Fill) -> &'static str {
    use crate::redactlook::Fill as F;
    match fill {
        F::Black => "Black",
        F::White => "White",
        F::Custom(..) => "Colour…",
        F::Transparent => "Nothing",
    }
}

/// What "Nothing" actually does, which is not what it sounds like.
#[must_use]
pub const fn fill_transparent_note() -> &'static str {
    "The content is still removed. Nothing is drawn over the gap, so the page \
     will not show where it was."
}

/// The caption field's label.
#[must_use]
pub const fn overlay_label() -> &'static str {
    "Write on it"
}

/// The caption field's placeholder-ish hint.
#[must_use]
pub const fn overlay_hint() -> &'static str {
    "Optional. Left empty, the box is plain."
}

/// The warning shown when a caption would be drawn in black on a dark fill.
#[must_use]
pub const fn overlay_illegible_warning() -> &'static str {
    "pdfcer draws this caption in black, and it will be hard to read on a dark \
     cover. Choose a lighter cover, or leave the caption off."
}

/// The justification control's label.
#[must_use]
pub const fn quadding_label() -> &'static str {
    "Line it up"
}

/// One justification's name.
#[must_use]
pub const fn quadding_option_label(q: pdfcer_fonts::vartext::Quadding) -> &'static str {
    use pdfcer_fonts::vartext::Quadding as Q;
    match q {
        Q::Left => "Left",
        Q::Center => "Centre",
        Q::Right => "Right",
    }
}

/// What the operator should know about the caption before they rely on it.
#[must_use]
pub const fn overlay_bound() -> &'static str {
    "Captions use a standard Latin font — other alphabets come out as question \
     marks — and pdfcer picks the size to fit the box, so a long caption on a \
     small mark ends up tiny."
}

/// What a mark-by-search says when part of the document could not be read.
#[must_use]
pub fn unreadable_warning(fonts: u64) -> String {
    if fonts == 1 {
        "One font in this document stores text that cannot be searched. Any matches inside it were NOT marked and are still in the file.".to_owned()
    } else {
        format!(
            "{fonts} fonts in this document store text that cannot be searched. Any matches inside them were NOT marked and are still in the file."
        )
    }
}

/// The hover behind [`unreadable_warning`].
#[must_use]
pub const fn unreadable_tooltip() -> &'static str {
    "Some PDFs store text as drawings with no record of which letters they are. It looks and prints normally, but nothing can search it — so searching for a word cannot find it, and marking every match will miss it. Check those areas by eye, or mark them by drawing a box."
}

/// **What was marked from a canvas selection.**
#[must_use]
pub fn marked_selection(objects: usize) -> String {
    if objects == 1 {
        "Marked for redaction. Nothing has been removed yet \u{2014} press Apply redactions \
         when you have checked the marks."
            .to_owned()
    } else {
        format!(
            "{objects} objects marked for redaction. Nothing has been removed yet \u{2014} \
             press Apply redactions when you have checked the marks."
        )
    }
}

// ---------------------------------------------------------------------------
// The residual lines
// ---------------------------------------------------------------------------

/// One residual line for a carrier the engine detected and could not scrub.
#[must_use]
pub fn residual_carrier_line(carrier: &str) -> String {
    if carrier == "residual_sweep" {
        return residual_sweep_line().to_owned();
    }
    format!(
        "⚠  {}: present in this document, and pdfcer cannot scrub it in this build. Whatever it holds will still be in the saved file — check it by hand.",
        carrier_name(carrier)
    )
}

/// **The residual sentence for the whole-file sweep, which is not a carrier
/// at all.**
#[must_use]
pub fn residual_sweep_line() -> &'static str {
    "⚠  Copies elsewhere in the file: pdfcer searches every object in the document for the text it removed, and this search did not finish. Either no removed piece was long enough to search for without editing on a coincidence, or the text turned up inside objects pdfcer will not blank unread — a font programme, an image, or text drawn one glyph at a time through a subset font. pdfcer's own notes, at the foot of this report, say which. Check or remove them by hand."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **No marking string ever claims content was removed.**
    #[test]
    fn nothing_on_the_marking_surface_claims_a_removal() {
        let marking: Vec<String> = vec![
            panel_intro().to_owned(),
            mark_heading().to_owned(),
            mark_whole_page().to_owned(),
            mark_whole_page_tooltip().to_owned(),
            search_button_tooltip(true).to_owned(),
            search_hint(false).to_owned(),
            search_hint(true).to_owned(),
            marks_count(3),
            mark_remove_tooltip().to_owned(),
        ];
        for line in &marking {
            let lower = line.to_lowercase();
            for claim in ["has been removed", "was removed", "is redacted", "now gone"] {
                assert!(
                    !lower.contains(claim),
                    "`{line}` claims {claim:?} on the MARKING surface, where nothing \
                     has been removed. Marking is reversible; applying is not, and \
                     an operator who believes otherwise ships the marked file"
                );
            }
        }
    }

    /// **"Verified" appears in exactly one place.**
    #[test]
    fn only_the_verification_line_and_the_clean_outcome_say_verified() {
        let everything: Vec<(&str, String)> = vec![
            ("panel_intro", panel_intro().to_owned()),
            (
                "permanence_statement",
                permanence_statement(false).to_owned(),
            ),
            (
                "permanence_statement(replacing)",
                permanence_statement(true).to_owned(),
            ),
            (
                "permanence_statement_deferred",
                permanence_statement_deferred().to_owned(),
            ),
            ("destination_heading", destination_heading().to_owned()),
            ("destination_new_file", destination_new_file().to_owned()),
            (
                "destination_open_document",
                destination_open_document().to_owned(),
            ),
            (
                "destination_open_document_tooltip",
                destination_open_document_tooltip().to_owned(),
            ),
            (
                "removal_happens_at_save",
                removal_happens_at_save().to_owned(),
            ),
            (
                "confirm_button_into_document",
                confirm_button_into_document().to_owned(),
            ),
            (
                "staged_into_document(residual)",
                staged_into_document(2, 1, 1),
            ),
            ("staged_into_document(clean)", staged_into_document(2, 1, 0)),
            ("staged_heading", staged_heading().to_owned()),
            ("staged_body", staged_body().to_owned()),
            ("cancel_button_staged", cancel_button_staged().to_owned()),
            (
                "cancel_button_staged_tooltip",
                cancel_button_staged_tooltip().to_owned(),
            ),
            ("staging_cancelled", staging_cancelled(3)),
            (
                "destination_new_file_tooltip",
                destination_new_file_tooltip().to_owned(),
            ),
            ("destination_replace", destination_replace("a.pdf")),
            (
                "destination_replace_tooltip",
                destination_replace_tooltip().to_owned(),
            ),
            (
                "overwrite_acknowledgement_checkbox",
                overwrite_acknowledgement_checkbox("a.pdf"),
            ),
            ("confirm_button_replace", confirm_button_replace("a.pdf")),
            ("removal_summary", removal_summary(2, 1, 30, 1)),
            ("single_revision_note", single_revision_note().to_owned()),
            ("residual_heading", residual_heading().to_owned()),
            (
                "raw_residual_line",
                raw_residual_line("x", pdfcer_gui_base::redact::ResidualSite::FontProgram),
            ),
            ("scope_reminder", scope_reminder().to_owned()),
            ("confirm_checkbox", confirm_checkbox().to_owned()),
            ("confirm_button", confirm_button().to_owned()),
            ("marks_count", marks_count(2)),
            (
                "applied_with_residuals",
                applied_with_residuals("a.pdf", 2, 1, false),
            ),
            (
                "applied_with_residuals(replaced)",
                applied_with_residuals("a.pdf", 2, 1, true),
            ),
            (
                "checked_clean_line",
                checked_clean_line(&["the document properties"]),
            ),
            (
                "left_by_choice_line",
                left_by_choice_line(&["the document properties"]),
            ),
            ("sweep_scrubbed_line", sweep_scrubbed_line(3, 5, 2)),
            (
                "sweep_scrubbed_line(no content)",
                sweep_scrubbed_line(3, 3, 0),
            ),
            ("residual_sweep_line", residual_sweep_line().to_owned()),
            ("residual_carrier_line(xfa)", residual_carrier_line("xfa")),
            ("engine_notes_heading", engine_notes_heading(4)),
            ("engine_notes_lead", engine_notes_lead().to_owned()),
            // Every sentence below is drawn into the report BODY, which
            // is where rule 2 is easiest to break and hardest to notice: the body
            // is prose about what happened, and "verified" reads as a natural
            // word there. This list is hand-written and therefore goes stale
            // silently; a new catalog entry is covered only when it is added here.
            ("info_scrubbed", info_scrubbed(2)),
            ("annotations_removed", annotations_removed(2)),
            ("containers_decomposed", containers_decomposed(1, 4)),
            ("marks_retained_line", marks_retained_line(1)),
            ("removed_text_heading", removed_text_heading().to_owned()),
            ("removed_text_lead", removed_text_lead().to_owned()),
            ("removed_text_entry", removed_text_entry("BRACKET")),
            (
                "removed_text_entry(cut)",
                removed_text_entry(&"x".repeat(MAX_CHARS + 1)),
            ),
            ("removed_text_more", removed_text_more(4)),
            ("removed_text_none", removed_text_none().to_owned()),
            ("removed_text_undecodable", removed_text_undecodable(9)),
        ];
        for (name, line) in &everything {
            assert!(
                !line.to_lowercase().contains("verif"),
                "`{name}` uses the word \"verified\", which only a clean \
                 AbsenceVerification earns: {line}"
            );
        }
        // `verification_limit_line` is DELIBERATELY not in the sweep above, and
        // this is the narrower assertion that covers it instead.
        //
        // It contains the word "verify" — *"so pdfcer could not verify those"* —
        // and the sweep's `contains("verif")` would rightly go red on it. But the
        // sentence is a **negation**, and rule 2 forbids claiming a verification
        // that did not happen, not admitting one that could not. Adding it to the
        // sweep would have forced the honest sentence to be reworded into a vaguer
        // one to satisfy a blunt substring test, on the surface where vagueness is
        // the defect. So the rule is applied to it in the form the rule actually
        // has: it may say it could not verify; it may never say it did.
        assert!(
            !verification_limit_line(2)
                .to_lowercase()
                .contains("verified"),
            "the limit sentence may admit what it could NOT verify and may never \
             assert that it did: {}",
            verification_limit_line(2)
        );
        assert!(verified_line(3).to_lowercase().contains("verified"));
        for replaced in [false, true] {
            assert!(
                applied_clean("a.pdf", 2, 1, replaced)
                    .to_lowercase()
                    .contains("verified"),
                "★ the clean outcome earns the word on BOTH destinations — the \
                 proof ran on the same bytes either way, and dropping it on the \
                 replace path would make the more consequential outcome the \
                 less informative one"
            );
        }
        // And the deferred route's SAVE outcome earns it — but its STAGING
        // outcome must not, and that inversion is the whole of what `Pass 250.2`
        // did to this rule.
        //
        //
        // The word moved to the moment the bytes exist. `staged_into_document` is
        // in the sweep above, where it must stay.
        assert!(
            saved_applying_redaction("a.pdf", 2, 1, 0)
                .to_lowercase()
                .contains("verified"),
            "★★★ the STAGED SAVE's clean outcome earns the word: \
             `redact::save_applying_pending` swept the exact bytes before \
             returning them and `app::save` swept them again between the buffer \
             and the syscall"
        );
        assert!(
            !saved_applying_redaction("a.pdf", 2, 1, 3)
                .to_lowercase()
                .contains("verif"),
            "★★ …and its RESIDUAL form does not, because a save that left three \
             items behind has not verified the absence of anything. Rule 1 and \
             rule 2 meeting: the residual sentence never borrows the clean one's \
             vocabulary."
        );
    }

    /// **No sentence about content that has reached a FILE offers Undo.**
    #[test]
    fn no_post_apply_sentence_mentions_undo_as_a_way_back() {
        for line in [
            permanence_statement(false).to_owned(),
            permanence_statement(true).to_owned(),
            // The deferred permanence statement stays IN the sweep even though
            // its route preserves undo, because the clause it shares with its two
            // siblings is about the content once the save has happened — and that
            // is precisely the state rule 3′ governs.
            permanence_statement_deferred().to_owned(),
            saved_applying_redaction("a.pdf", 1, 1, 0),
            saved_applying_redaction("a.pdf", 1, 1, 2),
            applied_clean("a.pdf", 1, 1, false),
            applied_clean("a.pdf", 1, 1, true),
            applied_with_residuals("a.pdf", 1, 1, false),
            applied_with_residuals("a.pdf", 1, 1, true),
            confirm_checkbox().to_owned(),
            overwrite_acknowledgement_checkbox("a.pdf"),
            destination_replace_tooltip().to_owned(),
        ] {
            let lower = line.to_lowercase();
            //
            // Rule 3′ forbids **offering** undo as a way back to content that has
            // reached a file. It has never forbidden the word, and the two
            // negation forms below are what a sentence needs in order to correct
            // the learned expectation rather than merely omit it.
            //
            let permitted = ["not undo", "not be undone"];
            assert!(
                !lower.contains("undo") || permitted.iter().any(|p| lower.contains(p)),
                "a sentence about content that has reached a file offers Undo, \
                 which is the one place in pdfcer that learned expectation is \
                 wrong: {line}"
            );
        }
    }

    /// **A residual outcome and a clean one do not share a sentence.**
    #[test]
    fn the_two_outcomes_read_differently_and_the_residual_one_names_its_count() {
        let clean = applied_clean("survey.pdf", 4, 2, false);
        let residual = applied_with_residuals("survey.pdf", 4, 2, false);
        assert_ne!(clean, residual);
        assert!(
            residual.contains("NOT be removed") && residual.contains('2'),
            "the residual outcome must name what is left, in the same sentence \
             as the success: {residual}"
        );
        assert!(
            !clean.contains("could NOT"),
            "the clean outcome must not carry the residual wording: {clean}"
        );
    }

    /// The census reads as an answer at zero and as a warning above it.
    #[test]
    fn the_census_changes_shape_rather_than_only_its_number() {
        assert!(marks_count(0).contains("No redaction marks"));
        assert!(!marks_count(0).contains('0'));
        assert!(marks_count(3).contains("STILL IN THIS FILE"));
    }
}

#[cfg(test)]
mod residual_tests {
    use super::*;

    /// Every carrier key `pdfcer_redact` can emit or documents.
    ///
    /// Hand-written, and it has to be: the engine's keys are `&'static str`
    /// literals passed to a private `add_carrier`, with no exported list to
    /// enumerate. That makes this exactly the shape the project's own note warns
    /// about — *a hand-written list inside a completeness test is the gap* — so it
    /// is worth saying what actually guards it. **`tools/gates/check-engine-api-drift.sh`
    /// does.** A new carrier arrives with the engine change that introduces it, and
    /// that gate fails on any engine item this crate neither consumes nor exempts;
    /// it is how `CarrierAction::CheckedClean` was found on the day it shipped.
    /// This list is the assertion, not the alarm.
    ///
    /// Every key but `thumbnails` and `overlapping_annotations` is emitted at the
    /// pin; those two are named by `CarrierStatus::carrier`'s own doc comment and
    /// are not produced by any current path. Both are here because an arm that is never taken costs
    /// nothing and a missing one costs an engine key on screen.
    const EVERY_CARRIER: &[&str] = &[
        "info",
        "xmp",
        "residual_sweep",
        "images",
        "xfa",
        "struct_tree",
        "attachments",
        "ocg",
        "vector_paths",
        "shadings",
        "soft_masks",
        "form_xobjects",
        "object_streams",
        "prior_revisions",
        "thumbnails",
        "overlapping_annotations",
    ];

    /// **No residual line ever prints an engine key.**
    #[test]
    fn no_residual_line_shows_the_operator_an_engine_key() {
        for key in EVERY_CARRIER {
            let line = residual_carrier_line(key);
            assert!(
                !line.contains('_'),
                "a machine identifier reached the operator in the line for `{key}`: {line}"
            );
            assert_ne!(
                carrier_name(key),
                *key,
                "★ `{key}` fell through to the identity fallback: its arm has been deleted, and the operator is being shown the engine's own key"
            );
            assert!(
                line.starts_with('⚠'),
                "a residual line is a warning and is marked as one: {line}"
            );
        }
    }

    /// **An engine key nobody has translated is still disclosed.**
    #[test]
    fn a_carrier_this_shell_has_never_heard_of_is_still_named() {
        let line = residual_carrier_line("some_future_carrier");
        assert!(
            line.contains("some_future_carrier"),
            "an untranslated carrier must still be disclosed, awkwardly and \
         completely, rather than dropped: {line}"
        );
    }

    /// **The whole-file sweep gets its own sentence, because the generic one is
    /// false about it.**
    #[test]
    fn the_whole_file_sweep_does_not_get_the_generic_carrier_sentence() {
        let sweep = residual_carrier_line("residual_sweep");
        let generic = residual_carrier_line("xfa");
        assert_ne!(sweep, generic);
        assert!(
            !sweep.contains("cannot scrub it in this build"),
            "the sweep is not a carrier that holds anything, and must not be \
         described as one: {sweep}"
        );
        assert!(
            sweep.contains("searches every object"),
            "…and it must say what it actually is: {sweep}"
        );
        assert!(
            generic.contains("cannot scrub it in this build"),
            "★ the generic sentence must still exist, or the assertion above is \
         measuring nothing: {generic}"
        );
    }

    /// **The sweep's residual sentence points at the notes, and the notes
    /// section exists.**
    #[test]
    fn the_sweep_sentence_points_somewhere_that_exists() {
        assert!(residual_sweep_line().contains("notes"));
        assert!(
            engine_notes_heading(3).contains('3'),
            "the count is advertised on the closed header, so the operator can see \
         there is something in there without opening it"
        );
    }
}
