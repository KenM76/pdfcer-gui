//! Insert Image and Stamp, run by `pdfcer_gui_objectverbs::actions::picture`.

use pdfcer_gui_base::picture::Picture;
use pdfcer_gui_objectverbs::actions::picture;
use pdfcer_import::image_author::ImageFit;
use pdfcer_model::page_tree::Rect;

use crate::app::state::OpenDoc;

/// Place `picture` as page content: `Action::InsertImage`.
pub(super) fn insert(doc: &mut OpenDoc, page: usize, rect: Rect, fit: ImageFit, image: &Picture) {
    picture::insert(&super::geometry::HOST, doc, page, rect, fit, image);
}

/// Place `picture` as a stamp annotation: `Action::StampPicture`.
pub(super) fn stamp(
    doc: &mut OpenDoc,
    page: usize,
    rect: Rect,
    image: &Picture,
    author: &str,
    opacity: Option<f64>,
) {
    picture::stamp(
        &super::geometry::HOST,
        doc,
        page,
        rect,
        image,
        author,
        opacity,
    );
}
