//! Design and rationale: `docs/modules/pdfcer-gui-base/icons/catalog/tests.md`.
#![cfg(test)]
//! Catalogue-wide properties: exhaustiveness, key spelling, and the closed
//! set of shared assets.
//!

use super::Icon;
use std::collections::HashSet;

/// [`Icon::ALL`] must really be all of them.
#[test]
fn all_is_exhaustive_and_free_of_duplicates() {
    let unique: HashSet<Icon> = Icon::ALL.iter().copied().collect();
    assert_eq!(
        unique.len(),
        Icon::ALL.len(),
        "Icon::ALL contains a duplicate variant"
    );
    //
    //
    //
    // So the paragraphs no longer carry a number. `from_key` now says
    // "one comparison per catalogue entry" and `super::cache` says "one
    // entry per icon per weight", both of which are true at every size
    // the set will ever be. THIS assertion is the only figure left, and it
    // is in a test, where drift fails the build instead of misinforming a
    // reader. Prefer that shape for any future count.
    // 137 → 139 later on 2026-09-04: `bold` and `italic`. Not new capability
    // and not a gap being filled — a **correction**. `format.bold` and
    // `format.italic` had been registered bare since 2026-08-27 on the ground
    // that *"Word draws `B` and `I` as glyphs; this build has no such art"*,
    // which is a statement about SUPPLY, and the operator's standing ruling
    // (2026-08-06, quoted in `Icon::Back`) is that a missing glyph is AUTHORED.
    // He asked for this pair by name. The two assets carry the account.
    // 139 → 140 on 2026-09-05: `line-weights`. O137 — the operator asked for
    // the deleted "show all lines without their thickness" control by name, the
    // engine shipped the field it had been missing (`Pass 254.0`), and the
    // glyph was AUTHORED for it. The same correction shape as `bold`/`italic`
    // the day before: the absence was about supply, and supply is ours.
    // 140 → 141 on 2026-09-06: `sign`. The signing capability arrived and
    // the glyph was AUTHORED for it, on the same 2026-08-06 ruling — a missing
    // glyph is drawn, not worked around. `sign.svg` carries the constraint that
    // decided every line of it: NOT a seal, badge, shield or checkmark, because
    // every one of those reads as VALIDATED and this control makes a signature
    // rather than judging one.
    //
    // It does NOT count as a build-dependent number even though the COMMAND
    // that names it is behind a Cargo feature. `Icon::ALL` is the art in this
    // binary, and art is not gated: the asset is a `include_str!` constant with
    // no dependency on `pdfcer-core`, so a `--no-default-features` build ships
    // the same 141 glyphs and simply has no button that names one of them. That
    // is deliberate — gating the art would put a `#[cfg]` in `icons`, which is
    // a second place that knows about a capability and is exactly what
    // `SHELL_FRAMEWORK.md` §5b forbids.
    // 141 → 142 on 2026-09-11: `off-page`, AUTHORED for `edit.offpage` —
    // the census that answers *"how do I view and edit objects that are off of
    // the page?"*. The reuse it declined was `redact`, and the reason is the
    // one the asset's own comment argues at length: the three redaction glyphs
    // carry a filled bar that means *content is being destroyed*, and this
    // control destroys nothing until a separate, second press. Borrowing it
    // would have put the strongest cue in the set on the one command in the
    // group that does not earn it.
    // 196 → 197: `paragraphs`, the pilcrow, drawn for `edit.paragraphs`.
    // 197 → 198: `overprint`, two overlapping inks, drawn for `view.overprint_preview`.
    // 198 → 199: `compare`, two sheets with opposed arrows, drawn for `tools.compare`.
    // 199 → 204: `walk`, `orbit`, `ghost`, `level-view`, `gimbal`, the 3D viewer's navigation.
    // 204 → 205: `exit-fullscreen`, the full-screen 3D viewer's way back.
    // 205 → 208: `stairs`, `centre-yaw`, `centre-pitch`, the walking sticks' buttons.
    // 208 → 210: `copy-snapshot-outlines`, `copy-snapshot-text`, the snapshot box's two copies.
    // 210 → 211: `lighting`, the 3D options menu's Look tab.
    // 211 → 212: `behind`, walking seen from behind a figure.
    // 212 → 213: `tags`, the Tags panel.
    // 213 → 214: `sticks`, the 3D viewer's controls glyph.
    // 214 → 215: `page-boxes`, nested trim and bleed outlines, drawn for `view.page_boxes`.
    // 215 → 216: `camera`, the 3D viewer's save-a-picture.
    // 216 → 217: `actual-size`, the print preview's and status bar's actual size.
    // 217 → 218: `separations`, the print preview's plates switch.
    // 218 → 219: `measure-centre-line`, two lines with the dashed line between, for `measure.centre_line`.
    // 219 → 220: `preflight`, the Preflight panel.
    // 220 → 221: `text-callout`, a box with a kneed leader, for `markup.callout`.
    assert_eq!(
        Icon::ALL.len(),
        221,
        "the catalogue changed size: add the new variant to Icon::ALL and update this count"
    );
}

/// Every key is unique. Two icons answering to one key would make
/// [`Icon::from_key`] return whichever came first in `ALL`, which is a
/// silently-wrong glyph rather than a missing one — the worse failure.
#[test]
fn every_name_is_distinct() {
    let mut seen: HashSet<&str> = HashSet::new();
    for &icon in Icon::ALL {
        assert!(
            seen.insert(icon.name()),
            "duplicate icon key '{}'",
            icon.name()
        );
    }
}

/// The key vocabulary has exactly one definition.
#[test]
fn every_name_round_trips_through_from_key() {
    for &icon in Icon::ALL {
        assert_eq!(
            Icon::from_key(icon.name()),
            Some(icon),
            "'{}' did not round-trip",
            icon.name()
        );
    }
}

/// An unknown key resolves to nothing rather than to something plausible.
#[test]
fn an_unknown_key_resolves_to_nothing() {
    assert_eq!(Icon::from_key("no-such-icon"), None);
    assert_eq!(Icon::from_key(""), None);
    // Case and separator variants are NOT accepted: the vocabulary is
    // kebab-case, exactly, and a near-miss should be reported rather
    // than silently repaired.
    assert_eq!(Icon::from_key("Open"), None);
    assert_eq!(Icon::from_key("fit_page"), None);
}

/// Keys are kebab-case with no surprises, because they appear verbatim
/// in command definitions that a human types by hand.
#[test]
fn keys_are_lowercase_kebab_case() {
    for &icon in Icon::ALL {
        let name = icon.name();
        assert!(!name.is_empty(), "{icon:?} has an empty key");
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "icon key '{name}' is not lowercase kebab-case"
        );
    }
}

/// The roles that deliberately share one asset still share it, and nothing
/// else accidentally does.
///
/// Asset sharing is a real decision (one glyph, two places it appears,
/// never simultaneously) but an *accidental* share means two controls that
/// should be distinguishable are not — which reads to an operator as a
/// wiring bug in whichever control they clicked second.
///
///
/// This asserted an **exact list** of one pair, so adding a second could
/// not be done quietly — which is the whole point of writing it this way
/// rather than as "sharing is allowed". The argument had to be made:
///
/// `import-form-data` shares `insert-pages`' upload arrow. Both are
/// *"something comes in from a file"*, they are on **different tabs**
/// (File ▸ Export and Pages) so they are never drawn together, and the only
/// alternative was no icon at all — which would leave one control in a
/// two-control group bare, and `super`'s own header records what that looks
/// like: *"47 named and 41 bare with no rule behind which was which, so a
/// band drew pictures and words side by side and the ribbon read as
/// half-finished because it was."*
///
/// Drawing new art was never the option. `icons/assets/PROVENANCE.md`
/// declares that directory the **operator's own work**, which is what
/// exempts it from `check-shipped-assets`, and a machine-drawn SVG would
/// make that note false.
///
/// What was refused: keying it to `insert-pages` itself. A shared *key*
/// says *two controls about one thing*, and inserting pages and importing
/// form data have nothing in common but a direction — a pages-named key on
/// a form command is the near-miss reuse this catalog's refusal table
/// exists to prevent.
//
// The argument for pointing it at that art — and for refusing
// `import-form-data`'s, which is the obvious pick and the wrong one — is at the
// command in `shell::commands::catalog::file`, where the decision was made.
/// Every pair of icons permitted to share one asset, with the argument for
/// each in [`only_the_documented_assets_are_shared`]'s doc comment.
const SHARED_PAIRS: &[&[&str]] = &[&["font-folders", "open"]];

#[test]
fn only_the_documented_assets_are_shared() {
    let mut by_source: std::collections::HashMap<&str, Vec<Icon>> =
        std::collections::HashMap::new();
    for &icon in Icon::ALL {
        by_source.entry(icon.source()).or_default().push(icon);
    }
    for (_, icons) in by_source {
        if icons.len() > 1 {
            let mut names: Vec<&str> = icons.iter().map(|i| i.name()).collect();
            names.sort_unstable();
            assert!(
                SHARED_PAIRS.contains(&names.as_slice()),
                "an unexpected pair of icons shares one asset: {names:?}. Sharing is \
                 permitted and is a DECISION — add the pair to `SHARED_PAIRS` with \
                 the argument for it, in this test's own doc comment"
            );
        }
    }
}

/// …and every declared share is **still** a share.
///
/// # Why the other direction needs its own test
///
/// `only_the_documented_assets_are_shared` walks the icons and asks whether
/// each real share is blessed. It is silent about a blessing with nothing
/// behind it — so an entry survives its own subject, and what survives is a
/// sentence saying *"these two deliberately draw one picture"* about two icons
/// that no longer do.
///
/// That is not tidiness. A stale entry is a **licence**: the next reader who
/// wants two roles to share art finds a precedent in the list, and the
/// precedent is a state that has not existed for months. This project has
/// already paid for the same shape twice in one week — a gate exemption whose
/// premise expired within a day, and four doc comments citing a test that had
/// been renamed sixteen days earlier.
///
/// ⇒ Blessings expire with their subject, and something has to notice.
#[test]
fn every_declared_share_is_still_a_share() {
    for pair in SHARED_PAIRS {
        let icons: Vec<Icon> = pair
            .iter()
            .map(|name| {
                Icon::from_key(name).unwrap_or_else(|| panic!("`{name}` is not an icon key"))
            })
            .collect();
        let first = icons[0].source();
        assert!(
            icons.iter().all(|i| i.source() == first),
            "SHARED_PAIRS still blesses {pair:?}, but they no longer draw one asset. Delete the \
             entry. A blessing left behind after its subject is gone reads as a decision somebody \
             made and is a precedent for a share nobody argued for."
        );
    }
}

/// Every variant has non-empty art. A `source()` arm wired to the wrong
/// (or an empty) constant would otherwise only show up as a blank
/// button.
#[test]
fn every_icon_has_source_text() {
    for &icon in Icon::ALL {
        let src = icon.source();
        assert!(
            src.contains("<svg"),
            "icon '{}' has no <svg> root in its source",
            icon.name()
        );
    }
}
