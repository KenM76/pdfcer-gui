//! The renderer's own caps, by the keys the settings store holds them under.
//!
//! Contract: every key in `RENDER_LIMIT_KEYS` has one.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-foundation/renderlimits.md`.

use pdfcer_render::RenderLimits;

/// The renderer's built-in cap for the limit stored as `key`.
#[must_use]
pub fn built_in(key: &str) -> Option<u64> {
    RenderLimits::default().get(key).flatten()
}

#[cfg(test)]
mod tests {
    use super::built_in;
    use pdfcer_render::RenderLimits;
    use pdfcer_settings::RENDER_LIMIT_KEYS;

    #[test]
    fn the_store_and_the_renderer_name_the_same_limits() {
        assert_eq!(RENDER_LIMIT_KEYS, RenderLimits::NAMES);
        for key in RENDER_LIMIT_KEYS {
            assert!(built_in(key).is_some(), "{key} has no built-in cap");
        }
    }
}
