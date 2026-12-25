//! The pages checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// Attach a file to a page as a marker from Markup.
pub mod attach_file;
/// Attach a WAV recording to a page from Markup.
pub mod attach_sound;
pub mod attachment_clip;
pub mod attachments;
pub mod bates_batch;
pub mod bates_scripted;
pub mod block_nav;
/// A bookmark can be written into a document that has no outline.
pub mod bookmark_add;
/// A bookmark subtree can be copied and pasted (O59).
pub mod bookmark_clipboard;
pub mod bookmark_dest;
pub mod bookmark_edit;
pub mod bookmark_move;
/// What another program copied becomes a new PDF, or pages after this one.
pub mod clip_pages;
pub mod drop_onto_thumbnails;
pub mod extract_pages_labels;
pub mod filelink_prompt;
/// **Insert blank pages** — several sheets land as separate page objects, of
/// the chosen size, and one undo removes them.
pub mod insert_blank_pages;
/// Pages inserted from a file bring their bookmarks and named destinations.
pub mod insert_outline;
pub mod labels_scripted;
/// Put a selected object or annotation on a layer.
pub mod layer_assign;
/// Create, rename and delete a layer from the Layers panel.
pub mod layer_authoring;
/// Merge a layer into another and flatten all, from the Layers panel.
pub mod layer_combine;
/// Folders and moves in the Layers panel's tree.
pub mod layer_folders;
/// A parent switch carries its sublayers; a band skips hidden layers; Objects headings.
pub mod layer_hiding;
pub mod layers_membership;
pub mod layers_search;
pub mod link_follow;
/// Picking a named destination for a link from a list.
pub mod link_named;
/// Moving, resizing, copying and deleting a link, its quads following its box.
pub mod link_quads;
/// Drawing a link and repointing a selected one.
pub mod links;
/// Markup ▸ Media clip: a dragged region carries the clip, its type and its choices.
pub mod media_clip;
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
pub mod point_destination;
/// Pages ▸ Split… writes the files its preview listed, by each rule.
pub mod split_pages;
/// File ▸ Export ▸ the QDF round trip, and its stale-base refusal.
pub mod structure_round_trip;
pub mod table_nav;
/// Part of a tagged paragraph underlined: the structure tree's gap is said.
pub mod tagged_underline;
/// The Tags panel: the tree, picking, the outline.
pub mod tags_pick;
pub mod weblink_prompt;
