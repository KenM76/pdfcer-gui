//! # `text::security` — the Security tab's Encrypt, Permissions and Trust
//! commands, and the captions of their groups
//!
//! Design and rationale: `docs/modules/pdfcer-gui-commandtext/text/security.md`.

use super::CommandText;

/// The **Security** group's caption, on the File tab.
#[must_use]
pub const fn group_file_security() -> &'static str {
    "Security"
}

/// The **Trust** group's caption, on the Security tab.
#[must_use]
pub const fn group_trust() -> &'static str {
    "Trust"
}

/// `file.trust_web_sites`
#[must_use]
pub const fn file_trust_web_sites() -> CommandText {
    CommandText::new(
        "Web sites…",
        "Choose whether a web link in any document asks first, opens or is \
         refused, and change or forget the answers kept for each site.",
    )
}

/// `file.trust_ask_files`
#[must_use]
pub const fn file_trust_ask_files() -> CommandText {
    CommandText::new(
        "Ask before opening other files",
        "While this is on, a link that opens another file asks first. A link \
         into another PDF opens it here without asking either way.",
    )
}

/// `file.trust_play_3d`
#[must_use]
pub const fn file_trust_play_3d() -> CommandText {
    CommandText::new(
        "Play 3D content",
        "While this is on, a 3D model opens when you ask for it. While it is \
         off, a model asks first, and you can trust its document once or \
         always.",
    )
}

/// `file.encrypt` — the password.
#[must_use]
pub const fn file_encrypt() -> CommandText {
    CommandText::new(
        "Encrypt…",
        "Put a password on this document, change the password it has, or take \
         the protection off again. It writes a new file rather than changing \
         the one you have open, and it is refused on a signed document because \
         it rewrites every byte the signature covers.",
    )
}

/// `file.permissions` — what the document says it allows.
#[must_use]
pub const fn file_permissions() -> CommandText {
    CommandText::new(
        "Permissions…",
        "Choose what a protected document says it allows — printing, copying, \
         changing, form filling and the rest. These are a request to the \
         program that opens the file, not a lock: only the password keeps \
         anyone out. Changing them needs the owner password.",
    )
}
