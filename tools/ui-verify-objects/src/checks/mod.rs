//! The objects checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// O263: Align left edges moves every box, in one undo.
pub mod align_left;
pub mod alignmixed;
pub mod bezier_handle;
pub mod chunk_band;
pub mod chunk_click;
pub mod chunk_empty;
pub mod chunk_ghost;
pub mod chunk_ghost_pixels;
pub mod chunk_multi_move;
/// A click passes through an image's fully clear pixels to the ink beneath.
pub mod clear_pixels;
pub mod deeper_rung_delete;
pub mod delete_key;
pub mod form_leaf_descend;
pub mod form_leaf_move;
pub mod form_node_move;
pub mod form_part_copy;
pub mod form_part_delete;
pub mod form_selection;
pub mod form_style;
pub mod form_text_reshape;
pub mod group_drag;
pub mod group_in_form;
pub mod group_markups;
pub mod group_objects;
/// Arrow keys over several annotations, several form fields, or a ce dimension.
pub mod groupnudge;
pub mod handle_grab_offset;
/// O285: an SVG and an EMF placed through Insert image, without the mouse.
pub mod insert_drawing;
/// Insert an image: the picture reaches the page, and the resolution the
/// window promised is the one the document reports.
pub mod insert_image;
pub mod insert_image_place;
pub mod leafplace;
pub mod leaftransform;
pub mod multi_node;
pub mod nodeshape;
pub mod nudgecontent;
pub mod objects_multiselect;
pub mod path_extend_open;
pub mod picture_opacity_shown;
/// The Objects panel says where each placed drawing on the page is drawn.
pub mod placed_drawings;
pub mod resize;
pub mod restack;
pub mod rotate;
/// **The selection filter is load-bearing, not decorative** — switching a
/// class off changes what the next click on the same pixel selects.
pub mod select_filter;
/// Copy, Cut and Duplicate over several annotations, a page object, a drawing part.
pub mod selection_clip;
/// Double, triple and Shift+arrow selection, a drag over text, rotated carets.
pub mod selection_gestures;
pub mod shift_constrains;
pub mod shift_snaps_direction;
pub mod smart_select;
pub mod snap_image;
/// A typed move and turn applied together are one Undo.
pub mod typedonestep;
/// A typed X over several selected objects moves them together, as one Undo.
pub mod typedseveral;
pub mod typedturn;
pub mod undo_redo;
/// The Undo and Redo buttons name the step they would take.
pub mod undo_tips;
