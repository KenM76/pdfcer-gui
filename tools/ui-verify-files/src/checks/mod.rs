//! The files checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// **O326** — Tools > Compare lists an older version's changes, jumps to one
/// and marks them as comments.
pub mod compare_documents;
/// **O173's ask-once offer**, and the only check in the suite that has to
/// UNDO the sandbox's own seed before it can measure anything — see its header.
pub mod default_app_offer;
/// A picture dropped on a page lands where it was dropped, through the
/// scripted pointer's `drop` step.
pub mod dropped_file;
/// A PDF dropped on an open document asks whether to open, insert or place it.
pub mod dropped_pdf;
/// A text file dropped on the window becomes pages after the one on screen.
pub mod dropped_text;
pub mod info_entries;
pub mod load_anomalies;
pub mod new_document;
pub mod new_document_size;
/// The Objects panel says where its list and the page disagree.
pub mod object_disagreements;
/// Open in Acrobat asks, cancels cleanly, and hands the file to the configured viewer.
pub mod open_in_acrobat;
/// Open several documents from one Open.
pub mod open_many;
pub mod pagetree_guard;
/// The Properties panel's document-metadata half: a title typed into it
/// reaches the file, and an undo takes it back out of the box too.
pub mod properties_metadata;
pub mod quit_unsaved;
pub mod recovery_losses;
pub mod repair_form_fonts;
pub mod save_after_edit;
pub mod save_as;
pub mod save_copy;
pub mod save_in_place;
pub mod store_appearances;
pub mod title_build_stamp;
