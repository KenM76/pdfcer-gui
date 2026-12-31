//! # `keyless` — a file opened without the password its attachments need
//!
//! ISO 32000-1 §7.6.5 lets a file encrypt only its embedded files. Opened
//! without the password, the engine reads the pages and keeps every
//! encrypted stream as stored (`DocumentEncryption::locked_streams`); a save
//! reports what it did with them (`SaveReport::keyless`).
//!
//! # Contract
//!
//! - [`on_open`] and [`after_save`] are the only open-time and after-save
//!   notes about the file's encryption: each carries the RC4 note
//!   (`crate::rc4`) and this module's.
//! - An attachment added since opening and saved unencrypted is reported on
//!   every save that writes one, as the engine asks of a shell.
//! - Traces `keyless-open locked= key=` and
//!   `keyless-save carried= removed= unencrypted=`.

use pdfcer_model::writer::{KeylessSave, SaveReport};

use pdfcer_gui_base::opendoc::OpenDoc;

use crate::text::keyless as t;

/// The open-time notes about `doc`'s encryption.
#[must_use]
pub fn on_open(doc: &OpenDoc) -> Vec<String> {
    let mut notes: Vec<String> = crate::rc4::on_open(doc).into_iter().collect();
    notes.extend(locked_note(doc));
    notes
}

/// The after-save notes about what `report`'s save did to the encryption.
#[must_use]
pub fn after_save(report: &SaveReport) -> Vec<String> {
    let mut notes: Vec<String> = crate::rc4::after_save(report.rc4_keystream_reused)
        .into_iter()
        .collect();
    if let Some(keyless) = &report.keyless {
        notes.extend(save_notes(keyless));
    }
    notes
}

fn locked_note(doc: &OpenDoc) -> Option<String> {
    let document = doc.session.document();
    let encryption = document.encryption()?;
    let locked = encryption.locked_streams().len();
    let key = encryption.has_key();
    if locked == 0 && key {
        return None;
    }
    // ui-text-exempt: diagnostic trace, never displayed
    pdfcer_gui_foundation::diag::trace(|| format!("keyless-open locked={locked} key={key}"));
    (locked > 0).then(|| t::on_open(locked, !key))
}

fn save_notes(keyless: &KeylessSave) -> Vec<String> {
    let unencrypted = keyless.unencrypted_attachments.len();
    pdfcer_gui_foundation::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed
            "keyless-save carried={} removed={} unencrypted={unencrypted}",
            keyless.locked_carried, keyless.locked_removed
        )
    });
    let mut notes = Vec::new();
    if unencrypted > 0 {
        notes.push(t::unencrypted(unencrypted));
    }
    if keyless.locked_removed > 0 {
        notes.push(t::removed(keyless.locked_removed));
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_that_wrote_nothing_unencrypted_says_nothing() {
        let mut keyless = KeylessSave::default();
        keyless.locked_carried = 3;
        assert!(save_notes(&keyless).is_empty());
    }

    #[test]
    fn every_unencrypted_attachment_and_removal_is_counted() {
        let mut keyless = KeylessSave::default();
        keyless.locked_removed = 1;
        keyless.unencrypted_attachments = vec![pdfcer_model::object::ObjId::new(7, 0); 2];
        let notes = save_notes(&keyless);
        assert_eq!(notes.len(), 2);
        assert!(
            notes[0].starts_with("2 attachments were saved unencrypted"),
            "{}",
            notes[0]
        );
        assert!(
            notes[1].starts_with("1 removed attachment is gone"),
            "{}",
            notes[1]
        );
    }

    #[test]
    fn a_keyless_open_says_the_pages_read() {
        assert!(t::on_open(1, true).contains("but 1 attached file stays encrypted"));
        assert!(t::on_open(2, false).starts_with("2 attached files use"));
    }
}
