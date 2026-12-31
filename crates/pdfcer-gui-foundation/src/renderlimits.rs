//! # `renderlimits` — the operator's render limits as the renderer takes them
//!
//! [`resolve`] is the one conversion from the stored limits to the caps a
//! render enforces; the render funnel (`pdfcer_gui_base::settings`) calls it
//! for every render.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-foundation/renderlimits.md`.

use pdfcer_render::RenderLimits;
use pdfcer_settings::{LimitSetting, RenderLimitSettings};

/// The caps `stored` asks for: the built-in caps, or none when
/// `stored.off`, with each key's own value or `unlimited` applied on top.
#[must_use]
pub fn resolve(stored: &RenderLimitSettings) -> RenderLimits {
    let mut limits = if stored.off {
        RenderLimits::off()
    } else {
        RenderLimits::default()
    };
    for (key, setting) in stored.iter() {
        let known = match setting {
            LimitSetting::At(cap) => limits.set(key, Some(cap)),
            LimitSetting::Unlimited => limits.set(key, None),
            _ => true,
        };
        debug_assert!(known, "the renderer has no limit called {key}");
    }
    limits
}

/// The renderer's built-in cap for the limit stored as `key`.
#[must_use]
pub fn built_in(key: &str) -> Option<u64> {
    RenderLimits::default().get(key).flatten()
}

#[cfg(test)]
mod tests {
    use super::{built_in, resolve};
    use pdfcer_render::RenderLimits;
    use pdfcer_settings::{LimitSetting, RENDER_LIMIT_KEYS, RenderLimitSettings};

    fn with(off: bool, key: &str, setting: LimitSetting) -> RenderLimits {
        let mut stored = RenderLimitSettings::default();
        stored.off = off;
        assert!(stored.set(key, setting), "{key}");
        resolve(&stored)
    }

    #[test]
    fn the_store_and_the_renderer_name_the_same_limits() {
        assert_eq!(RENDER_LIMIT_KEYS, RenderLimits::NAMES);
        for key in RENDER_LIMIT_KEYS {
            assert!(built_in(key).is_some(), "{key} has no built-in cap");
        }
    }

    #[test]
    fn each_limit_reaches_its_own_cap_and_no_other() {
        for key in RENDER_LIMIT_KEYS {
            for (setting, want) in [
                (LimitSetting::At(7), Some(7)),
                (LimitSetting::At(0), Some(0)),
                (LimitSetting::Unlimited, None),
            ] {
                let got = with(false, key, setting);
                for other in RENDER_LIMIT_KEYS {
                    let expected = if other == key { want } else { built_in(other) };
                    assert_eq!(got.get(other), Some(expected), "{key} {setting:?}: {other}");
                }
            }
        }
    }

    #[test]
    fn untouched_limits_are_the_renderers_own() {
        assert!(resolve(&RenderLimitSettings::default()).is_default());
    }

    #[test]
    fn off_lifts_every_limit_except_one_given_its_own_value() {
        let mut stored = RenderLimitSettings::default();
        stored.off = true;
        assert!(resolve(&stored).is_off());
        for key in RENDER_LIMIT_KEYS {
            let got = with(true, key, LimitSetting::At(7));
            for other in RENDER_LIMIT_KEYS {
                let expected = (other == key).then_some(7);
                assert_eq!(got.get(other), Some(expected), "{key}: {other}");
            }
        }
    }
}
