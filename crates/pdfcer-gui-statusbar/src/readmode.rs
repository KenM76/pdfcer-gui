//! # `app::status::readmode` — the one line that says how to get the
//! application back
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/readmode.md`.

pub(super) use pdfcer_gui_readmode::bar::show;

#[cfg(test)]
mod tests {
    use crate::test_support::settled_bar_frame;
    use egui::Context;

    /// **Nothing is said when read mode is off**, and this is the half of
    /// the pair that is easy to get vacuously right.
    #[test]
    fn the_ordinary_state_says_nothing_about_read_mode() {
        let ctx = Context::default();
        assert!(!pdfcer_gui_base::windowshape::read_mode(&ctx));
        let status = crate::test_support::opened();
        let before = settled_bar_frame(&ctx, &status).expect("the bar laid out");

        pdfcer_gui_base::windowshape::toggle_read_mode(&ctx);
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

    /// **A context nothing has published into offers no chord**, and the line
    /// falls to the button rather than to a guess.
    #[test]
    fn an_unpublished_context_names_no_key() {
        let ctx = Context::default();
        assert_eq!(pdfcer_gui_base::windowshape::exit_chord(&ctx), None);
        pdfcer_gui_base::windowshape::publish_exit_chord(&ctx, None);
        assert_eq!(pdfcer_gui_base::windowshape::exit_chord(&ctx), None);
    }
}
