//! One exhaustive `match` per GUI operation over every engine
//! [`ObjectKind`]. No arm is a wildcard: a kind the engine adds stops the
//! build here until each operation has decided it.

use super::{Cell, ObjectKind as K};

/// Not drawn on a page, so the canvas-arranging operations cannot reach it.
const OFF_PAGE: Cell = Cell::NotApplicable {
    why: "not drawn on a page", // ui-text-exempt: a generated-matrix reason, never shown
};

/// Selecting it on the canvas or in a panel.
#[must_use]
pub fn select(kind: K) -> Cell {
    match kind {
        K::CeDimension => Cell::Driven {
            check: "clicking_a_dimensions_text_selects_it",
        },
        K::FreeText => Cell::Driven {
            check: "an_annotations_colour_and_icon_are_read_for_any_subtype",
        },
        K::FormXObject => Cell::Driven {
            check: "a_click_selects_the_whole_drawing_and_a_double_click_goes_inside",
        },
        K::ImageXObject => Cell::Driven {
            check: "read_mode_copies_a_picture_other_programs_can_paste",
        },
        K::Path
        | K::TextObject
        | K::InlineImage
        | K::TextNote
        | K::Callout
        | K::Line
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Widget
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Edit ▸ Copy (Ctrl+C).
#[must_use]
pub fn copy(kind: K) -> Cell {
    match kind {
        K::TextNote => Cell::Driven {
            check: "a_comment_copied_in_one_window_pastes_as_a_comment_in_another",
        },
        K::Link => Cell::Driven {
            check: "a_link_is_moved_resized_copied_and_deleted",
        },
        K::ImageXObject => Cell::Driven {
            check: "read_mode_copies_a_picture_other_programs_can_paste",
        },
        K::Path => Cell::Driven {
            check: "a_selection_copied_in_one_window_pastes_as_objects_in_another",
        },
        K::Widget => Cell::Driven {
            check: "several_form_fields_copy_cut_duplicate_as_one_undo_step",
        },
        K::OutlineItem => Cell::Driven {
            check: "a_bookmark_subtree_can_be_copied_and_pasted",
        },
        K::Attachment => Cell::Driven {
            check: "an_attachment_moves_between_two_open_documents",
        },
        K::Page => Cell::Driven {
            check: "pages_can_be_copied_and_pasted",
        },
        K::TextObject
        | K::InlineImage
        | K::FormXObject
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Edit ▸ Cut (Ctrl+X).
#[must_use]
pub fn cut(kind: K) -> Cell {
    match kind {
        K::Widget => Cell::Driven {
            check: "several_form_fields_copy_cut_duplicate_as_one_undo_step",
        },
        K::Path
        | K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Edit ▸ Paste (Ctrl+V) of a clip holding it.
#[must_use]
pub fn paste(kind: K) -> Cell {
    match kind {
        K::TextNote => Cell::Driven {
            check: "a_comment_copied_in_one_window_pastes_as_a_comment_in_another",
        },
        K::Link => Cell::Driven {
            check: "a_link_is_moved_resized_copied_and_deleted",
        },
        K::Path => Cell::Driven {
            check: "a_selection_copied_in_one_window_pastes_as_objects_in_another",
        },
        K::Widget => Cell::Driven {
            check: "a_copied_radio_pastes_into_its_group_and_stays_exclusive",
        },
        K::OutlineItem => Cell::Driven {
            check: "a_bookmark_subtree_can_be_copied_and_pasted",
        },
        K::Attachment => Cell::Driven {
            check: "an_attachment_moves_between_two_open_documents",
        },
        K::Page => Cell::Driven {
            check: "pages_can_be_copied_and_pasted",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Edit ▸ Duplicate (Ctrl+D).
#[must_use]
pub fn duplicate(kind: K) -> Cell {
    match kind {
        K::Square => Cell::Driven {
            check: "a_markup_is_nudged_duplicated_restacked_and_typed_to_size",
        },
        K::Path => Cell::Driven {
            check: "ctrl_d_duplicates_a_page_object",
        },
        K::Widget => Cell::Driven {
            check: "several_form_fields_copy_cut_duplicate_as_one_undo_step",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Delete.
#[must_use]
pub fn delete(kind: K) -> Cell {
    match kind {
        K::Widget => Cell::Driven {
            check: "several_form_fields_delete_as_one_undo_step",
        },
        K::Field => Cell::Driven {
            check: "the_properties_delete_buttons_take_every_selected_field",
        },
        K::Link => Cell::Driven {
            check: "a_link_is_moved_resized_copied_and_deleted",
        },
        K::OutlineItem => Cell::Driven {
            check: "a_bookmark_can_be_renamed_and_removed",
        },
        K::Page => Cell::Driven {
            check: "page_ops_round_trip",
        },
        K::Attachment => Cell::Driven {
            check: "a_file_can_be_attached_and_taken_back_out",
        },
        K::Layer => Cell::Driven {
            check: "a_layer_can_be_made_renamed_and_deleted",
        },
        K::Path
        | K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Dragging it, and the arrow-key nudge.
#[must_use]
pub fn move_nudge(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "arrow_keys_move_a_selected_object_on_the_page",
        },
        K::Square => Cell::Driven {
            check: "dragging_a_markup_moves_it",
        },
        K::Link => Cell::Driven {
            check: "a_link_is_moved_resized_copied_and_deleted",
        },
        K::CeDimension => Cell::Driven {
            check: "a_ce_dimension_is_nudged",
        },
        K::Widget => Cell::Driven {
            check: "dragging_a_form_field_moves_it",
        },
        K::OutlineItem => Cell::Driven {
            check: "a_bookmark_can_be_dragged_and_a_branch_collapsed",
        },
        K::Page => Cell::Driven {
            check: "pages_drag_shows_where_it_lands",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// Arrange ▸ Align and Distribute.
#[must_use]
pub fn align(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "page_objects_align_to_each_other",
        },
        K::Widget => Cell::Driven {
            check: "several_form_fields_align_as_one_undo_step",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field => Cell::Unaudited,
        K::Page | K::OutlineItem | K::Attachment | K::Layer | K::NamedDest => OFF_PAGE,
    }
}

/// Arrange ▸ Bring forward and Send backward.
#[must_use]
pub fn z_order(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "an_object_can_be_brought_forward_and_sent_to_back",
        },
        K::Square => Cell::Driven {
            check: "a_markup_is_nudged_duplicated_restacked_and_typed_to_size",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Widget
        | K::Field => Cell::Unaudited,
        K::Page | K::OutlineItem | K::Attachment | K::Layer | K::NamedDest => OFF_PAGE,
    }
}

/// Arrange ▸ Group and Ungroup.
#[must_use]
pub fn group(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "page_objects_group_into_one_and_ungroup",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Widget
        | K::Field => Cell::Unaudited,
        K::Page | K::OutlineItem | K::Attachment | K::Layer | K::NamedDest => OFF_PAGE,
    }
}

/// Moving it to another layer.
#[must_use]
pub fn layer(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "layer_assign_moves_the_selection",
        },
        K::Square => Cell::Driven {
            check: "layer_assign_moves_the_selection",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Widget
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// The Properties panel's fields for it.
#[must_use]
pub fn properties(kind: K) -> Cell {
    match kind {
        K::Path => Cell::Driven {
            check: "a_typed_turn_rotates_an_object_about_its_centre",
        },
        K::InlineImage => Cell::Driven {
            check: "a_pictures_opacity_can_be_set",
        },
        K::ImageXObject => Cell::Driven {
            check: "replace_image_swaps_the_picture_in_place",
        },
        K::TextObject => Cell::Driven {
            check: "clicking_text_offers_its_colour",
        },
        K::FreeText => Cell::Driven {
            check: "a_text_box_another_program_drew_is_restyled_on_request",
        },
        K::Stamp => Cell::Driven {
            check: "a_stamps_opacity_and_words_change",
        },
        K::Line => Cell::Driven {
            check: "a_lines_fill_colours_its_closed_arrowheads",
        },
        K::PolyLine => Cell::Driven {
            check: "a_line_end_takes_any_of_the_standards_shapes",
        },
        K::Square => Cell::Driven {
            check: "the_typed_angle_turns_a_mark",
        },
        K::Link => Cell::Driven {
            check: "a_links_border_colour_is_stored_in_cmyk",
        },
        K::CeDimension => Cell::Driven {
            check: "a_dimensions_colour_is_stored_in_cmyk",
        },
        K::Widget => Cell::Driven {
            check: "a_widget_borders_dash_can_be_chosen",
        },
        K::Field => Cell::Driven {
            check: "a_text_fields_extras_reach_the_file",
        },
        K::FormXObject
        | K::TextNote
        | K::Callout
        | K::Circle
        | K::Polygon
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// The Undo entry's wording for an edit to it.
#[must_use]
pub fn undo_label(kind: K) -> Cell {
    match kind {
        K::Path
        | K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::CeDimension
        | K::Square
        | K::Circle
        | K::Polygon
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Widget
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}

/// The canvas context menu on it.
#[must_use]
pub fn context_menu(kind: K) -> Cell {
    match kind {
        K::ImageXObject => Cell::Driven {
            check: "replace_image_swaps_the_picture_in_place",
        },
        K::TextObject => Cell::Driven {
            check: "a_text_object_splits_into_lines",
        },
        K::FormXObject => Cell::Driven {
            check: "the_context_menu_gives_this_page_its_own_copy_of_a_shared_form",
        },
        K::Polygon => Cell::Driven {
            check: "a_markup_can_be_made_part_of_the_page",
        },
        K::CeDimension => Cell::Driven {
            check: "a_radius_switches_to_a_diameter_from_its_right_click_menu",
        },
        K::Square => Cell::Driven {
            check: "layer_assign_moves_the_selection",
        },
        K::Widget => Cell::Driven {
            check: "forms_style_sets_the_next_field",
        },
        K::Path
        | K::InlineImage
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
        | K::Circle
        | K::PolyLine
        | K::Highlight
        | K::Underline
        | K::StrikeOut
        | K::Squiggly
        | K::Caret
        | K::ReplaceText
        | K::Stamp
        | K::Ink
        | K::Popup
        | K::FileAttachment
        | K::Sound
        | K::Screen
        | K::ThreeD
        | K::Link
        | K::Redact
        | K::Watermark
        | K::UnknownAnnot
        | K::Field
        | K::Page
        | K::OutlineItem
        | K::Attachment
        | K::Layer
        | K::NamedDest => Cell::Unaudited,
    }
}
