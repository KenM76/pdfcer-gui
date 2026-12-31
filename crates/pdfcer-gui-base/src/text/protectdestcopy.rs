//! # `text::protectdestcopy` — where a protected or signed copy goes
//!
//! The destination choice the Encrypt / Permissions window and the Sign window
//! both show, stated once.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/protectdestcopy.md`.

/// The heading over the destination radios.
#[must_use]
pub const fn destination_heading() -> &'static str {
    "Where should the protected document go?"
}

/// The safe destination, and the default.
#[must_use]
pub const fn destination_new_file() -> &'static str {
    "A new file — you choose the name"
}

/// Why the default is the default.
#[must_use]
pub const fn destination_new_file_tooltip() -> &'static str {
    "The document you have open is left exactly as it is, and the file it came from is untouched."
}

/// The destination that replaces the source document. Names the file.
#[must_use]
pub fn destination_replace(file_name: &str) -> String {
    format!("Replace {file_name} with the protected document")
}

/// The consequence of replacing, stated where it is chosen.
#[must_use]
pub const fn destination_replace_tooltip() -> &'static str {
    "The file on disk is overwritten. Nothing in this document is lost, but the version you had — protected or not — is gone unless you kept a copy of it yourself."
}

/// The acknowledgement asked for only when the operator has chosen to replace.
#[must_use]
pub fn overwrite_acknowledgement_checkbox(file_name: &str) -> String {
    format!("I understand that {file_name} will be REPLACED by the protected document.")
}

/// The title on the system file-save dialog.
#[must_use]
pub const fn save_dialog_title() -> &'static str {
    "Save protected document"
}

/// The control that closes without writing.
#[must_use]
pub const fn cancel_button() -> &'static str {
    "Close without changing anything"
}
