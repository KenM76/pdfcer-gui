//! The pages checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod bates_batch;
pub mod bates_scripted;
/// What another program copied becomes a new PDF, or pages after this one.
pub mod clip_pages;
pub mod drop_onto_thumbnails;
pub mod extract_pages_labels;
/// **Insert blank pages** — several sheets land as separate page objects, of
/// the chosen size, and one undo removes them.
pub mod insert_blank_pages;
pub mod labels_scripted;
pub mod page_boxes;
/// The colour render notes and View ▸ Display ▸ Skip tiny details.
pub mod page_boxes_view;
pub mod page_clipboard;
pub mod page_crop_boxes;
pub mod page_crop_even;
pub mod page_crop_white;
/// **A page dragged out of one open document and into another**, through a
/// spring-loaded tab — the operator's request, end to end.
pub mod page_drag_between_documents;
pub mod page_labels_follow;
pub mod page_ops;
pub mod page_print_boxes;
/// Fit onto a new sheet scales the drawing by the factor the window quoted.
pub mod page_scale;
pub mod page_size;
pub mod page_tabs_chooser;
pub mod pages_drag;
pub mod pagestamps_scripted;
/// Pages ▸ Split… writes the files its preview listed, by each rule.
pub mod split_pages;
