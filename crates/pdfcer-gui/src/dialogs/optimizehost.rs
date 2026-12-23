//! # `dialogs::optimizehost` — the app's half of the optimisation windows
//!
//! The scripted and later-frame picker answers in `app::files`, handed to
//! `pdfcer_gui_optimize`, whose windows cannot reach them.

use crate::app::files::{self, Picked};
use pdfcer_gui_optimize::host::{Host, Seeded};

pub(super) const HOST: Host = Host {
    answered: files::answered,
    seeded,
};

fn seeded(env: &'static str) -> Seeded {
    files::seeded(env).map(|picked| match picked {
        Picked::Path(path) => Some(path),
        Picked::Cancelled | Picked::Unavailable => None,
    })
}
