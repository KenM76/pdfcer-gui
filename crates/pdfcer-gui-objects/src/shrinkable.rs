//! The one test behind Format > Make pictures smaller: the Object rung, and
//! at least one selected object an image drawn through an image XObject.
//! Inline images have no stream of their own to rewrite and form XObjects
//! are not pictures.

use pdfcer_gui_base::canvastarget::CanvasTargetProvider;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;
use pdfcer_gui_base::selectionstate::SelectionState;
use pdfcer_model::object::ObjId;
use pdfcer_vector::{ImageSource, VectorObject};

/// The first page a picture is selected on, and the selected pictures' image
/// XObjects, each once. `None` when no selected object is such a picture.
#[must_use]
pub fn shrinkable_images(doc: &OpenDoc, selection: &SelectionState) -> Option<(usize, Vec<ObjId>)> {
    if selection.level() != SelectionLevel::Object {
        return None;
    }
    let provider = doc.page_objects()?;
    let mut pages: Vec<usize> = selection.entries().iter().map(|e| e.page).collect();
    pages.sort_unstable();
    pages.dedup();
    let mut first = None;
    let mut ids = Vec::new();
    for page in pages {
        let Some(model) = provider.page_objects_model(page) else {
            continue;
        };
        for object in selection.object_indices_on(page) {
            let Some(VectorObject::Image(img)) = model.objects.get(object) else {
                continue;
            };
            let Some(id) = img.xobject.filter(|_| img.source != ImageSource::Form) else {
                continue;
            };
            first.get_or_insert(page);
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    Some((first?, ids))
}
