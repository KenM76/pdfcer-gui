//! # `text::opacitynote` — where an opacity change shows, in words
//!
//! One reading of the engine's [`OpacityAppearance`] for comments and marks
//! and for form fields, so both name the same cause the same way.

use pdfcer_annot::verbs::ap_opacity::{OpacityAppearance, OpacityNotDrawn};

/// What the opacity was set on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faded {
    /// A comment, stamp or other mark.
    Mark,
    /// A form field's box.
    Field,
}

/// The trace token for where an opacity change shows.
#[must_use]
pub const fn token(appearance: OpacityAppearance) -> &'static str {
    match appearance {
        OpacityAppearance::NoAppearance => "none",
        OpacityAppearance::Drawn => "drawn",
        OpacityAppearance::NotDrawn(why) => match why {
            OpacityNotDrawn::AppearanceStates => "not-drawn-states",
            OpacityNotDrawn::OwnTransparency => "not-drawn-own-transparency",
            OpacityNotDrawn::ForeignAppearance => "not-drawn-foreign",
            OpacityNotDrawn::SharedAppearance => "not-drawn-shared",
            _ => "not-drawn-other",
        },
        _ => "other",
    }
}

/// The status line an opacity change owes, or `None` when it shows as asked.
///
/// `translucent` is whether the change left an opacity below 100 %. It only
/// matters to a field with no stored picture: a reader draws its own look for
/// one, which is right at 100 % and needs no saying.
#[must_use]
pub fn sentence(
    subject: Faded,
    appearance: OpacityAppearance,
    translucent: bool,
) -> Option<String> {
    match appearance {
        OpacityAppearance::Drawn => None,
        OpacityAppearance::NoAppearance => {
            (subject == Faded::Field && translucent).then(|| no_picture().to_owned())
        }
        OpacityAppearance::NotDrawn(why) => Some(not_drawn(subject, cause(why))),
        _ => Some(not_drawn(subject, UNKNOWN_CAUSE)),
    }
}

/// The cause named when the engine gives one this program has no words for.
const UNKNOWN_CAUSE: &str = "its picture could not be redrawn";

const fn cause(why: OpacityNotDrawn) -> &'static str {
    match why {
        OpacityNotDrawn::AppearanceStates => {
            "its picture is a set of states pdfcer does not redraw"
        }
        OpacityNotDrawn::OwnTransparency => "its picture already sets its own transparency",
        OpacityNotDrawn::ForeignAppearance => {
            "pdfcer keeps the picture it was given, such as a signature's, and does not redraw it"
        }
        OpacityNotDrawn::SharedAppearance => {
            "another mark or field uses the same picture, and would change with it"
        }
        _ => UNKNOWN_CAUSE,
    }
}

/// A field stores a picture per state and per mouse action, and one kept
/// picture is enough for the engine to report it, so the field's sentence
/// covers a part.
fn not_drawn(subject: Faded, why: &str) -> String {
    let what = match subject {
        Faded::Mark => "the mark",
        Faded::Field => "the field, or one of its states,",
    };
    format!("The opacity change is saved, but {what} still shows as before: {why}.")
}

const fn no_picture() -> &'static str {
    "The opacity is saved. This field has no stored picture, so each reader draws its own look \
     for it and applies the opacity itself."
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAUSES: [OpacityNotDrawn; 4] = [
        OpacityNotDrawn::AppearanceStates,
        OpacityNotDrawn::OwnTransparency,
        OpacityNotDrawn::ForeignAppearance,
        OpacityNotDrawn::SharedAppearance,
    ];

    /// Every cause has its own token and its own sentence, for a mark and for
    /// a field, whether the opacity was set or cleared.
    #[test]
    fn every_cause_has_its_own_token_and_sentence() {
        let mut tokens = std::collections::BTreeSet::new();
        let mut lines = std::collections::BTreeSet::new();
        for why in CAUSES {
            let appearance = OpacityAppearance::NotDrawn(why);
            tokens.insert(token(appearance));
            for subject in [Faded::Mark, Faded::Field] {
                let line = sentence(subject, appearance, true).expect("an undrawn change is said");
                assert_eq!(sentence(subject, appearance, false), Some(line.clone()));
                assert!(!line.contains(UNKNOWN_CAUSE), "{line}");
                lines.insert(line);
            }
        }
        assert_eq!(tokens.len(), CAUSES.len());
        assert_eq!(lines.len(), 2 * CAUSES.len());
    }

    #[test]
    fn a_change_that_shows_says_nothing() {
        assert_eq!(token(OpacityAppearance::Drawn), "drawn");
        for subject in [Faded::Mark, Faded::Field] {
            for translucent in [true, false] {
                assert_eq!(
                    sentence(subject, OpacityAppearance::Drawn, translucent),
                    None
                );
            }
        }
    }

    /// A reader draws a field with no stored picture itself, so nothing is
    /// claimed about how it looks, and nothing is said at 100 %.
    #[test]
    fn a_field_with_no_picture_says_who_draws_it() {
        let none = OpacityAppearance::NoAppearance;
        assert_eq!(token(none), "none");
        let line = sentence(Faded::Field, none, true).expect("said");
        assert!(line.contains("no stored picture"), "{line}");
        assert_eq!(sentence(Faded::Field, none, false), None);
        assert_eq!(sentence(Faded::Mark, none, true), None);
    }
}
