//! The operations that place an object. One exhaustive `match` per GUI operation over every
//! engine [`ObjectKind`](super::super::ObjectKind), no wildcard arm.

use super::super::{Cell, ObjectKind as K};
use super::OFF_PAGE;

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
        K::Circle => Cell::Driven {
            check: "several_annotations_drag_as_one_undo_step",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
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
        K::Square => Cell::Driven {
            check: "several_annotations_align_as_one_undo_step",
        },
        K::Circle => Cell::Driven {
            check: "several_annotations_align_as_one_undo_step",
        },
        K::Link => Cell::Driven {
            check: "several_annotations_align_as_one_undo_step",
        },
        K::CeDimension => Cell::Driven {
            check: "several_annotations_align_as_one_undo_step",
        },
        K::TextObject
        | K::ImageXObject
        | K::InlineImage
        | K::FormXObject
        | K::TextNote
        | K::FreeText
        | K::Callout
        | K::Line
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
