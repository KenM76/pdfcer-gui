//! The files checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// A letter a subset lacks is added from its installed face.
pub mod augment_subset;
pub mod compact_brotli;
pub mod compact_classes;
pub mod compact_closeness;
pub mod compact_compare;
pub mod compact_content;
pub mod compact_fonts;
pub mod compact_pictures;
pub mod compact_profile;
pub mod compact_profile_fonts;
pub mod compact_reach;
pub mod compact_round;
pub mod compact_save;
pub mod compact_target;
pub mod compact_version;
pub mod compact_web;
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
pub mod embed_bundled;
pub mod embed_fonts;
/// Export to DXF: the file reaches disk, and its contents agree with the
/// counts the shell reported.
pub mod export_dxf;
pub mod export_dxf_options;
pub mod export_dxf_pages;
pub mod export_form_data;
pub mod export_image_emf;
/// File ▸ Export image writes JPEG XL.
pub mod export_image_jxl;
/// File > Export image writes one EMF per separation plate.
pub mod export_image_plates;
pub mod export_image_standard;
pub mod export_keep_text;
pub mod export_remembered;
pub mod export_tables_choices;
pub mod export_tables_scripted;
pub mod export_text;
pub mod export_word_scripted;
pub mod import_text;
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
pub mod shrink_pictures;
pub mod smooth_pictures;
pub mod store_appearances;
/// A letter an embedded subset outlines but never showed can be typed.
pub mod subset_glyph;
pub mod title_build_stamp;
pub mod unembed_fonts;
