//! # `text::panels` — every string the dock's panels show
//!
//! One area of the catalog described in [`crate::text`]'s header. It covers
//! the panel bodies in `pdfcer_gui::panels`. The three document-structure
//! panels are in this file; Comments, Fonts, Objects and Properties each have
//! their own module, and Forms and Pages have their own areas one level up.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/panels/mod.md`.

/// **The annotation half of the Properties panel's geometry section** —
/// X/Y/W/H, typeable over a selected markup.
pub mod annotgeometry;
/// The Attachments panel — the whole files a document carries inside itself
/// (§7.11.4.1), and the four verbs opposite them.
pub mod attachments;
/// The words for **moving** a bookmark and for **expanding or collapsing**
/// one — `pdfcer-core` `Pass 161.0`'s two verbs.
pub mod bookmarks;
pub mod comments;
/// The ce-dimension properties section — the bottom tier of the style cascade
/// made reachable, with the tier each value came from named beside it.
pub mod dimension;
/// **The Document properties panel's copy** — the file's own title, author,
/// subject and keywords, the seven facts pdfcer read about it, and the two
/// disclosures it can owe.
pub mod docprops;
/// The **face chooser**, which is one control drawn on two surfaces — the
/// Properties panel's *This text* section and the ribbon's Format ▸ Font group.
pub mod face;
/// The 3D models section of the Attachments panel.
pub mod models;

/// The Compare panel: what changed from an older version.
pub mod compare;
/// The Objects panel, and the wording of every object fact.
pub mod objects;

/// **Every sentence pdfcer says about which layer a selection is on** — the
/// panel's long form and the status bar's short clause, generated from one
/// `crate::layermembership::Membership` so the two surfaces cannot
/// drift. Its own module under R2 and under `DEFECTS.md` D5; the module header
/// argues the seam.
pub mod layers;

/// What the Layers panel says when it creates, edits or deletes a layer.
pub mod layeredit;

pub use layers::layer_selection_unlayered;

/// **The Forms panel and the form-field half of Properties** — a placed
/// field's flags, its tooltip, its maximum length, its default value and its
/// alignment.
pub mod formfield;
/// The Properties panel.
pub mod properties;
/// The Properties panel's **text-annotation style** section — a sticky
/// note's icon and colour and a stamp's colour, which reach
/// `EditSession::set_text_annot_style` rather than `set_markup_style`.
pub mod textannotstyle;
/// The Properties panel's **clicked-text** colour section — O89's object
/// route.
pub mod textobject;

// ---------------------------------------------------------------------------
// Shared
// ---------------------------------------------------------------------------

/// Format a byte count for a listing.
#[must_use]
pub fn byte_size(bytes: usize) -> String {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a display rounding to one or two decimals; the exact count is printed alongside" // ui-text-exempt: clippy lint justification, never displayed
    )]
    let n = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", n / 1024.0)
    } else {
        format!("{:.2} MB", n / (1024.0 * 1024.0))
    }
}

/// Shown in any panel when no document is open.
#[must_use]
pub fn panel_no_document() -> &'static str {
    "Open a document to see this panel."
}

/// Shown when the dock holds a panel this build does not have.
#[must_use]
pub fn panel_unknown() -> &'static str {
    "This panel is not part of this build. Your saved layout asked for it; \
     everything else in the layout loaded normally."
}

// ---------------------------------------------------------------------------
// Layers
// ---------------------------------------------------------------------------

/// The disclosure above the list, always shown.
#[must_use]
pub fn layers_session_only_note() -> &'static str {
    "Switching a layer changes what you see, not the document. Nothing here is saved — a layer's on or off state lives outside the file, so this document opens with its own settings again next time."
}

/// Placeholder for a layer whose `/Name` is absent.
#[must_use]
pub fn layer_unnamed() -> &'static str {
    "(no name in the file)"
}

// ---------------------------------------------------------------------------
// Bookmarks
// ---------------------------------------------------------------------------

/// Disclosure when pdfcer's own reader had to give up part-way.
#[must_use]
pub fn bookmarks_truncated() -> &'static str {
    "pdfcer stopped reading this outline early — it loops back on itself or is deeper than pdfcer follows. Some bookmarks are missing from this list."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The three "cannot tell you" openers are genuinely different
    /// sentences.**
    #[test]
    fn each_structure_panel_leads_with_its_own_limitation() {
        let openers = [
            crate::text::trust::panel_intro(),
            layers_session_only_note(),
            bookmarks_truncated(),
        ];
        for (i, a) in openers.iter().enumerate() {
            for b in openers.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
            assert!(a.len() > 40, "an opener too short to be specific: {a}");
        }
    }

    /// **The Layers note says a toggle changes the VIEW, and not the
    /// document.**
    #[test]
    fn the_layers_note_says_a_toggle_changes_the_view_and_not_the_document() {
        let note = layers_session_only_note();
        assert!(
            note.contains("not the document"),
            "the panel now HAS a visibility control, so the note's whole job is \
             to say that using it does not edit the file: {note}"
        );
        assert!(
            note.contains("Nothing here is saved"),
            "an operator who ticks a layer and closes the document must have \
             been told the tick does not travel with the file: {note}"
        );
        assert!(
            !note.contains("not available"),
            "the S3 clause is back and the control is here — the panel is now \
             denying a capability it ships: {note}"
        );
    }

    /// Byte sizes cross their unit boundaries where they should.
    ///
    /// Base 1024, and the boundary cases are where an off-by-one shows up as
    /// `1024 B` sitting above `1.0 KB` in a sorted list.
    #[test]
    fn byte_sizes_use_base_1024_and_switch_units_at_the_boundary() {
        assert_eq!(byte_size(0), "0 B");
        assert_eq!(byte_size(1023), "1023 B");
        assert_eq!(byte_size(1024), "1.0 KB");
        assert_eq!(byte_size(1024 * 1024 - 1), "1024.0 KB");
        assert_eq!(byte_size(1024 * 1024), "1.00 MB");
    }
}
