//! # `app::status::readmode` — the one line that says how to get the
//! application back
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/status/readmode.md`.

pub(super) use pdfcer_gui_readmode::bar::show;

#[cfg(test)]
mod tests {
    use crate::app::status::test_support::settled_bar_frame;
    use egui::Context;

    /// **Nothing is said when read mode is off**, and this is the half of
    /// the pair that is easy to get vacuously right.
    #[test]
    fn the_ordinary_state_says_nothing_about_read_mode() {
        let ctx = Context::default();
        assert!(!crate::app::window::read_mode(&ctx));
        let status = crate::app::status::test_support::opened();
        let before = settled_bar_frame(&ctx, &status).expect("the bar laid out");

        crate::app::window::toggle_read_mode(&ctx);
        let after = settled_bar_frame(&ctx, &status).expect("the bar laid out");

        assert!(
            after.1 > before.1,
            "turning read mode on must add shapes to the bar: {before:?} → {after:?}"
        );
        assert_eq!(
            after.0, before.0,
            "★ R128: the line must not change the bar's height, or a fit-to-viewport \
             zoom recomputes from a smaller canvas and the page visibly shrinks"
        );
    }

    /// **The line names the chord the keymap actually holds.**
    #[test]
    fn the_sentence_names_the_binding_the_keymap_holds() {
        let shell = crate::shell::manifest::built_in();
        let bound = crate::app::window::chord_for(shell.keymap.as_ref(), "view.read_mode")
            .expect("the built-in manifest binds a chord to view.read_mode");

        let ctx = Context::default();
        crate::app::window::publish_exit_chord(&ctx, Some(&shell));
        let published = crate::app::window::exit_chord(&ctx).expect("a published chord");
        assert_eq!(published, bound);

        let sentence = crate::text::window::status_read_mode(&published);
        assert!(
            sentence.contains(bound),
            "the statement must name the live binding: {sentence:?} does not contain {bound:?}"
        );
    }

    /// **A context nothing has published into offers no chord**, and the line
    /// falls to the button rather than to a guess.
    #[test]
    fn an_unpublished_context_names_no_key() {
        let ctx = Context::default();
        assert_eq!(crate::app::window::exit_chord(&ctx), None);
        crate::app::window::publish_exit_chord(&ctx, None);
        assert_eq!(crate::app::window::exit_chord(&ctx), None);
    }
}
