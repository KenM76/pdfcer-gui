//! # `text::grouping` — every sentence Group and Ungroup can owe
//!
//! Two kinds of thing group, and the words keep them apart: **page objects**
//! become one placed drawing (a form XObject), **markups** become one comment
//! thread led by a primary (ISO 32000-1 §12.5.6.2). A ce dimension is neither:
//! it groups through its ce-dimension group.

/// Why Group or Ungroup changed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupRefusal {
    /// Fewer than two things were selected to group.
    TooFew,
    /// A page object is under a different clip, layer or tagged section.
    DifferentScope,
    /// A page object sets a clip or tagged section in its own bytes.
    Entangled,
    /// The transform at the group's position does not invert.
    NoBox,
    /// The selected page object is not a form XObject.
    NotADrawing,
    /// The form is a transparency group (§11.6.6).
    BlendsAsOne,
    /// The form carries `/OC` (§8.11.3.2).
    OnALayer,
    /// The form's content cannot stand in the page's stream.
    CannotInline,
    /// A selected annotation is not a markup annotation.
    NotMarkup,
    /// A selected annotation is a ce dimension.
    CeDimension,
    /// A selected markup, or the primary of its group, is a reply.
    AlreadyLinked,
    /// A selected markup is the primary of another group.
    LeadsAGroup,
    /// The selected markup is in no group.
    NotGrouped,
    /// The selected markups are on different pages.
    DifferentPages,
    /// The selected parts are in more than one placed drawing, or in two
    /// placements of one.
    DifferentDrawings,
    /// The parts are already nested as deep as pdfcer edits.
    TooDeep,
    /// The drawing borrows the resources of whatever places it.
    NoOwnResources,
    /// Anything else the engine refused.
    Other,
}

impl GroupRefusal {
    /// The sentence.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::TooFew => "Select two or more things to group them.",
            Self::DifferentScope => {
                "One of the selected objects is drawn inside a different clipping region, layer \
                 or tagged section from the others, so they cannot be gathered into one group \
                 without changing how the page draws. Nothing was grouped."
            }
            Self::Entangled => {
                "One of the selected objects sets up a clipping region or tagged section of its \
                 own, so it cannot go into a group. Nothing was grouped."
            }
            Self::NoBox => {
                "The page is squashed flat where the group would sit, so the group would have no \
                 box. Nothing was grouped."
            }
            Self::NotADrawing => {
                "The selected object is not a group or a placed drawing, so there is nothing to \
                 ungroup."
            }
            Self::BlendsAsOne => {
                "This drawing blends with the page as one unit. Taken apart, its pieces would \
                 blend differently, so it stays whole."
            }
            Self::OnALayer => {
                "This drawing belongs to a layer. Taken apart, its pieces would show even with \
                 the layer off, so it stays whole."
            }
            Self::CannotInline => {
                "This drawing's content cannot be moved onto the page as it stands, so it stays \
                 whole."
            }
            Self::NotMarkup => {
                "One of the selected items is not a markup, so it cannot join a group. Nothing \
                 was grouped."
            }
            Self::CeDimension => {
                "A ce dimension is grouped through its ce-dimension group, not with markups. \
                 Nothing was grouped."
            }
            Self::AlreadyLinked => {
                "One of the selected markups is a reply to another markup, and a reply cannot \
                 join a group. Nothing was grouped."
            }
            Self::LeadsAGroup => {
                "One of the selected markups already leads a group of its own. Ungroup that \
                 group first. Nothing was grouped."
            }
            Self::NotGrouped => "The selected markup is not in a group.",
            Self::DifferentPages => {
                "Markups on different pages cannot be grouped. Nothing was grouped."
            }
            Self::DifferentDrawings => {
                "The selected parts are in different placed drawings, or in two places one \
                 drawing is used, and a group is made inside one of them. Nothing was grouped."
            }
            Self::TooDeep => {
                "These parts are already nested as deep as pdfcer can edit, so a group around \
                 them could not be selected or changed afterwards. Nothing was grouped."
            }
            Self::NoOwnResources => {
                "This drawing takes its fonts and images from whatever page places it, so a \
                 group inside it would have nowhere to be named for every place it is used. \
                 Nothing was grouped."
            }
            Self::Other => "That could not be grouped or ungrouped. Nothing changed.",
        }
    }

    /// Every refusal, for tests.
    #[must_use]
    pub const fn all() -> [Self; 18] {
        [
            Self::TooFew,
            Self::DifferentScope,
            Self::Entangled,
            Self::NoBox,
            Self::NotADrawing,
            Self::BlendsAsOne,
            Self::OnALayer,
            Self::CannotInline,
            Self::NotMarkup,
            Self::CeDimension,
            Self::AlreadyLinked,
            Self::LeadsAGroup,
            Self::NotGrouped,
            Self::DifferentPages,
            Self::DifferentDrawings,
            Self::TooDeep,
            Self::NoOwnResources,
            Self::Other,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every refusal has a sentence, and no two share one.**
    #[test]
    fn every_refusal_has_its_own_sentence() {
        let mut lines: Vec<&str> = GroupRefusal::all().iter().map(|r| r.line()).collect();
        assert!(lines.iter().all(|l| l.ends_with('.') && l.len() > 20));
        let total = lines.len();
        lines.sort_unstable();
        lines.dedup();
        assert_eq!(lines.len(), total);
    }

    /// **A ce dimension is never called a bare dimension.**
    #[test]
    fn the_ce_dimension_sentence_says_ce() {
        let line = GroupRefusal::CeDimension.line();
        assert_eq!(
            line.matches("dimension").count(),
            line.matches("ce-dimension").count() + line.matches("ce dimension").count()
        );
    }
}
