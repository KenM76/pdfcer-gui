//! # `text::stamps` — the words for custom stamp collections
//!
//! Two surfaces, one vocabulary: the **Save as stamp collection** window that
//! authors one, and the **Document Properties** section that discloses one
//! when the open file already is one. They share this catalog because they
//! share the concept, and a feature that calls the same thing a *category*
//! in one place and a *set* in the other has already lost the operator.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/stamps.md`.

use crate::stamps::Adjustment;

// ─────────────────────────────────────────────────────────────────────────
// The model's own defaults
// ─────────────────────────────────────────────────────────────────────────

/// The display name a page gets before the operator types one.
#[must_use]
pub fn default_stamp_name(page_number: usize) -> String {
    format!("Stamp {page_number}")
}

// ─────────────────────────────────────────────────────────────────────────
// The command
// ─────────────────────────────────────────────────────────────────────────

/// The ribbon command's label.
#[must_use]
pub const fn command_label() -> &'static str {
    "Save as stamp collection"
}

/// The ribbon command's tooltip.
#[must_use]
pub const fn command_tooltip() -> &'static str {
    "Turn this document's pages into named stamps that appear in Acrobat's \
     stamp menu — one page per stamp, one file per category."
}

// ─────────────────────────────────────────────────────────────────────────
// The window
// ─────────────────────────────────────────────────────────────────────────

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Save as stamp collection"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "Each page becomes one stamp. Name them below, give the set a category, \
     and save it where Acrobat keeps stamps — they appear in its stamp menu \
     the next time it starts."
}

/// The label on a row's page number.
#[must_use]
pub fn page_label(page_number: usize) -> String {
    format!("Page {page_number}")
}

/// The commit button.
#[must_use]
pub const fn save_button() -> &'static str {
    "Save collection…"
}

/// The cancel button.
#[must_use]
pub const fn cancel_button() -> &'static str {
    "Cancel"
}

/// The native save dialog's title.
#[must_use]
pub const fn save_dialog_title() -> &'static str {
    "Save stamp collection"
}

// ─────────────────────────────────────────────────────────────────────────
// The disclosures — R8b rule 4, off-canvas, before the write
// ─────────────────────────────────────────────────────────────────────────

/// One adjustment, as a sentence.
///
/// Takes the page number rather than the index — this is read by a person
/// beside a row that says `Page 3`.
#[must_use]
pub fn adjustment(page_number: usize, adjustment: &Adjustment) -> String {
    match adjustment {
        Adjustment::CharactersRemoved(1) => {
            format!("Page {page_number}: one character left out of the identifier.")
        }
        Adjustment::CharactersRemoved(n) => {
            format!("Page {page_number}: {n} characters left out of the identifier.")
        }
        // The one adjustment with a consequence rather than a tidiness
        // reason, so it is the one that says WHY at length. A `#` marks a
        // stamp Acrobat expects to rewrite its own text; pdfcer writing one
        // would promise a recalculation that never happens.
        Adjustment::DynamicMarkerRemoved => format!(
            "Page {page_number}: the leading # was removed. Acrobat reads it as \
             a stamp that rewrites its own text when placed, which pdfcer does \
             not make."
        ),
        Adjustment::MadeUnique(name) => format!(
            "Page {page_number}: another stamp already had that name, so the \
             identifier became {name}. The name you typed is unchanged."
        ),
        Adjustment::Truncated => {
            format!("Page {page_number}: the identifier was shortened.")
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────
// The outcome
// ─────────────────────────────────────────────────────────────────────────

/// The status line after a collection is written.
#[must_use]
pub fn saved(count: usize, path: &str) -> String {
    let stamps = if count == 1 {
        "1 stamp".to_owned()
    } else {
        format!("{count} stamps")
    };
    format!("Saved {stamps} to {path}. Restart Acrobat to see them in its stamp menu.")
}

/// A failed write, framed by stage, with the engine's own detail.
#[must_use]
pub fn write_failed(detail: &str) -> String {
    format!("The stamp collection could not be written. {detail}")
}

// ─────────────────────────────────────────────────────────────────────────
// Document Properties — reading a collection someone else wrote
// ─────────────────────────────────────────────────────────────────────────

/// The second column when a stamp names no page of **this** document.
#[must_use]
pub const fn properties_stamp_no_page() -> &'static str {
    "names no page in this document"
}

// ─────────────────────────────────────────────────────────────────────────
// The gallery — the operator's own stamps, beside the standard ones
// ─────────────────────────────────────────────────────────────────────────

// ─────────────────────────────────────────────────────────────────────────
// Placing one — the two DECLINES, then the four disclosures
// ─────────────────────────────────────────────────────────────────────────

/// **Why a placement never happened** — the reason half of
/// `pdfcer_gui::app::status::decline::Declined::CustomStampUnavailable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomStampUnavailable {
    /// The collection file would not open at all: moved, renamed, deleted, or
    /// no longer a PDF this engine will load.
    Unreadable,
    /// The collection opened, but no longer has the page the gallery offered —
    /// `pdfcer_core::edit::EditError::SourcePageOutOfRange`.
    ///
    /// This is the failure the `pdfcer_gui::dialogs::textannot` window's
    /// `library` field predicts in its own doc comment: the list is scanned
    /// when the window opens, and **Acrobat rewrites that folder while pdfcer
    /// is running**. A collection that lost a stamp between the scan and the
    /// drop lands here. It is rare and it is real, and the engine gave it its
    /// own variant precisely so that a shell could say *which* document the
    /// missing page belongs to rather than guess.
    PageGone,
}

/// The sentence for one [`CustomStampUnavailable`].
#[must_use]
pub const fn place_declined(why: CustomStampUnavailable) -> &'static str {
    match why {
        CustomStampUnavailable::Unreadable => place_source_unreadable(),
        CustomStampUnavailable::PageGone => place_source_page_gone(),
    }
}

/// The collection opened but no longer holds the page the gallery offered.
#[must_use]
pub const fn place_source_page_gone() -> &'static str {
    "That stamp could not be placed: it is no longer in the collection it \
     came from. The collection has been changed since this window was \
     opened — close it and open it again to see the stamps that are there \
     now."
}

/// The collection file would not open when the operator dropped the stamp.
#[must_use]
pub const fn place_source_unreadable() -> &'static str {
    "That stamp could not be placed: its collection file could not be \
     opened. It may have been moved, renamed or deleted since this window \
     was opened — close it and open it again to see the stamps that are \
     there now."
}
