//! The name of **Security ▸ Remove old passwords…**, which the Security notes
//! quote as the remedy. The rest of its wording is
//! `pdfcer_gui_privacy::text::purge_passwords`.

use pdfcer_gui_foundation::commandtext::CommandText;

/// `file.purge_password_values`.
#[must_use]
pub const fn file_purge_password_values() -> CommandText {
    CommandText::new(
        "Remove old passwords…",
        "A form saved more than once can still hold every password ever typed \
         into its password fields, hidden in earlier versions inside the file. \
         This checks for them and writes a new copy with none left. It is \
         refused on a signed document because it rewrites every byte the \
         signature covers.",
    )
}
