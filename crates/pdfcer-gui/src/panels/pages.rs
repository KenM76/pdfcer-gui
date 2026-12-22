//! # `panels::pages` — the Pages panel, re-exported from `pdfcer-gui-pages`
//!
//! The tests here reach the app's menu document and command registry, which
//! the panel's crate cannot see.

pub use pdfcer_gui_pages::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// **The menu context this panel attaches is spelled once, and is
    /// now defined.**
    #[test]
    fn the_page_tile_menu_context_is_named_and_defined() {
        assert_eq!(PAGES_ROW, "pages.row");
        assert_eq!(
            PAGES_ROW,
            crate::shell::menus::PAGES_ROW,
            "the two spellings of this context id have drifted apart, which detaches every tile's menu with no error anywhere"
        );
        let menus = crate::shell::menus::built_in();
        assert!(
            menus.get(PAGES_ROW).is_some(),
            "`{PAGES_ROW}` is attached by every tile and defined by nothing, so the right-click opens nothing"
        );
        assert!(
            crate::shell::menus::CONTEXTS.contains(&PAGES_ROW),
            "the context list and the menu document disagree"
        );
    }

    /// **Every page verb this panel means to offer is a registered
    /// command.**
    #[test]
    fn every_page_verb_the_menu_would_offer_is_registered() {
        use egui_shell::CommandRegistry;
        let mut registry = CommandRegistry::new();
        crate::shell::commands::register(&mut registry);
        for id in [
            "pages.rotate_left",
            "pages.rotate_right",
            "pages.delete",
            "pages.extract",
            "pages.move_up",
            "pages.move_down",
        ] {
            assert!(
                registry.get(id).is_some(),
                "`{id}` is not registered, so a menu row for it would render \
                 nothing at all"
            );
        }
        // …and the two the menu deliberately leaves out are absent from that
        // list rather than forgotten: `pages.merge_into` and `pages.split` are
        // document-level verbs that act on the whole file rather than on the
        // sheets pointed at. Both stay on the ribbon's Pages tab.
        for id in ["pages.merge_into", "pages.split"] {
            assert!(
                registry.get(id).is_some(),
                "`{id}` is expected to exist on the ribbon even though the \
                 tile menu does not offer it"
            );
        }
    }
}
