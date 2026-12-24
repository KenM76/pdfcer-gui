//! The host `pdfcer-gui-attachments` runs its verbs through: the edit funnel,
//! the draw layer and the file pickers.

use std::path::PathBuf;

use pdfcer_gui_attachments::Host;

use crate::app::files::{self, Picked};

/// Every pointer the attachment and 3D-model verbs need.
pub(super) const HOST: Host = Host {
    edit: super::funnel::funnel(),
    draw_layer: |doc, name, options| super::drawlayer::onto(doc, name, options).ok(),
    pick_attachment_source: || path(files::pick_attachment_source()),
    pick_attachment_target: |suggested| path(files::pick_attachment_target(suggested)),
    pick_mesh_target: |suggested| path(files::pick_mesh_target(suggested)),
    pick_picture_target: |suggested, sphere| path(files::pick_picture_target(suggested, sphere)),
    pick_image_source: |title| path(files::pick_image_source(title)),
};

/// The named file, or `None` for a cancel or a build that cannot ask.
fn path(picked: Picked) -> Option<PathBuf> {
    match picked {
        Picked::Path(path) => Some(path),
        _ => None,
    }
}
