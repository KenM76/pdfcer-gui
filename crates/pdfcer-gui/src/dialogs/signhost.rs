//! # `dialogs::signhost` — the signature windows' [`Host`]
//!
//! The pickers in `app::files` and the canvas's grip painter, named once for
//! `pdfcer_gui_signdialog`, whose windows cannot reach them.

use crate::app::files::{self, Picked};
use pdfcer_gui_signdialog::host::{Host, Pick, Seam};

/// What the Sign and *Sign here* windows are handed when they open.
pub(crate) const HOST: Host = Host {
    answered,
    pick,
    draw_grips: pdfcer_gui_canvas::overlay::draw_grips,
};

fn answered(seam: Seam) -> bool {
    files::answered(match seam {
        #[cfg(feature = "signing")]
        Seam::Certificate => files::DIAG_CERTIFICATE_PATH,
        Seam::Image => files::DIAG_IMAGE_PATH,
    })
}

fn pick(pick: Pick<'_>) -> Option<std::path::PathBuf> {
    let picked = match pick {
        #[cfg(feature = "signing")]
        Pick::Certificate => files::pick_certificate(),
        Pick::Image { title } => files::pick_image_source(title),
        Pick::SaveCopy { suggested, title } => files::pick_save_path(suggested, title),
        #[cfg(feature = "signing")]
        Pick::NewDigitalId { suggested } => files::pick_new_digital_id_target(suggested),
        #[cfg(feature = "signing")]
        Pick::SharedCertificate { suggested } => files::pick_shared_certificate_target(suggested),
    };
    match picked {
        Picked::Path(path) => Some(path),
        Picked::Cancelled | Picked::Unavailable => None,
    }
}
