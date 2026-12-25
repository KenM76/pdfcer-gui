//! The annots checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod annot_angle_typed;
/// Several annotations, one locked, deleted by one Delete and restored by one Undo.
pub mod annot_delete_many;
/// Reading a selected mark's colour and icon on any subtype.
pub mod annot_facts;
/// Hide, print and show an annotation again from Properties and Comments.
pub mod annot_flags;
/// Several annotations, one locked, dragged together and restored by one Undo.
pub mod annot_group_drag;
/// Two markups resized and turned by one grip drag each, one undo step each.
pub mod annot_group_scale;
/// Several markups, a link and a ce dimension selected and aligned as one undo step.
pub mod annot_multiselect;
pub mod annot_restyle;
/// **The ninth handle on an ANNOTATION** — draw a shape, grab the rotate
/// handle, and it turns.
pub mod annot_rotate;
/// An Align over more annotations than one undo step holds, refused with a reason.
pub mod annot_too_many;
pub mod callout_live;
pub mod clipboard_annotation;
/// **The one assertion no unit test in this workspace can make** — what is
/// actually on the operating system's clipboard after Ctrl+C.
pub mod cloud_border;
pub mod comment_note;
pub mod comment_popup;
/// A comment copied in one window pastes as a comment in another.
pub mod cross_window_comment;
pub mod custom_stamp;
/// In Review a dropped picture or drawing becomes a stamp; Read places nothing.
pub mod drop_stamp;
pub mod foreign_icon_name;
pub mod freehand_arrowheads;
pub mod freehand_detail;
/// An open dock's hide arrow sits on its inner edge, clear of every tab.
pub mod hide_arrow;
pub mod highlight_shapes;
pub mod ink_stroke_edit;
pub mod line_end_shape;
pub mod line_weight_kept;
pub mod line_weights;
pub mod markup_band;
pub mod markup_click_through;
/// Make a markup part of the page from its right-click menu.
pub mod markup_flatten;
pub mod markup_move;
pub mod markup_node_edit;
/// A Review shape drawn with the pen set to draw on the page.
pub mod markup_on_page;
/// A new markup is drawn in Acrobat's red, measured off the screen.
pub mod markup_palette;
/// Nudging, duplicating, re-stacking and typing the size of a markup shape.
pub mod markup_place;
pub mod markup_rectangle;
pub mod markup_reshape;
pub mod markup_resize_preview;
pub mod markup_shapes;
/// Markup ▸ Style — a ribbon group whose one item the manifest declared at S2
/// and no renderer ever drew, so it shipped as a caption over an empty band.
pub mod markup_style;
pub mod markup_text_tools;
/// A key typed mid-line is previewed where the commit puts it.
pub mod mid_line_preview;
/// In Review a copied picture pastes as a stamp.
pub mod paste_stamp;
pub mod point_click_delete;
/// A comment stored as formatted text names its formatting in the panel.
pub mod rich_comment;
pub mod shape_preview;
pub mod snap_markup;
pub mod stamp_collection;
pub mod stamp_dialog_reopen;
pub mod stamp_size;
pub mod stamp_size_properties;
/// A strikethrough says where its line's height came from.
pub mod strike_source;
pub mod stroke_style;
pub mod text_annot;
pub mod text_annot_focus;
/// Marking a text selection — underline, strikeout, squiggly — and the
/// control correctly disabled without one.
pub mod text_markup;
/// Ctrl+U marks the characters themselves, reads back pressed, and toggles off.
pub mod tied_underline;
