//! # `app::actions::sign` — the arm that signs a document
//!
//! The verb is `pdfcer_gui_signdialog::verbs::sign`; this arm hands it the
//! open document and reports its outcome to the Sign window.

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use crate::sign::Outcome;

/// Whether `action` is the one this module handles.
#[must_use]
pub fn claims(action: &Action) -> bool {
    matches!(action, Action::SignDocument { .. })
}

/// **Sign the open document and write it where the operator chose.**
pub fn apply(app: &mut PdfcerApp, action: &Action) {
    let Action::SignDocument {
        certificate,
        passphrase,
        authored,
        target,
        replace,
    } = action
    else {
        return;
    };
    let doc = match &mut app.status {
        Status::Open(doc) => Some(&mut **doc),
        _ => None,
    };
    let outcome = pdfcer_gui_signdialog::verbs::sign::run(
        doc,
        certificate,
        passphrase,
        authored,
        target,
        *replace,
        &super::signing::HOST,
    );
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        //
        // `written=` rather than the outcome Debug-formatted, because a
        // check parses this line and `{:?}` on a domain type is a spelling
        // nobody chose.
        format!(
            "sign-applied written={} replaced={}",
            u8::from(matches!(outcome, Outcome::Written { .. })),
            u8::from(*replace),
        )
    });
    app.dialogs.sign_outcome(outcome);
}
