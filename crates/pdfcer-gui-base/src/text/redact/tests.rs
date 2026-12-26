//! # `text::redact::tests` — the three wording rules, enforced
//!
//!
//! The seam is the one R2 asks for, and on this catalog it is sharper than
//! usual. `mod.rs` holds *sentences*; this holds the **rules those sentences
//! obey**, quoted in [`super`]'s header:
//!
//! > 1. Never say "removed" without qualification when anything was left.
//! > 2. Never say "verified" unless a verification step actually ran.
//! > 3′. Never suggest that Undo can recover content that has reached a file.
//!
//!
//! Each is a sweep over a list of strings, and the lists are the load-bearing
//! part: a string added to the catalog and not to the sweep is a string the
//! rules do not reach. That is why every test below enumerates rather than
//! sampling, and why adding copy to `mod.rs` means adding a row here.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/redact/tests.md`.

// The INNER `#![cfg(test)]` is redundant — the module is declared
// `#[cfg(test)] mod tests;` — and it is here anyway, because
// `tools/gates/check-ui-strings.sh` exclusion 2 recognises a test-only FILE by
// exactly this attribute.
#![cfg(test)]

use super::*;

/// **The staged outcome obeys rule 1, and says the two things only it has
/// to say.**
#[test]
fn the_staged_outcome_names_its_residuals_and_says_nothing_has_happened_yet() {
    let clean = staged_into_document(4, 2, 0);
    let residual = staged_into_document(4, 2, 3);
    assert_ne!(clean, residual);
    assert!(
        residual.contains("NOT be removed") && residual.contains('3'),
        "the residual form must name what is left, in the same sentence as \
         the success: {residual}"
    );
    assert!(
        !clean.contains("could NOT"),
        "the clean form must not carry the residual wording: {clean}"
    );
    for line in [&clean, &residual] {
        assert!(
            line.contains("Nothing has been removed yet"),
            "★★★ the staged outcome must say the removal has NOT happened. \
             The page is unchanged, and an operator who reads this as a \
             completed redaction has a marked document he believes is a \
             clean one: {line}"
        );
        assert!(
            line.contains("the page has not changed"),
            "★★ …and it must say so about the PAGE specifically, because \
             that is the evidence in front of him and it says the opposite: \
             {line}"
        );
        assert!(
            line.contains("Save"),
            "★ and it must name what does it, or the fact above is a \
             complaint rather than an instruction: {line}"
        );
    }
    // And no undo clause anywhere. `Pass 250.2` discards nothing, so a
    // sentence about discarded steps would be a false claim about the
    // operator's work — the exact claim the predecessor of this test asserted
    // was PRESENT.
    for line in [&clean, &residual] {
        assert!(
            !line.to_lowercase().contains("undo step"),
            "nothing is discarded on this route any more: {line}"
        );
    }
}

/// **The staged-save outcome says the three things nothing else on
/// screen can.**
#[test]
fn the_staged_save_outcome_says_the_window_is_stale_and_the_removal_is_still_armed() {
    for residuals in [0_usize, 3] {
        let line = saved_applying_redaction("sheet-01.pdf", 4, 2, residuals);
        assert!(
            line.contains("sheet-01.pdf"),
            "it names the file, because the operator is being told about a \
             file: {line}"
        );
        assert!(
            line.contains("still shows the marks and the content"),
            "★★★ the window is stale and only this sentence says so: {line}"
        );
        assert!(
            line.contains("still set up"),
            "★★ the removal survives the save, and the next Ctrl+S does it \
             again. An operator who does not know that is surprised by his \
             own program: {line}"
        );
    }
    assert!(
        saved_applying_redaction("a.pdf", 4, 2, 3).contains("NOT be removed"),
        "rule 1: the residual is named in the same sentence as the success"
    );
}

/// **A cancel says what survives, not merely that it happened.**
#[test]
fn the_cancel_sentence_says_the_marks_are_still_there() {
    let line = staging_cancelled(3);
    assert!(line.contains('3'), "it names how many survive: {line}");
    assert!(
        line.contains("still on the document") && line.contains("still in the file"),
        "★★ un-arming is not un-marking and is not un-redacting. Both facts, \
         because a sentence with only one of them reads as the other: {line}"
    );
}

/// **…and the staging sentences are ALLOWED to say undo works, because
/// it does.**
#[test]
fn the_staging_copy_says_undo_still_works() {
    let tooltip = destination_open_document_tooltip().to_lowercase();
    assert!(
        tooltip.contains("undo still works"),
        "★★★ the operator is choosing between a route that writes now and one \
         that does not, and the one that does not is REVERSIBLE. Saying so is \
         the difference between a control he uses and one he is afraid of: \
         {tooltip}"
    );
    assert!(
        staged_body().to_lowercase().contains("undoing"),
        "★★ and the phase he lands in afterwards says it too, because that is \
         where he goes to find out what he can still do"
    );
}

/// The suggested name can never be the file that was opened.
#[test]
fn the_suggested_name_differs_from_the_original() {
    assert!(suggested_suffix().starts_with('-'));
    assert!(confirm_button().contains("as…"), "it must read as a prompt");
    assert!(
        !confirm_button().to_lowercase().contains("ok"),
        "the label IS the consequence"
    );
}

/// Every refusal says something different, and each names its own cause.
#[test]
fn each_named_refusal_says_something_different() {
    use crate::redact::RedactApplyRefusal as R;
    let all = [
        R::NothingToApply,
        R::FullRewriteUnavailable {
            reason: "some other write failure".to_owned(),
            broken_xref_stream: false,
        },
        R::FullRewriteUnavailable {
            reason: "full rewrite of a hybrid-reference file (§7.5.8.4) whose /XRefStm could not be parsed is not supported".to_owned(),
            broken_xref_stream: true,
        },
        R::MaterialisedDocumentUnreadable {
            reason: "bad xref".to_owned(),
        },
        R::CoreRefused {
            reason: "page 2 is an image".to_owned(),
        },
        R::VerificationFailed {
            survivors: vec!["x".to_owned()],
        },
        R::AlreadyStaged,
    ];
    let mut seen: Vec<String> = Vec::new();
    for refusal in &all {
        let s = refusal_message(refusal);
        assert!(!s.is_empty());
        assert!(
            !seen.contains(&s),
            "{refusal:?} repeats a sentence another refusal already uses"
        );
        seen.push(s);
    }
    assert!(
        refusal_message(&all[4]).contains("page 2 is an image"),
        "the engine's own diagnosis is the actionable half and must survive"
    );
    // And the one that is not a failure does not read as one. It is the
    // ordinary state of a document whose removal is armed, and a sentence
    // beginning "Redaction refused" there would send an operator looking for
    // a fault in a document that has none.
    let staged = refusal_message(&R::AlreadyStaged);
    assert!(
        !staged.to_lowercase().contains("refused"),
        "an ordinary state must not be worded as a failure: {staged}"
    );
    assert!(
        staged.contains("Save"),
        "…and it must name what carries the removal out, because that is the \
         question the operator opened this window to ask: {staged}"
    );
}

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
/// Twelve are emitted by `369d4de`; `thumbnails` and `overlapping_annotations`
/// are named by `CarrierStatus::carrier`'s own doc comment and are not produced
/// by any current path. Both are here because an arm that is never taken costs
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

/// **The content-stream clause appears only when content streams were
/// blanked.**
#[test]
fn the_drawing_instruction_clause_is_conditional() {
    let with = sweep_scrubbed_line(4, 6, 2);
    let without = sweep_scrubbed_line(4, 4, 0);
    assert!(with.contains("drawing instruction"));
    assert!(
        !without.contains("drawing instruction"),
        "a sweep that touched no content stream must not mention them: {without}"
    );
    // Both counts survive into the sentence either way. The numbers are the
    // whole content of the line, and a `format!` that dropped one would still
    // read fluently.
    for line in [&with, &without] {
        assert!(
            line.contains('4'),
            "the entry count is missing from: {line}"
        );
    }
    assert!(with.contains('6') && with.contains('2'));
}

/// **The clean census counts what it lists.**
#[test]
fn the_clean_census_number_matches_its_list() {
    let one = checked_clean_line(&["the document properties"]);
    assert!(one.contains('1') && one.contains("the document properties"));
    let three = checked_clean_line(&["a", "b", "c"]);
    assert!(three.contains('3'));
    for name in ["a", "b", "c"] {
        assert!(three.contains(name), "`{name}` is missing from: {three}");
    }
}

/// **The clean census never reads as an all-clear.**
#[test]
fn the_clean_census_claims_the_places_and_not_the_document() {
    let line = checked_clean_line(&["the document properties", "gradient fills"]);
    assert!(
        line.contains("in any of them"),
        "the claim is scoped to the carriers it just listed: {line}"
    );
    assert!(
        !line.to_lowercase().contains("the document is"),
        "★ nothing here may make a claim about the whole document: {line}"
    );
    assert!(
        line.contains("checked"),
        "the verb is what makes this evidence of diligence rather than a \
         reassurance: {line}"
    );
}

/// **The declined-match line says the copies survive, and says where.**
#[test]
fn the_declined_matches_are_named_and_said_to_survive() {
    let line = left_by_choice_line(&["the document properties", "the XMP metadata packet"]);
    assert!(
        line.contains('2'),
        "the count is stated, not implied: {line}"
    );
    for name in ["the document properties", "the XMP metadata packet"] {
        assert!(line.contains(name), "`{name}` is missing from: {line}");
    }
    let lower = line.to_lowercase();
    assert!(
        lower.contains("still be in the saved file"),
        "★ the survival of the text is the whole point of this sentence: {line}"
    );
    assert!(
        lower.contains("read them"),
        "and what survival costs him is stated in his terms, not as a property \
         of the file: {line}"
    );
}

/// **It reads as a choice, never as a failure, and names the control that
/// caused it.**
#[test]
fn the_declined_matches_read_as_a_setting_and_not_as_a_fault() {
    let line = left_by_choice_line(&["the document properties"]);
    let lower = line.to_lowercase();
    for fault in ["could not", "cannot", "failed", "unable", "error", "⚠"] {
        assert!(
            !lower.contains(fault),
            "★ {fault:?} makes a deliberate scope read as a failure: {line}"
        );
    }
    assert!(
        lower.contains("because your redaction reach is set"),
        "the cause is his setting, and saying so is what separates this from a \
         failure: {line}"
    );
    assert!(
        line.contains("Settings > Redacting"),
        "a sentence that names a cause the operator can change must say where \
         he changes it: {line}"
    );
}
