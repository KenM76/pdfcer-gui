//! # `app::dispatch::replaceimage` — Format ▸ Replace image: choose a picture
//! file and draw it in place of the one selected image
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/replaceimage.md`.

use pdfcer_gui_objectverbs::replaceable::{ID, replaceable_image};

use crate::app::PdfcerApp;
use crate::app::actions::{Action, VectorAction};
use crate::app::state::Status;

/// Pick a file, import it, and queue the replacement; a drawing is refused
/// with a status sentence, a failed import with the importer's.
pub(super) fn dispatch(app: &PdfcerApp, actions: &mut Vec<Action>) {
    let target = match &app.status {
        Status::Open(doc) if app.capabilities().edit_content => replaceable_image(doc),
        _ => None,
    };
    let Some((page, object)) = target else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={ID} reason=no-image-selected")
        });
        return;
    };
    let crate::app::files::Picked::Path(path) =
        crate::app::files::pick_image_source(crate::text::images::window_title())
    else {
        return;
    };
    let Some(picture) = super::images::import(&app.status, &path) else {
        return;
    };
    let Some(image) = picture.raster() else {
        if let Status::Open(doc) = &app.status {
            crate::app::actions::record_note(
                doc.edit_epoch,
                crate::text::images::replace_needs_raster(picture.kind()),
            );
        }
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "command-declined id={ID} reason=not-a-raster kind={}",
                picture.kind()
            )
        });
        return;
    };
    actions.push(Action::Vector(VectorAction::ReplaceImage {
        page,
        object,
        image: std::sync::Arc::new(image.clone()),
    }));
}
