//! # `app::dispatch::shrinkimages` — Format ▸ Make pictures smaller: open
//! the picture options for every picture selected
//!
//! Contract: `pdfcer_gui_objectverbs::shrinkable::shrinkable_images` is the one test behind the command's
//! `enabled_when`, its canvas and Objects-panel menu rows and this dispatch:
//! the Object rung, and at least one selected object an image drawn through
//! an image XObject. Inline images have no stream of their own to rewrite and
//! form XObjects are not pictures, so both are left out; a mixed selection
//! offers the command for the pictures in it. The window is
//! `dialogs::shrink_images`.

use crate::app::PdfcerApp;
use crate::app::state::Status;

/// The command id.
pub(crate) const ID: &str = "format.shrink_images";

/// Open the window on the selected pictures, or trace why not.
pub(super) fn dispatch(app: &mut PdfcerApp) {
    let target = match &app.status {
        Status::Open(doc) if app.capabilities().edit_content => {
            pdfcer_gui_objectverbs::shrinkable::shrinkable_images(doc, &doc.selection)
                .map(|(page, ids)| (doc.serial, page, ids))
        }
        _ => None,
    };
    let Some((serial, page, ids)) = target else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={ID} reason=no-picture-selected")
        });
        return;
    };
    app.dialogs.open_shrink_images(serial, page, ids);
}
