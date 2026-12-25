//! The forms checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// Insert a form's pages to make orphaned widgets, then register one back.
pub mod adopt_widget;
pub mod autosize_overflow;
pub mod button_action;
/// A push button takes a picture, moves its caption beside it, and loses it.
pub mod button_icon;
/// A picture pasted while a push button is selected becomes its picture.
pub mod button_icon_paste;
/// View ▸ Display ▸ Highlight fields tints every fillable field, canvas only.
pub mod button_looks;
pub mod canvas_choice_fill;
/// Choose a check box's mark from Properties.
pub mod check_mark;
pub mod checkbox_resize;
/// Give a multi-select list several default choices from Properties.
pub mod choice_defaults;
/// The in-place field editor sets text in the field's own layout.
pub mod field_carets;
/// Several form fields duplicated, cut and pasted, each as one undo step.
pub mod field_clip_many;
pub mod field_clipboard;
/// Several form fields deleted by one Delete as one undo step.
pub mod field_delete_many;
pub mod field_delete_panel;
pub mod field_extras;
/// Several form fields dragged together by any member, as one undo step.
pub mod field_group_drag;
pub mod field_highlight;
pub mod field_menu;
/// Several form fields selected by Shift-click and marquee, aligned as one undo step.
pub mod field_multiselect;
pub mod field_notes;
pub mod field_outline;
/// A text field calculated from others and given a range, from Properties.
pub mod field_scripts;
pub mod field_shading;
/// A Shift-marquee adds form fields to the selection; a Ctrl-marquee removes them.
pub mod fieldbandmerge;
pub mod fields_redrawn;
pub mod form_by_name;
pub mod form_field;
pub mod form_fill;
pub mod form_fillable;
pub mod form_ghost;
pub mod form_groups;
pub mod form_pages;
pub mod form_preview;
pub mod form_preview_choices;
pub mod form_widgets;
/// **Where to click so that a form-field selection CHANGES**, shared by the
/// three checks that author a field and then try to select it.
pub mod formaim;
pub mod forms_spotlight;
/// Forms ▸ Style's width reaches the next placed field.
pub mod forms_style;
/// The **typed** route to a resize — the Properties panel's X/Y/W/H fields.
pub mod geometry_fields;
/// A form's pages inserted into a plain document bring their fields.
pub mod insert_fields;
pub mod new_radio_mark;
/// A radio button joining a group by paste, by its group row and by rename.
pub mod radio_group;
pub mod static_xfa_fill;
pub mod tab_object_ring;
pub mod tab_order_drag;
pub mod undrawn_fields;
pub mod unshare_form;
pub mod widget_dash;
pub mod widget_move;
/// Every kind of form field loses its border through Properties' No border.
pub mod widget_no_border;
pub mod widget_rotate;
pub mod widget_turn;
