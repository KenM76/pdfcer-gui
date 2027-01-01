//! The page-work limits a render reached, named as the Settings window names
//! them.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-shelldialogs/notes/limits.md`.

use pdfcer_gui_settings::text::settings::render_limit_name;

use crate::text::status as t;

/// One sentence naming every limit `d` says shaped the page, or `None` when
/// none did.
pub(super) fn finding(d: &pdfcer_render::Diagnostics) -> Option<String> {
    let reached = d.all_limits_reached();
    let names: Vec<&str> = reached.names().map(render_limit_name).collect();
    (!names.is_empty()).then(|| t::diagnostics_limits_reached(&names))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_render::{Diagnostics, RenderLimits, RenderOptions};

    fn drawn_under(limits: RenderLimits) -> Diagnostics {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../pdfcer/fixtures/synthetic/pageops/four-pages.pdf"
        );
        let bytes = std::fs::read(path).expect("the fixture");
        let doc = pdfcer_model::document::Document::from_bytes(bytes).expect("it parses");
        let pages = pdfcer_model::page_tree::pages(&doc).expect("it has pages");
        let options = RenderOptions::default().with_render_limits(limits);
        pdfcer_render::render_page_with(&doc, &pages[0], 1.0, &options)
            .expect("it draws")
            .diagnostics
    }

    #[test]
    fn a_page_cut_short_names_the_limit_that_cut_it() {
        let normal = RenderLimits::default();
        assert_eq!(finding(&drawn_under(normal)), None);
        for (limits, key) in [
            (normal.with_max_page_content(Some(0)), "max_page_content"),
            (normal.with_max_coverage(Some(0)), "max_coverage"),
        ] {
            let said = finding(&drawn_under(limits)).expect(key);
            assert!(said.contains(render_limit_name(key)), "{said}");
        }
    }

    #[test]
    fn every_limit_is_named_once_wherever_it_was_reached() {
        for name in RenderLimits::NAMES {
            let mut d = Diagnostics::default();
            assert!(d.limits_reached.insert(name));
            assert!(d.shading.limits_reached.insert(name));
            let said = finding(&d).expect(name);
            let words = render_limit_name(name);
            assert!(!words.is_empty(), "{name}");
            assert_eq!(said.matches(words).count(), 1, "{said}");
        }
    }
}
