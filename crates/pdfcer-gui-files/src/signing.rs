//! # `app::files::signing` — the pickers the signing features open
//!
//! The PKCS#12 certificate to sign with, the targets a new digital ID and a
//! shared certificate are written to, and the validation-evidence files.
//! Present only with `signing`.

use std::path::PathBuf;

use super::{Picked, from_env, seeded};

/// The harness seam for [`pick_certificate`] — the `.pfx`/`.p12` a driven
/// check signs with.
pub const DIAG_CERTIFICATE_PATH: &str = "PDFCER_DIAG_CERTIFICATE_PATH"; // ui-text-exempt: an environment variable name, never displayed
/// Answers [`pick_new_digital_id_target`] in driven runs.
pub const DIAG_DIGITAL_ID_PATH: &str = "PDFCER_DIAG_DIGITAL_ID_PATH"; // ui-text-exempt: an environment variable name, never displayed
/// Answers [`pick_shared_certificate_target`] in driven runs.
pub const DIAG_SHARE_CERTIFICATE_PATH: &str = "PDFCER_DIAG_SHARE_CERTIFICATE_PATH"; // ui-text-exempt: an environment variable name, never displayed

/// **The certificate file to sign with** — a PKCS#12 `.pfx` or `.p12`.
#[must_use]
pub fn pick_certificate() -> Picked {
    if let Some(answer) = seeded(DIAG_CERTIFICATE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // `answer` is NOT interpolated, unlike every sibling in this
            // file, and the asymmetry is deliberate: this path names the file
            // holding the operator's private key, and a trace is kept as
            // evidence. Whether a path was supplied is the whole diagnostic
            // question; which path it was is not ours to publish.
            format!(
                "certificate-picked source=env chosen={}",
                u8::from(matches!(answer, Picked::Path(_)))
            )
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::sign::certificate_picker_title())
        .add_filter(
            pdfcer_gui_base::text::sign::certificate_filter(),
            &["pfx", "p12"],
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed. See above for why
        // the path itself is absent.
        format!(
            "certificate-picked source=native chosen={}",
            u8::from(matches!(answer, Picked::Path(_)))
        )
    });
    answer
}

/// **Where to save a new digital ID** — a `.pfx` holding a private key.
#[must_use]
pub fn pick_new_digital_id_target(suggested: &std::path::Path) -> Picked {
    use pdfcer_gui_base::text::digital_id as t;
    pick_key_file_target(
        "digital-id", // ui-text-exempt: a trace token, never displayed
        DIAG_DIGITAL_ID_PATH,
        suggested,
        (t::save_title(), t::pfx_filter(), "pfx"), // ui-text-exempt: a file extension
    )
}

/// **Where to save a digital ID's public certificate** — a `.cer` to send.
#[must_use]
pub fn pick_shared_certificate_target(suggested: &std::path::Path) -> Picked {
    use pdfcer_gui_base::text::digital_id as t;
    pick_key_file_target(
        "share-certificate", // ui-text-exempt: a trace token, never displayed
        DIAG_SHARE_CERTIFICATE_PATH,
        suggested,
        (t::share_title(), t::cer_filter(), "cer"), // ui-text-exempt: a file extension
    )
}

/// A typed save whose trace says only whether a path was chosen, never which:
/// [`pick_certificate`]'s rule, because these files sit beside a private key.
fn pick_key_file_target(
    token: &str,
    seam: &str,
    suggested: &std::path::Path,
    (title, filter, ext): (&str, &str, &str),
) -> Picked {
    let (source, answer) = if let Some(answer) = from_env(std::env::var_os(seam)) {
        ("env", answer) // ui-text-exempt: a trace token, never displayed
    } else {
        let mut dialog = pdfcer_gui_filedialog::FileDialog::new()
            .set_title(title)
            .add_filter(filter, &[ext]);
        if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(name) = suggested.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
        let picked = dialog.save_file().map_or(Picked::Cancelled, Picked::Path);
        ("native", picked) // ui-text-exempt: a trace token, never displayed
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "{token}-picked source={source} chosen={}",
            u8::from(matches!(answer, Picked::Path(_)))
        )
    });
    answer
}

/// The seam for [`pick_validation_evidence`]: `;`-separated paths.
pub const DIAG_EVIDENCE_FILES: &str = "PDFCER_DIAG_EVIDENCE_FILES"; // ui-text-exempt: an environment variable name, never displayed

/// **Ask for the certificate, CRL and OCSP files Add validation evidence…
/// embeds.** Empty means cancelled.
#[must_use]
pub fn pick_validation_evidence() -> Vec<PathBuf> {
    let (source, answer) = if let Some(raw) = std::env::var_os(DIAG_EVIDENCE_FILES) {
        let text = raw.to_string_lossy().into_owned();
        let paths = text
            .split(';')
            .filter(|part| !part.is_empty())
            .map(PathBuf::from)
            .collect();
        ("env", paths)
    } else if let Some(paths) = pdfcer_gui_filedialog::keyed::take_answer(DIAG_EVIDENCE_FILES) {
        ("later", paths) // ui-text-exempt: trace token
    } else {
        pdfcer_gui_filedialog::keyed::ask_as(DIAG_EVIDENCE_FILES);
        let t = pdfcer_gui_base::text::evidence::picker_title();
        let paths = pdfcer_gui_filedialog::FileDialog::new()
            .set_title(t)
            .add_filter(
                pdfcer_gui_base::text::evidence::picker_filter(),
                &["cer", "crt", "der", "pem", "crl", "ocsp", "ors", "resp"],
            )
            .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
            .pick_files()
            .unwrap_or_default();
        ("native", paths)
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("evidence-picked source={source} n={}", answer.len())
    });
    answer
}
