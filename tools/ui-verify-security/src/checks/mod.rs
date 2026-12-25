//! The security checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod annot_delete_gate;
pub mod cut_gate;
/// Create a self-signed digital ID in the Sign window and sign with it.
pub mod digital_id;
/// An encrypted file edits under its password, or offers its owner password.
pub mod encrypted_edit;
/// The same defect one `/Subtype` along: a certified document's FORM FIELDS.
pub mod field_delete_gate;
pub mod password_fill;
pub mod password_prompt;
/// O119, driven — Security ▸ Security reports the document's own state and refuses
/// a signed document instead of drawing a form. ⚠ Written and NOT RUN.
pub mod protect;
pub mod purge_passwords_scripted;
/// Edits to an RC4 file wait for the operator, and a save says what they cost.
pub mod rc4_append;
pub mod redact_chunk;
pub mod redact_image_warning;
pub mod redact_plural;
pub mod redact_preview;
pub mod redact_selection;
/// **Redaction** — the removed text is proved gone by a byte scan of the saved file.
pub mod redaction;
pub mod redaction_reach;
/// Remove metadata writes a copy without the items ticked.
pub mod remove_metadata;
pub mod revocation_sources;
pub mod revocation_verdict;
/// Document properties ▸ Security notes and the open-time wrapper warning.
pub mod security_notes;
/// A password typed into an earlier saved version is said, field and version.
pub mod security_passwords;
/// The Security tab's two bands, and the rail's snapshot row.
pub mod security_tab;
pub mod signature_save;
pub mod signing;
/// Security ▸ Trust's switches flip and are saved; Web sites… forgets a site.
pub mod trust;
pub mod trust_store;
