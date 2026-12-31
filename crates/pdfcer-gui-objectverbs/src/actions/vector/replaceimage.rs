//! Commit `VectorAction::ReplaceImage`: draw a new raster in place of one
//! image object, kept in its shape inside the old one's box, as one undo entry.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/actions/vector/replaceimage.md`.

use pdfcer_edit_error::EditError;
use pdfcer_import::image_author::ImageFit;
use pdfcer_import::image_import::ImportedImage;
use pdfcer_vector::VectorObject;

use crate::text::images as words;
use pdfcer_gui_base::opendoc::OpenDoc;

/// Replace the image at `object` on `page` with `image`.
pub(super) fn apply(
    host: &crate::actions::Host,
    doc: &mut OpenDoc,
    page: usize,
    object: usize,
    image: &ImportedImage,
) {
    let old = xobject_of(doc, object);
    let mut new = None;
    host.edit
        .run_on_page(doc, "replace-image", page, 1, |session| {
            let outcome =
                session
                    .deskew_mut()
                    .replace_image(page, object, image, ImageFit::Contain)?;
            new = Some(outcome.image_id.num);
            Ok::<_, EditError>(notes(&outcome.disclosures))
        });
    let Some(new) = new else {
        return;
    };
    let model = xobject_of(doc, object);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "image-replaced page={page} object={object} old={} new={new} model={}",
            old.map_or(0, |id| id.num),
            model.map_or(0, |id| id.num)
        )
    });
}

/// The image XObject the model reads at `object`, if it is an image drawn
/// through one; an inline image has none.
fn xobject_of(doc: &OpenDoc, object: usize) -> Option<pdfcer_model::object::ObjId> {
    let provider = doc.page_objects()?;
    match provider.page_objects().objects.get(object)? {
        VectorObject::Image(img) => img.xobject,
        _ => None,
    }
}

/// The off-canvas report: the replacement's resolution, shape and encoding,
/// what decoding its file left out, and that the old image's data stays.
fn notes(d: &pdfcer_import::image_author::ImageAuthorDisclosures) -> Vec<String> {
    let mut said = Vec::new();
    if d.letterboxed && !d.aspect_distorted {
        said.push(words::replace_letterboxed().to_owned());
    }
    // The placement sentences' shape clauses speak of "the box you gave it";
    // here the box is the old picture's, said above.
    said.extend(words::placement_disclosures(
        d.effective_dpi,
        d.below_screen_resolution,
        false,
        d.aspect_distorted,
        d.recompressed,
        d.source_bytes,
        d.stored_bytes,
    ));
    said.extend(words::source_decoding_notes(d));
    said.push(words::replace_old_data_kept().to_owned());
    said
}
