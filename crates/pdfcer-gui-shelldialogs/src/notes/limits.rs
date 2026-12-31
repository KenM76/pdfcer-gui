//! The page-work limits a render reached, named as the Settings window names
//! them.
//!
//! The renderer says which limit it reached only inside the text of its sample
//! notes, so this module recognises that text. A limit it does not recognise is
//! still counted by [`super::ink`], without its name.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-shelldialogs/notes/limits.md`.

use pdfcer_gui_settings::text::settings::render_limit_name;

use crate::text::status as t;

/// The renderer's wording for each limit, and the limit's settings key.
const MARKS: [(&str, &str); 9] = [
    ("MAX_PAGE_CONTENT", "max_page_content"),
    ("MAX_NESTED_PAINTS", "max_nested_paints"),
    ("COVERAGE_PER_CANVAS", "max_coverage"),
    ("copies per step exceed the ceiling", "max_tile_copies"), // ui-text-exempt: matched, never shown
    ("max_mesh_records limit", "max_mesh_records"), // ui-text-exempt: matched, never shown
    ("past the vertex ceiling", "max_mesh_records"), // ui-text-exempt: matched, never shown
    ("max_mesh_triangles limit", "max_mesh_triangles"), // ui-text-exempt: matched, never shown
    ("MAX_TRIANGLES", "max_mesh_triangles"),
    ("MAX_FUNCTION_WORK", "max_function_work"),
];

/// The settings keys of the limits `d` says were reached, each once.
fn reached(d: &pdfcer_render::Diagnostics) -> Vec<&'static str> {
    let mut keys = Vec::new();
    let notes = d.sample_ops.iter().chain(&d.shading.notes);
    for note in notes.chain(&d.color.notes) {
        for (mark, key) in MARKS {
            if note.contains(mark) && !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    keys
}

/// One sentence naming every limit reached, or `None` when none was.
pub(super) fn finding(d: &pdfcer_render::Diagnostics) -> Option<String> {
    let names: Vec<&str> = reached(d).into_iter().map(render_limit_name).collect();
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

    /// Real renders, so a change to the renderer's wording is caught here.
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
    fn each_limit_is_named_once_however_often_it_is_reached() {
        let mut d = Diagnostics::default();
        for (mark, _) in MARKS {
            d.shading.notes.push(format!("reached {mark}"));
            d.sample_ops.push(format!("again {mark}"));
        }
        let keys = reached(&d);
        assert_eq!(keys.len(), 7, "{keys:?}");
        assert!(keys.iter().all(|k| !render_limit_name(k).is_empty()));
    }
}
