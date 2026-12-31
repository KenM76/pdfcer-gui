//! The funnel's last word, and only if the verb had none: who speaks when an
//! edit the funnel ran is refused.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-decline/floor.md`.

use super::{Declined, LAST};

/// **The floor under every edit: the verb speaks first, and if it says
/// nothing the funnel says the un-categorised thing** — `OPERATOR_REQUESTS.md`
/// O116.
#[derive(Debug)]
pub struct BeforeTheVerb(Option<Declined>);

/// Take the slot and hold it for the duration of the verb call.
#[must_use]
pub fn before_the_verb() -> BeforeTheVerb {
    BeforeTheVerb(LAST.with_borrow_mut(Option::take))
}

impl BeforeTheVerb {
    /// **The verb succeeded.** Put back whatever was live before it ran, unless
    /// the verb itself recorded something.
    pub fn granted(self) {
        LAST.with_borrow_mut(|slot| {
            if slot.is_none() {
                *slot = self.0;
            }
        });
    }

    /// **The verb refused.** Say the un-categorised sentence, unless the verb
    /// already said something better.
    pub fn refused(self) {
        LAST.with_borrow_mut(|slot| {
            if slot.is_none() {
                *slot = Some(Declined::EditRefused);
            }
        });
    }
}
