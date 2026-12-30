//! The clipboard and delete operations. One exhaustive `match` per GUI operation over every
//! engine [`ObjectKind`](super::super::ObjectKind), no wildcard arm.

use super::super::{Cell, ObjectKind as K};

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
        K::Square => Cell::Driven {
            check: "several_annotations_delete_as_one_undo_step",
        },
        K::Circle => Cell::Driven {
            check: "several_annotations_delete_as_one_undo_step",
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
