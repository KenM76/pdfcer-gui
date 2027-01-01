//! The navigation checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// Attach a file to a page as a marker from Markup.
pub mod attach_file;
/// Attach a WAV recording to a page from Markup.
pub mod attach_sound;
pub mod attachment_clip;
pub mod attachments;
pub mod block_nav;
/// A bookmark can be written into a document that has no outline.
pub mod bookmark_add;
/// A bookmark subtree can be copied and pasted (O59).
pub mod bookmark_clipboard;
pub mod bookmark_dest;
pub mod bookmark_edit;
pub mod bookmark_move;
pub mod filelink_prompt;
/// Pages inserted from a file bring their bookmarks and named destinations.
pub mod insert_outline;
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
/// A layer edit that would lose the document's layer settings is refused in words.
pub mod layer_refused;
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
pub mod point_destination;
/// File ▸ Export ▸ the QDF round trip, and its stale-base refusal.
pub mod structure_round_trip;
pub mod table_nav;
/// Part of a tagged paragraph underlined: the structure tree's gap is said.
pub mod tagged_underline;
/// The Tags panel: the tree, picking, the outline.
pub mod tags_pick;
pub mod weblink_prompt;
