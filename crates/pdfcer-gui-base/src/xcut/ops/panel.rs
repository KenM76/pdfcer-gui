//! The panels and menus that describe an object. One exhaustive `match` per GUI operation over every
//! engine [`ObjectKind`](super::super::ObjectKind), no wildcard arm.

use super::super::{Cell, ObjectKind as K};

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
        K::CeDimension => Cell::Driven {
            check: "the_undo_button_names_the_step",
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
