//! The one test behind Format > Replace image: the Object rung, exactly one
//! page object selected, and that object an image the engine can replace.

use pdfcer_gui_base::canvastarget::CanvasTargetProvider;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;
use pdfcer_vector::{ImageSource, VectorObject};

/// The command id.
pub const ID: &str = "format.replace_image";

/// The page and page object a Replace acts on: the Object rung, exactly one
/// page object selected, and that object an image the engine can replace — an
/// image XObject or an inline image, never a form XObject.
#[must_use]
pub fn replaceable_image(doc: &OpenDoc) -> Option<(usize, usize)> {
    if doc.selection.level() != SelectionLevel::Object || doc.selection.entries().len() != 1 {
        return None;
    }
    let page = doc.selection.entries().first()?.page;
    let [object] = doc.selection.object_indices_on(page)[..] else {
        return None;
    };
    let provider = doc.page_objects()?;
    let model = provider.page_objects_model(page)?;
    match model.objects.get(object)? {
        VectorObject::Image(img) if img.source != ImageSource::Form => Some((page, object)),
        _ => None,
    }
}
