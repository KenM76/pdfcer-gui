//! # `app::status::decline::clipboard` — the decline a MODE raises on a cut or
//! a paste
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/decline/clipboard.md`.

use super::{Declined, LAST};
use pdfcer_gui_base::text::clipboard::ModeRefusal;

/// **Record that the active mode does not do this clipboard verb.**
pub fn record_mode_refusal(why: ModeRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::ClipboardMode(why)));
}
