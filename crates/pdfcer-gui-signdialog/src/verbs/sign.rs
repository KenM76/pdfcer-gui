//! The one verb that signs a document: `Action::SignDocument`'s body.
//! `pdfcer-gui` reports the [`Outcome`] to the Sign window.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-signdialog/verbs/sign.md`.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_sign::sign::apply::MdpPermission;

use crate::secret::Secret;
use crate::text::sign as t;
use pdfcer_gui_base::sign::{Authored, Identity, IdentityFailure, Outcome, PrepareFailure};
use std::path::{Path, PathBuf};

/// Sign `doc` (`None` when no document is open) and write it to `target`,
/// returning what the Sign window says.
pub fn run(
    doc: Option<&mut OpenDoc>,
    certificate: &Path,
    passphrase: &Secret,
    authored: &Authored,
    target: &Path,
    replace: bool,
    host: &super::Host,
) -> Outcome {
    // --- 3. the identity, opened again -----------------------------------
    //
    // Before the worker is cancelled, deliberately: a wrong passphrase or a
    // certificate that has moved should not cost the operator a re-raster of
    // the page they are looking at.
    let identity = match identity(certificate, passphrase) {
        Ok(identity) => identity,
        Err(refused) => return refused,
    };

    let Some(doc) = doc else {
        // Unreachable from the window, which cannot exist without a document.
        // Answered rather than asserted, on this project's standing preference
        // against panicking on a branch a guard has already excluded.
        return Outcome::Failed(t::refusal_not_on_disk().to_owned());
    };
    // --- 1. stop the render worker ---------------------------------------
    //
    // Before `Arc::get_mut`, always. See §2. It lives on the document rather
    // than on the app — one worker per open document — which is why it is
    // reached after the guard rather than before it.
    doc.render_worker.cancel_and_wait();

    let options = doc.settings.save_options();
    let pages = doc.pages.clone();

    // --- 2. reach the session --------------------------------------------
    let Some(session) = std::sync::Arc::get_mut(&mut doc.session) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "sign-declined reason=session-held".to_owned()
        });
        return Outcome::Failed(t::engine_refused(
            // ui-text-exempt: this IS the operator sentence, and it is built
            // here rather than in `text::sign` for one reason: it describes a
            // state that cannot be reached except by a bug in this file's own
            // ordering, so a catalogue entry for it would be a permanent
            // invitation to make the state reachable. See `crate::text`'s rule
            // on strings that describe a programming error.
            "another part of pdfcer is still using this document. Try again.",
        ));
    };

    // --- 3. sign ----------------------------------------------------------
    let prepared =
        match pdfcer_gui_base::sign::prepare(session, &pages, &identity, authored, &options) {
            Ok(prepared) => prepared,
            Err(PrepareFailure::Refused(refusal)) => {
                return Outcome::Failed(t::refusal_line(refusal));
            }
            Err(PrepareFailure::TimestampUnavailable) => {
                return Outcome::Failed(t::timestamp_unavailable().to_owned());
            }
            Err(PrepareFailure::Engine(error)) => return Outcome::Failed(worded(&error)),
        };

    // --- 4. write, and say exactly what was written -----------------------
    let details = disclosed(prepared.report(), authored, host);
    match prepared.write_to(target) {
        Ok(_) => Outcome::Written {
            path: PathBuf::from(target),
            replaced: replace,
            details,
        },
        Err(failure) => Outcome::Failed(t::write_failed(&failure.to_string())),
    }
}

/// The signing identity, or the outcome that says why it would not open.
fn identity(certificate: &Path, passphrase: &Secret) -> Result<Identity, Outcome> {
    Identity::open(certificate, passphrase).map_err(|failure| match failure {
        IdentityFailure::Unreadable(detail) => Outcome::Failed(t::identity_unreadable(&detail)),
        IdentityFailure::Import(error) => Outcome::Failed(t::identity_refused(&error.to_string())),
    })
}
/// What the Sign window says was written, from the engine's report.
fn disclosed(
    report: &pdfcer_sign::sign::apply::SignReport,
    authored: &Authored,
    host: &super::Host,
) -> String {
    let mut details = t::written_details(&t::Written {
        field: &report.field_name,
        subject: &report.signer_subject,
        serial: &report.signer_serial_hex,
        reused: report.field_reused,
        lock: report.field_lock.as_deref(),
        certification: report.certification.map(MdpPermission::meaning),
        notes: &report.notes,
        // The one part of the disclosure whose subject is not the file but the
        // PAGE: what the box will read when somebody opens the signed
        // document. Empty for an invisible signature.
        appearance: &report.appearance_lines,
        timestamp: report.timestamp.as_ref().map(|stamp| t::Stamped {
            authority: &stamp.tsa_subject,
            time: &stamp.gen_time,
            serial: &stamp.serial_hex,
        }),
    });
    let asked = authored.appearance_image.is_some();
    if let Some(line) = crate::text::sign_picture::receipt(asked, report.appearance_image_drawn) {
        details.push('\n');
        details.push_str(line);
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "sign-picture-drawn asked={} drawn={}",
            u8::from(asked),
            u8::from(report.appearance_image_drawn)
        )
    });
    if let Some(rc4) = (host.after_save)(report.rc4_keystream_reused) {
        details.push('\n');
        details.push_str(&rc4);
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        //
        // `shown` is counted against the SENTENCE, not against the report:
        // reading the slice's length twice would be satisfied by a call site
        // that handed the composer nothing. See `text::sign::appearance_shown`,
        // and `ui-verify`'s `signing`, which is that link's only oracle.
        let shown = t::appearance_shown(&details, &report.appearance_lines);
        format!(
            "sign-disclosed appearance_lines={} appearance_shown={shown}",
            report.appearance_lines.len(),
        )
    });
    details
}

/// **Which operator-facing sentence an engine refusal gets.**
fn worded(error: &pdfcer_sign::sign::apply::SignApplyError) -> String {
    use pdfcer_sign::sign::apply::SignApplyError as E;
    let detail = error.to_string();
    match error {
        // The author's rule, not pdfcer's. See above.
        E::SeedValueViolated { .. } | E::SeedValueUnevaluable { .. } => t::author_imposed(&detail),
        // The chosen box turned out not to be usable. Reachable despite the
        // window filtering its list, because the list is read once when the
        // window opens and the document can change under it — and the remedy
        // ("choose another box, or place your own") is a thing the operator can
        // do on the form he is still looking at, which the engine's own message
        // has no way to know.
        //
        // ⚠ `RectRefusedForExistingField` is here for completeness and is
        // UNREACHABLE from this shell: `pdfcer_gui_base::sign::Placement`'s three arms are
        // exclusive, so a rectangle and a field name cannot both be sent. It is
        // matched rather than left to the catch-all so that the day somebody
        // splits that enum, the arm is already correct.
        E::FieldNotSignature { .. }
        | E::FieldAlreadySigned { .. }
        | E::FieldHasKids { .. }
        | E::FieldNameTaken { .. }
        | E::RectRefusedForExistingField { .. } => t::field_refused(&detail),
        // The composed appearance does not fit. The engine's advice is
        // "enlarge --visible", and there is no such control here — the box's
        // size is fixed by `pdfcer_gui_base::sign::default_rect` — so the remedy offered
        // is the one that exists.
        E::AppearanceOverflow { .. } => t::appearance_overflow(&detail),
        // The refusal whose own advice this shell cannot follow: it ends
        // "sign again with a larger reserve" and there is no control that sets
        // one. `pdfcer_gui_base::sign::prepare`'s note argues why asking would be handing
        // the operator arithmetic.
        E::ReservationTooSmall { .. } => t::reservation_too_small(&detail),
        // A requested timestamp failed. The engine never falls back to an
        // untimestamped signature, so the sentence names the one way to get one.
        E::Timestamp(_) => t::timestamp_refused(&detail),
        // No arm for `Edit(FieldAuthoring(DottedPartialName))`, deliberately,
        // and this comment is the record of why — the engine's own doc names
        // `sign` among that variant's raisers, so its absence here looks like
        // an omission.
        //
        // The engine raises it on the CREATE path only, and this shell never
        // takes that path. `pdfcer_gui_base::sign::Placement::ExistingField { name }` is
        // the only thing that sets `SignRequest::field_name`, and its `name`
        // comes from a list of fields the open document already has — so the
        // engine's `existing.contains(n)` branch is taken and it reuses the
        // field instead of authoring one. Where a period in that name is
        // **correct**: `Approvals.Engineer` is a legitimate nested placeholder
        // to sign into, which is the shape a title block on a drawing leaves,
        // and the engine allows it for exactly that reason.
        //
        // An arm here would word a refusal no operator can provoke. If this
        // shell ever grows a "name a NEW signature box" control, the arm and
        // its sentence are wanted then — and the sentence must say *the name
        // of a new signature box*, because a flat *"a signature box's name
        // cannot contain a dot"* would be false and would stop an operator
        // trying a nested box that signs perfectly well.
        _ => t::engine_refused(&detail),
    }
}

#[cfg(test)]
mod tests {
    use super::worded;
    use pdfcer_sign::sign::apply::SignApplyError as E;

    /// **A seed-value refusal is worded as the author's rule, and every
    /// other refusal is not.**
    #[test]
    fn only_a_seed_value_refusal_blames_the_documents_author() {
        let authors_rule = [
            E::SeedValueViolated {
                name: "SignHere".to_owned(),
                constraint: "Reasons one of: Approved".to_owned(),
            },
            E::SeedValueUnevaluable {
                name: "SignHere".to_owned(),
                what: "/Cert".to_owned(),
            },
        ];
        for error in authors_rule {
            let sentence = worded(&error);
            assert!(
                sentence.contains("prepared this document"),
                "a seed-value refusal must name the document's author: {sentence}"
            );
            assert!(sentence.contains("not a limit in pdfcer"), "{sentence}");
        }

        // pdfcer's own limits keep pdfcer as the subject.
        let ours = worded(&E::ReservationTooSmall {
            needed: 20_000,
            reserved: 12_288,
        });
        assert!(!ours.contains("prepared this document"), "{ours}");
        assert!(ours.contains("pdfcer reserves a fixed amount"), "{ours}");
    }

    /// **A field that cannot be used sends the operator back to the form.**
    #[test]
    fn an_unusable_field_offers_the_other_two_routes() {
        let sentence = worded(&E::FieldAlreadySigned {
            name: "SignHere".to_owned(),
        });
        assert!(sentence.contains("Choose another box"), "{sentence}");
        assert!(sentence.contains("place your own"), "{sentence}");
    }

    /// **The appearance-overflow refusal does not repeat advice this shell
    /// cannot take.**
    #[test]
    fn the_overflow_refusal_offers_a_remedy_this_window_has() {
        let sentence = worded(&E::AppearanceOverflow {
            lines: 4,
            width: 180.0,
            height: 60.0,
            min_size: 4.0,
        });
        assert!(
            sentence.contains("Shorten or clear the reason"),
            "{sentence}"
        );
        assert!(
            sentence.contains("do not draw anything on the page"),
            "the alternative that always works is named: {sentence}"
        );
    }
}
