//! The notes for a file opened without the password that protects only its
//! attachments, on open and after each save.

/// `n` with `one` or `many` after it.
fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// On open: `locked` streams stay encrypted. `keyless` is whether the open
/// recovered no key, so the pages read and only the attachments are locked.
#[must_use]
pub fn on_open(locked: usize, keyless: bool) -> String {
    if keyless {
        let items = count(locked, "attached file stays", "attached files stay");
        format!(
            "Opened without the password: the pages read normally, but {items} \
             encrypted and cannot be opened or saved out. Edits and saves keep them as they \
             are."
        )
    } else {
        let items = count(locked, "attached file uses", "attached files use");
        format!(
            "{items} an encryption this file does not define, so they cannot be read. \
             Edits and saves keep them as they are."
        )
    }
}

/// After a save: `n` attachments added since opening were written unencrypted.
#[must_use]
pub fn unencrypted(n: usize) -> String {
    let items = count(n, "attachment was", "attachments were");
    format!(
        "{items} saved unencrypted: this file was opened without its password, so anyone can \
         read what was attached without it."
    )
}

/// After a save: `n` locked attachments were removed.
#[must_use]
pub fn removed(n: usize) -> String {
    let items = count(n, "removed attachment is", "removed attachments are");
    format!(
        "{items} gone from the document, but the earlier version kept inside the file still \
         holds it, encrypted."
    )
}
