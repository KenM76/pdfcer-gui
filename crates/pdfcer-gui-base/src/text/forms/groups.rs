//! # `text::forms::groups` — every word the Field-groups section says
//!
//! The copy for `pdfcer_gui::panels::forms::groups`, which is the shell's route to
//! `EditSession::delete_field_group` and its companion
//! `EditSession::field_group_deletion_preview`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/forms/groups.md`.

/// **The preview refused** — the decline-channel wording, without the name.
#[must_use]
pub const fn field_group_preview_declined() -> &'static str {
    "pdfcer could not work out what deleting that field group would remove, so nothing was \
     changed. The document is exactly as it was."
}

/// **The deletion refused, after the operator confirmed** — the decline-channel
/// wording. See [`field_group_preview_declined`] for why the name is absent.
#[must_use]
pub const fn field_group_delete_declined() -> &'static str {
    "That field group was not deleted \u{2014} pdfcer declined the change and the form is \
     unchanged. Nothing was removed."
}

#[cfg(test)]
mod tests {}
