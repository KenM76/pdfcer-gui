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
pub mod clipboard_mode;
pub mod copy_as_vector;
pub mod copy_as_vector_scripted;
/// A selection copied in one window pastes as objects in another.
pub mod cross_window_paste;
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
pub mod object_clipboard;
pub mod objects_multiselect;
/// A picture another program copied pastes at the pointer; the newer copy wins.
pub mod os_image_paste;
/// Ctrl+V pastes another program's picture when the clipboard holds no text.
pub mod paste_chord;
pub mod path_extend_open;
pub mod picture_opacity_shown;
/// The Objects panel says where each placed drawing on the page is drawn.
pub mod placed_drawings;
pub mod read_image_copy;
pub mod region_commands;
/// The Region tool's right-click menu offers every region verb.
pub mod region_menu;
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
/// A snapshot box's outline marches and the page inside it holds still.
pub mod snapshot_ants;
/// A snapshot box stays on its page area through a zoom.
pub mod snapshot_box;
/// Copy with a snapshot box laid puts the box on the clipboard, cut to it.
pub mod snapshot_copy;
/// The snapshot resolution typed in Settings survives a restart.
pub mod snapshot_dpi;
/// A snapshot box moves, resizes and clears with its tool.
pub mod snapshot_grips;
/// A snapshot copy pastes back into pdfcer as a drawing, not a picture.
pub mod snapshot_paste;
pub mod snapshot_picture;
pub mod snapshot_save;
pub mod snapshot_two_copies;
/// A typed move and turn applied together are one Undo.
pub mod typedonestep;
/// A typed X over several selected objects moves them together, as one Undo.
pub mod typedseveral;
pub mod typedturn;
pub mod undo_redo;
/// The Undo and Redo buttons name the step they would take.
pub mod undo_tips;
pub mod vector_paste_cut;
