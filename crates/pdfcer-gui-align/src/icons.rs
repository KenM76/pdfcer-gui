//! The panel's icons.

use crate::text;

macro_rules! icons {
    ($($variant:ident $id:literal $tip:ident)*) => {
        /// One of the panel's icons, which also identifies its button.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum AlignIcon {
            $(#[doc = concat!("`", $id, "`")] $variant,)*
        }

        impl AlignIcon {
            /// Every icon.
            pub const ALL: &'static [AlignIcon] = &[$(AlignIcon::$variant),*];

            /// Stable name, unique to the icon: its file stem and the id its
            /// button is published under.
            pub const fn id(self) -> &'static str {
                match self { $(AlignIcon::$variant => $id),* }
            }

            /// The button's tooltip, which is also its accessible name.
            pub const fn tooltip(self) -> &'static str {
                match self { $(AlignIcon::$variant => text::$tip),* }
            }

            /// The drawing: SVG, 48×48 view box, stroked in `currentColor`. The
            /// part that moves is the group with id `accent`, for tinting.
            pub const fn svg(self) -> &'static str {
                match self {
                    $(AlignIcon::$variant => include_str!(concat!("assets/", $id, ".svg"))),*
                }
            }
        }
    };
}

icons! {
    Left "al-left" TIP_AL_LEFT
    CenterX "al-center-x" TIP_AL_CENTER_X
    Right "al-right" TIP_AL_RIGHT
    Top "al-top" TIP_AL_TOP
    CenterY "al-center-y" TIP_AL_CENTER_Y
    Bottom "al-bottom" TIP_AL_BOTTOM
    Center "al-center" TIP_AL_CENTER
    Before "al-before" TIP_AL_BEFORE
    After "al-after" TIP_AL_AFTER
    Above "al-above" TIP_AL_ABOVE
    Below "al-below" TIP_AL_BELOW
    Baseline "al-baseline" TIP_AL_BASELINE
    TextX "al-text-x" TIP_AL_TEXT_X
    StepLeft "sp-left" TIP_SP_LEFT
    StepMidX "sp-mid-x" TIP_SP_MID_X
    StepRight "sp-right" TIP_SP_RIGHT
    GapX "sp-gap-x" TIP_SP_GAP_X
    StepTop "sp-top" TIP_SP_TOP
    StepMidY "sp-mid-y" TIP_SP_MID_Y
    StepBottom "sp-bottom" TIP_SP_BOTTOM
    GapY "sp-gap-y" TIP_SP_GAP_Y
    StepTextX "sp-text-x" TIP_SP_TEXT_X
    StepBaseline "sp-baseline" TIP_SP_BASELINE
    Separate "un-separate" TIP_UN_SEPARATE
    EvenOut "un-even" TIP_UN_EVEN
    SwapPicked "sw-picked" TIP_SW_PICKED
    SwapStack "sw-stack" TIP_SW_STACK
    SwapClock "sw-clock" TIP_SW_CLOCK
    Shuffle "sw-shuffle" TIP_SW_SHUFFLE
    Grid "gr-apply" TIP_GR_APPLY
    Ring "ri-apply" TIP_RI_APPLY
    PointsLevel "pt-level" TIP_PT_LEVEL
    PointsPlumb "pt-plumb" TIP_PT_PLUMB
    PointsSpaceX "pt-space-x" TIP_PT_SPACE_X
    PointsSpaceY "pt-space-y" TIP_PT_SPACE_Y
    Handles "handles" TIP_HANDLES
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Checks tags nest and close, and that there is one root.
    fn assert_well_formed(name: &str, svg: &str) {
        let mut open: Vec<&str> = Vec::new();
        let mut rest = svg.trim();
        let mut roots = 0;
        while let Some(start) = rest.find('<') {
            assert!(rest[..start].trim().is_empty(), "{name}: stray text");
            rest = &rest[start..];
            if let Some(comment) = rest.strip_prefix("<!--") {
                let end = comment.find("-->").expect("comment closes");
                assert!(!comment[..end].contains("--"), "{name}: bad comment");
                rest = &comment[end + 3..];
                continue;
            }
            let end = rest.find('>').expect("tag closes");
            let tag = &rest[1..end];
            assert_eq!(tag.matches('"').count() % 2, 0, "{name}: {tag}");
            if let Some(closing) = tag.strip_prefix('/') {
                assert_eq!(open.pop(), Some(closing), "{name}");
            } else if !tag.ends_with('/') {
                roots += usize::from(open.is_empty());
                open.push(tag.split_whitespace().next().unwrap_or(""));
            }
            rest = &rest[end + 1..];
        }
        assert!(
            open.is_empty() && roots == 1 && rest.trim().is_empty(),
            "{name}"
        );
    }

    #[test]
    fn every_icon_is_well_formed_svg() {
        for icon in AlignIcon::ALL {
            let svg = icon.svg();
            assert_well_formed(icon.id(), svg);
            assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
            for needle in [
                "viewBox=\"0 0 48 48\" fill=\"none\" aria-hidden=\"true\"",
                "stroke=\"currentColor\" stroke-width=\"2.5\" stroke-linecap=\"round\"",
                "Drawn for pdfcer; generic geometry, no trademark risk. -->",
                "<g id=\"accent\">",
            ] {
                assert!(svg.contains(needle), "{}: {needle}", icon.id());
            }
        }
    }

    #[test]
    fn ids_drawings_and_tooltips_are_unique() {
        let all = AlignIcon::ALL;
        let ids: BTreeSet<_> = all.iter().map(|i| i.id()).collect();
        let drawings: BTreeSet<_> = all.iter().map(|i| i.svg()).collect();
        let tips: BTreeSet<_> = all.iter().map(|i| i.tooltip()).collect();
        assert_eq!(all.len(), 36);
        assert_eq!((ids.len(), drawings.len(), tips.len()), (36, 36, 36));
    }
}
