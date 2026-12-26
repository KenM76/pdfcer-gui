//! # `text::redact` — every word the redaction surface says
//!
//! Consumed by `pdfcer_gui_redact::panel` (mark and review) and
//! [`crate::dialogs::redact`] (the apply transaction and its report).
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/redact/mod.md`.

// ---------------------------------------------------------------------------
// The panel — marking and review
// ---------------------------------------------------------------------------

/// The panel's own heading.
#[must_use]
pub fn panel_title() -> &'static str {
    "Redact"
}

/// The sentence at the top of the panel.
#[must_use]
pub fn panel_intro() -> &'static str {
    // 2026-09-04: *"writes a file"* rather than *"writes a NEW file"*. The
    // apply dialog now offers to replace the open document as well, so the old
    // wording promised a property the operator can switch off two clicks later
    // — and this sentence is read before that dialog is ever opened, which
    // makes it the worse place to be specific about the destination. The
    // permanence, which does not vary, stays exactly as emphatic as it was.
    //
    // 2026-09-05: *"produces a file"* rather than *"writes a file"*, and
    // *"once it is written"* on the permanence clause. The default destination
    // no longer writes at the moment of applying — it arms a save
    // (`Pass 250.2`) — so a sentence promising a file at that click is a
    // promise the operator can watch not happen. The permanence is unchanged
    // and stays exactly as emphatic: what varies is *when*, never *whether*.
    "Mark content, then apply to permanently remove it. Marking is reversible and changes nothing in the file; applying produces a file with the marked content gone, and once it is written that cannot be undone."
}

/// The control that marks the whole of the page on screen.
#[must_use]
pub fn mark_whole_page() -> &'static str {
    "Mark whole page"
}

/// **The hint under the search field, in whichever mode is selected.**
#[must_use]
pub fn search_hint(pattern: bool) -> &'static str {
    if pattern {
        "# matches any digit, ? matches any single character, everything else is literal. So ###-###-#### finds phone numbers and A?-#### finds A1-2345. Marks are added for you to review before applying. This can only find text pdfcer can extract — on a scanned page with no text layer it will find nothing, which is not the same as there being nothing sensitive there."
    } else {
        "Finds this exact text on every page and adds a mark over each match, for you to review before applying. It can only find text pdfcer can extract — on a scanned page with no text layer it will find nothing, which is not the same as there being nothing sensitive there."
    }
}

/// One row in the mark list: which page, and how big the marked region is.
#[must_use]
pub fn mark_row(page_number: usize, size: Option<(f64, f64)>) -> String {
    match size {
        Some((w, h)) => format!("Page {page_number} — region {w:.0} × {h:.0} pt"),
        None => format!("Page {page_number} — region (no stored size)"),
    }
}

// ---------------------------------------------------------------------------
// The apply dialog — the report, the acknowledgements, the write
// ---------------------------------------------------------------------------

/// The heading above the report body.
#[must_use]
pub fn report_heading() -> &'static str {
    "What applying will do"
}

/// **The permanence statement — the first thing in the dialog body, never
/// abbreviated, never softened.**
///
/// It says what this operation does *in this shell*, which is not what a
/// generic redaction warning would say. Apply does not mutate the open
/// document: it writes a **file**, and leaves the session exactly as it is,
/// marks and all (`crate::redact` §3) — whichever destination was chosen, and
/// including the destination that overwrites the file the session was loaded
/// from. A sentence about "you cannot undo this once you save" would describe a
/// save that never happens.
///
/// The clause about the open document is not reassurance filler. It is the
/// answer to the question an operator asks immediately afterwards — *"so what
/// happened to the thing I was working on?"* — and getting it wrong in either
/// direction is expensive: believing the open document was redacted is the
/// worse error, and believing nothing happened at all is the one that makes
/// people press the button twice.
#[must_use]
/// 2026-09-04: it takes the destination, because two of its three claims
/// stopped being unconditionally true when the operator was given the choice of
/// replacing the open file. *"Writes a NEW file"* and *"the document you have
/// open is left exactly as it is now"* are both false on a replace, and this
/// sentence is drawn in the warning role at the top of the report — the one
/// sentence a reader who takes in nothing else takes in. A false claim there is
/// worse than no claim anywhere.
pub fn permanence_statement(replacing_the_open_file: bool) -> &'static str {
    if replacing_the_open_file {
        "Applying REPLACES the file you have open with a copy that has the marked content permanently removed. It is a full rewrite, not an edit: nothing in that file can bring the removed content back — not Undo, not a previous revision, not any recovery tool. The file you are replacing is the last copy of that content, so it will not exist anywhere afterwards."
    } else {
        "Applying writes a NEW file with the marked content permanently removed. It is a full rewrite, not an edit: nothing in that file can bring the removed content back — not Undo, not a previous revision, not any recovery tool. The document you have open is left exactly as it is now, marks and all."
    }
}

/// The heading for the affirmative half of the report.
#[must_use]
pub fn will_remove_heading() -> &'static str {
    "Will be permanently removed:"
}

/// **The verification line — the ONLY place in this catalog permitted to
/// use the word "verified".**
#[must_use]
pub fn verified_line(strings_checked: usize) -> String {
    format!(
        "Verified: pdfcer searched the finished file for all {strings_checked} distinct piece(s) of removed text and found none of them — not in the page content, not in any other stream, not in the raw bytes."
    )
}

// ---------------------------------------------------------------------------
// The carriers — every place a copy of the removed text can hide
//
//
// `pub use` rather than a `carriers::` path at every call site, so the split is
// invisible to consumers and the catalog keeps one flat namespace.
// ---------------------------------------------------------------------------
use crate::text::redactcarriers as carriers;
pub use crate::text::redactproof::{
    proof_unextracted_line, proof_unparsed_line, proof_unsearched_line,
};
pub use carriers::{
    carrier_name, checked_clean_line, engine_notes_heading, engine_notes_lead, left_by_choice_line,
    residual_carrier_line, residual_sweep_line, sweep_scrubbed_line,
};

/// **One residual line for a removed string that still occurs somewhere in
/// the saved file while occurring in nothing the document draws.**
#[must_use]
pub fn raw_residual_line(text: &str, site: crate::redact::ResidualSite) -> String {
    use crate::redact::ResidualSite as S;
    // The drawn-content hit has its OWN sentence, because the shared one
    // below opens with "no longer appears in anything this document draws" —
    // the one thing that is false here. The operator's words, 2026-09-09:
    // *"the way the error is worded it sounds like it found matching text
    // somewhere else in the document — which it very well could since I
    // didn't select it or want it redacted."* So this sentence says where,
    // says it is probably his unselected text, and tells him what ticking the
    // box means under each reading.
    if site == S::DrawnContent {
        return format!(
            "⚠  The removed text “{text}” also appears in this document's drawn content OUTSIDE the area you marked — most likely another occurrence of the same words that you did not select. pdfcer cannot tell that apart from removed text left behind. If it is text you did not mean to remove, this is not a leak and you can continue; if you meant to remove every occurrence, cancel and mark those too."
        );
    }
    if site == S::ExtractedText {
        return crate::text::redactproof::extracted_residual_line(text);
    }
    let place = match site {
        S::DrawnContent | S::ExtractedText => unreachable!("answered above"),
        S::FontProgram => {
            "inside an embedded font program — the part of a font file that holds its own name, its copyright and the English descriptions of its lettering features"
        }
        S::ImageSamples => "inside the pixel data of an image",
        S::ObjectContainer => {
            "inside a compressed object container, which keeps its own copy of objects that were moved out of it"
        }
        S::Attachment => {
            "inside a file attached to this document — an attachment is a separate document and redaction does not reach into it"
        }
        S::Metadata => "inside a metadata stream",
        S::OtherStream => "inside a stream this build does not recognise",
        S::RawBytes => "in the file's raw bytes, outside every stream pdfcer could decode",
        _ => "somewhere this build has no name for",
    };
    format!(
        "⚠  The removed text “{text}” no longer appears in anything this document draws, but that same byte sequence still occurs {place}. It may be an unrelated coincidence, or a copy in a carrier pdfcer does not recognise — pdfcer cannot tell which, so it is reported rather than claimed removed."
    )
}

// ---------------------------------------------------------------------------
// The destination — where the redacted document goes
//
// ---------------------------------------------------------------------------
// The text itself -- the half of the engine's report this shell only ever
// grepped
//
// `pub use` rather than a `removed::` path at every call site, matching the
// two splits above, so the catalog keeps one flat namespace.
// ---------------------------------------------------------------------------
use crate::text::redactremoved as removed;
pub use removed::{
    MAX_CHARS, MAX_ENTRIES, removed_text_entry, removed_text_heading, removed_text_lead,
    removed_text_more, removed_text_none, removed_text_undecodable,
};

use crate::text::redactoverlay as overlay;
pub use overlay::{
    overlay_fill_not_rgb, overlay_off_page, overlay_ro_not_drawn, overlay_text_burned,
    overlay_transparent, overlay_trimmed,
};

use crate::text::redactdestcopy as destination;
pub use destination::{
    cancel_button_staged, cancel_button_staged_tooltip, confirm_button_into_document,
    confirm_button_into_document_now, confirm_button_replace, destination_heading,
    destination_new_file, destination_new_file_tooltip, destination_open_document,
    destination_open_document_now, destination_open_document_now_tooltip,
    destination_open_document_tooltip, destination_replace, destination_replace_tooltip,
    overwrite_acknowledgement_checkbox, permanence_statement_deferred, permanence_statement_now,
    removal_happens_at_save, saved_applying_redaction, staged_body, staged_heading,
    staged_into_document, staging_cancelled,
};

/// **The confirm control. The label IS the consequence** — never "OK", never
/// "Yes", never "Apply" alone.
#[must_use]
pub fn confirm_button() -> &'static str {
    "Permanently remove & save as…"
}

/// Why *Permanently remove & save as…* is greyed —
/// `OPERATOR_REQUESTS.md` O77's sweep.
#[must_use]
pub fn confirm_disabled(
    permanence_outstanding: bool,
    residuals_outstanding: bool,
    overwrite_outstanding: bool,
) -> &'static str {
    match (
        permanence_outstanding,
        residuals_outstanding,
        overwrite_outstanding,
    ) {
        (false, false, false) => "Ready.",
        (true, false, false) => "Tick the box above to confirm you have read what will be removed.",
        (false, true, false) => {
            "Tick the box above to confirm you have read what pdfcer could not prove it removed."
        }
        (false, false, true) => {
            "Tick the box above to confirm you understand the file you have open will be replaced."
        }
        (true, true, false) => {
            "Tick both boxes above to confirm you have read what will be removed."
        }
        (true, false, true) => {
            "Tick both boxes above — one confirms what will be removed, the other that the file you have open will be replaced."
        }
        (false, true, true) => {
            "Tick both boxes above — one confirms what pdfcer could not prove it removed, the other that the file you have open will be replaced."
        }
        (true, true, true) => {
            "Tick all three boxes above: what will be removed, what pdfcer could not prove it removed, and that the file you have open will be replaced."
        }
    }
}

/// The control that closes the dialog without applying.
///
/// Phrased as a deferral rather than a refusal, because cancelling here loses
/// nothing — the marks survive.
#[must_use]
pub fn cancel_button() -> &'static str {
    "Don't apply yet"
}

/// The title on the system file-save dialog.
#[must_use]
pub fn save_dialog_title() -> &'static str {
    "Save redacted copy"
}

/// **The suffix appended to the original file's stem to suggest a name.**
#[must_use]
pub fn suggested_suffix() -> &'static str {
    "-redacted"
}

// ---------------------------------------------------------------------------
// Outcomes
// ---------------------------------------------------------------------------

/// The sentence for a refusal that happened before anything was written.
#[must_use]
pub fn refusal_message(refusal: &crate::redact::RedactApplyRefusal) -> String {
    use crate::redact::RedactApplyRefusal as R;
    match refusal {
        R::NothingToApply => "Nothing to apply — this document has no redaction marks.".to_owned(),
        // **The ask SHIPPED, and this arm was rewritten rather than
        // deleted** — 2026-09-11. The note it replaces ended *"delete this arm
        // when it ships"*, and following that literally would have been wrong.
        //
        // # What the old arm said, and what made it stop being true
        //
        // It was written on 2026-09-09 against the operator's own `SW41177
        // MATERIAL REQUIREMENTS.pdf` (Excel for Microsoft 365 writes
        // hybrid-reference files, §7.5.8.4). At that time the engine refused a
        // full rewrite of **any** hybrid file, so the sentence said so: *"this
        // file was saved in PDF's hybrid-reference form... pdfcer cannot yet
        // rewrite a hybrid file from scratch"*.
        //
        // `Pass 281.0` narrowed the refusal to a hybrid whose `/XRefStm`
        // **does not parse** — the file says it hides objects and pdfcer
        // cannot tell which, so either partition would be a guess. Ordinary
        // hybrid files, including his, now redact.
        //
        // So the old sentence became the failure mode it was written to
        // fix, with the subject moved one step: it named the file's FORM as
        // the obstacle when the obstacle is a specific damaged structure
        // inside it, and it told an operator whose file redacts fine that a
        // whole class of file does not. A sentence that survives the fix it
        // asked for is worse than the one it replaced, because the reason to
        // doubt it has been filed as closed.
        //
        // The arm SURVIVES because the concern that earned it survives. The
        // engine's own remedy for this error is *"use incremental save"*, and
        // a redaction is the one operation forbidden to take it (R35: an
        // incremental save leaves the un-redacted bytes in a prior revision).
        // An operator who reads the writer's advice and follows it produces
        // exactly the file the redaction existed to prevent. That is worth a
        // sentence of our own no matter how narrow the cause becomes.
        //
        // Selected on the VARIANT now, not on the words. See
        // `RedactApplyRefusal::broken_xref_stream`.
        R::FullRewriteUnavailable {
            reason,
            broken_xref_stream: true,
        } => format!(
            "Redaction refused — this file hides some of its objects in a compressed table (PDF calls this hybrid-reference form; some Microsoft Office exports use it), and that table is damaged, so pdfcer cannot tell which objects it hides. Rewriting the file from scratch is what a redaction needs, and pdfcer will not guess at half a file. Nothing was written. Do NOT save it the ordinary way and assume the marks took — an incremental save would leave the un-redacted content in the file's previous revision, where anyone could recover it. The fix that works today: print the sheet to a new PDF from another program, then redact that copy. The writer's reason: {reason}"
        ),
        R::FullRewriteUnavailable {
            reason,
            broken_xref_stream: false,
        } => format!(
            "Redaction refused — this document cannot be rewritten in full, and nothing was written. Applying a redaction requires rewriting the entire file as one revision: an incremental save would leave the un-redacted content sitting in the file's previous revision, where anyone could recover it, so pdfcer will not fall back to one. The writer's reason: {reason}"
        ),
        R::MaterialisedDocumentUnreadable { reason } => format!(
            "Redaction refused — pdfcer rewrote your unsaved edits but could not read the result back, so it could not apply the redactions to them. Nothing was written. This is a fault in pdfcer, not in your document. The parser's reason: {reason}"
        ),
        R::CoreRefused { reason } => {
            format!("Redaction refused, and nothing was written: {reason}")
        }
        R::VerificationFailed { survivors } => format!(
            "Redaction refused — between checking the result and writing it, pdfcer found {} piece(s) of removed text in drawn content that were not in the list you acknowledged. Nothing was written. Close this window and run Apply redactions again so the list is rebuilt.",
            survivors.len()
        ),
        // Not a failure, and the sentence must not read as one. This is the
        // ordinary state of a document whose removal is already armed, and the
        // only reason it arrives as a refusal at all is that the pipeline
        // refuses by name rather than letting the engine's `RedactionPending`
        // surface as "this document cannot be rewritten in full" — a true
        // sentence about the wrong subject. See `crate::redact` §1.0.2.
        R::AlreadyStaged => {
            "A removal is already set up for this document. Nothing has been removed yet; it happens when you save. Use Save or Save As to carry it out, or call it off from this window."
                .to_owned()
        }
    }
}

/// **The sentence for a save that could not be built because the staged
/// removal was refused.**
#[must_use]
pub fn save_refused_message(refusal: &crate::redact::RedactApplyRefusal) -> String {
    use crate::redact::RedactApplyRefusal as R;
    match refusal {
        R::NothingToApply => {
            "Nothing was saved. This document has a removal set up, and there are no marks left for it to remove — the marks were taken off after it was set up. Call the removal off from Review & apply, then save; while it is set up, this is the only kind of save pdfcer will do."
                .to_owned()
        }
        other => format!(
            "Nothing was saved: the removal this document has set up could not be carried out, so pdfcer refused rather than write a file with the content still in it. {}",
            refusal_message(other)
        ),
    }
}

/// The sentence for a write that was attempted and produced no file.
#[must_use]
pub fn write_failed(reason: &crate::redact::WriteRefusal) -> String {
    use crate::redact::WriteRefusal as W;
    match reason {
        // Unreachable from the dialog, whose confirm control is disabled until
        // the box is ticked — and worded rather than left to a panic, because
        // `crate::redact::write_to`'s gate is the mechanism and a control being
        // greyed is not.
        W::ResidualsNotAcknowledged { .. } => {
            "Nothing was written: the items pdfcer could not remove have not been acknowledged.".to_owned()
        }
        W::VerificationFailed { survivors } => format!(
            "Nothing was written. pdfcer checked the finished bytes one last time before writing them and found {} piece(s) of the supposedly-removed text still present. Do not use any file produced from this document until this is investigated.",
            survivors.len()
        ),
        W::FileSystem(_) => {
            "The redacted file could not be written. Check that the folder still exists and that you can write to it, then try again — nothing has been lost, and the marks are still in the document.".to_owned()
        }
        // Reachable only from *This document, now*. It names the ONE thing
        // that still works, because the operator has just been told a removal
        // both succeeded and cannot be used — and a sentence that stops there
        // reads as data loss when nothing has been lost at all.
        //
        // It says the open document is untouched, first. That is the question
        // an operator asks about their own screen before they ask about a file.
        W::RedactedDocumentUnreadable { .. } => {
            "The content was removed, but pdfcer could not read the result back to show it to you. Your open document has not been changed and nothing has been lost. Choose “A new file” instead — the same removal is written straight to disk on that route, without being read back.".to_owned()
        }
    }
}

/// The status-bar note appended to an ordinary save while marks are still
/// pending.
#[must_use]
pub fn save_kept_pending_marks(count: usize) -> String {
    format!(
        "That save kept {count} pending redaction mark(s) in the file — the marked content is still there. Marking does not remove anything; nothing is removed until you apply."
    )
}

// ===========================================================================
// Appearance — what an applied redaction LOOKS like
// ===========================================================================
//

/// The appearance group's heading.
#[must_use]
pub const fn appearance_heading() -> &'static str {
    "How a redaction will look"
}

/// The fill control's label.
#[must_use]
pub const fn fill_label() -> &'static str {
    "Cover with"
}

/// The three wording rules, enforced — in their own file since 2026-09-04.
/// See [`tests`]'s header for the seam.
#[cfg(test)]
mod tests;
