//! # `text::textannot` — this crate's `textannot` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/textannot.md`.

pub use pdfcer_gui_base::text::textannot::*;

use pdfcer_forms::annot_author::{StampName, StickyIcon};

/// One stamp's name, as an operator reads it.
#[must_use]
pub const fn stamp_label(stamp: StampName) -> &'static str {
    match stamp {
        StampName::Approved => "Approved",
        StampName::NotApproved => "Not approved",
        StampName::Draft => "Draft",
        StampName::Final => "Final",
        StampName::ForComment => "For comment",
        StampName::AsIs => "As is",
        StampName::Expired => "Expired",
        _ => "",
    }
}

/// One sticky-note icon's name, as an operator reads it.
#[must_use]
pub fn sticky_icon_label(icon: &StickyIcon) -> &'static str {
    match icon {
        StickyIcon::Comment => "Comment",
        StickyIcon::Key => "Key",
        StickyIcon::Note => "Note",
        StickyIcon::Help => "Help",
        StickyIcon::NewParagraph => "New paragraph",
        StickyIcon::Paragraph => "Paragraph",
        StickyIcon::Insert => "Insert",
        // **A name §12.5.6.4 permits and pdfcer does not model** —
        // `StickyIcon::Other`, new in `pdfcer-core` `Pass 253.5`.
        //
        // This function cannot name it, and that is a property of its return
        // type rather than an omission: a `&'static str` cannot carry bytes out
        // of the operator's file. The surface that CAN —
        // `text::panels::textannotstyle::markup_icon_foreign_named` — returns
        // an owned `String` and prints the name in quotes.
        //
        // ⇒ Every caller that may be handed one must therefore match on
        // `Other` **before** reaching here. The properties panel's chooser
        // does. A caller that does not will show this word, which is why it
        // says *what pdfcer knows about it* rather than pretending to a name.
        //
        // `#[non_exhaustive]` is NOT what this arm is for. `StickyIcon` is a
        // closed enum; this is a real variant with a real meaning, and a
        // wildcard here would also silently swallow an eighth standard icon if
        // §12.5.6.4 ever grew one.
        StickyIcon::Other(_) => "Another icon",
    }
}

/// The label over the sticky note's icon chooser.
#[must_use]
pub const fn sticky_icon_heading() -> &'static str {
    "Icon"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stamp the gallery offers has a label, and they are distinct.
    ///
    /// A gallery entry with no label would draw an empty radio the operator
    /// could select and could not identify.
    #[test]
    fn every_offered_stamp_is_named_distinctly() {
        use pdfcer_gui_base::wordmarkup::STAMPS;
        for s in STAMPS {
            assert!(!stamp_label(*s).is_empty(), "{s:?} has no label");
        }
        for (i, a) in STAMPS.iter().enumerate() {
            for b in STAMPS.iter().skip(i + 1) {
                assert_ne!(stamp_label(*a), stamp_label(*b));
            }
        }
    }
}
