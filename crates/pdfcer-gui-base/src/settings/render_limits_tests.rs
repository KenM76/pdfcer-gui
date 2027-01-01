//! The operator's render limits reach a real render through
//! `SettingsExt::render_options`, the one funnel every render route takes.

use super::SettingsExt;
use crate::opendoc::fixtures::engine_fixture;
use pdfcer_model::document::Document;
use pdfcer_settings::{LimitSetting, RENDER_LIMIT_KEYS, Settings};

fn with(key: &str, setting: LimitSetting) -> Settings {
    let mut settings = Settings::default();
    assert!(settings.render_limits.set(key, setting), "{key}");
    settings
}

/// Pixels of the fixture's first page that are neither clear nor white.
fn inked(settings: &Settings) -> usize {
    let bytes = std::fs::read(engine_fixture("pageops/four-pages.pdf")).expect("the fixture");
    let doc = Document::from_bytes(bytes).expect("it parses");
    let pages = pdfcer_model::page_tree::pages(&doc).expect("it has pages");
    let options = settings.render_options();
    let page = pdfcer_render::render_page_with(&doc, &pages[0], 1.0, &options).expect("it draws");
    page.pixmap
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] != 0 && p[..3] != [255, 255, 255])
        .count()
}

#[test]
fn every_limit_reaches_the_renderers_options_under_its_own_name() {
    let normal = Settings::default().render_options().render_limits;
    assert!(normal.is_default());
    for (cap, key) in (7_u64..).zip(RENDER_LIMIT_KEYS) {
        let limits = with(key, LimitSetting::At(cap))
            .render_options()
            .render_limits;
        assert_eq!(limits.get(key), Some(Some(cap)), "{key}");
        for other in RENDER_LIMIT_KEYS.into_iter().filter(|k| *k != key) {
            assert_eq!(limits.get(other), normal.get(other), "{key} moved {other}");
        }
        let lifted = with(key, LimitSetting::Unlimited)
            .render_options()
            .render_limits;
        assert_eq!(lifted.get(key), Some(None), "{key}");
    }
    let mut off = Settings::default();
    off.render_limits.off = true;
    assert!(off.render_options().render_limits.is_off());
    off.render_limits.set("max_coverage", LimitSetting::At(8));
    let held = off.render_options().render_limits;
    for key in RENDER_LIMIT_KEYS {
        let want = (key == "max_coverage").then_some(8);
        assert_eq!(held.get(key), Some(want), "{key}");
    }
}

#[test]
fn a_low_limit_changes_the_drawn_page_and_the_default_restores_it() {
    let normal = inked(&Settings::default());
    assert!(normal > 0, "the fixture's page draws nothing to lose");
    let mut settings = with("max_page_content", LimitSetting::At(0));
    assert_eq!(inked(&settings), 0, "no content is read, so none is drawn");
    settings
        .render_limits
        .set("max_page_content", LimitSetting::Default);
    assert_eq!(inked(&settings), normal);
}

#[test]
fn every_limit_survives_a_save_and_a_reload() {
    let mut settings = Settings::default();
    settings.render_limits.off = true;
    for (n, key) in (1025_u64..).zip(RENDER_LIMIT_KEYS) {
        let setting = match n % 3 {
            0 => LimitSetting::Default,
            1 => LimitSetting::Unlimited,
            _ => LimitSetting::At(n),
        };
        settings.render_limits.set(key, setting);
    }
    let mut notes = Vec::new();
    let read = Settings::parse(&settings.write_to_string(), &mut notes);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(read.render_limits, settings.render_limits);
    assert_eq!(
        read.render_options().render_limits,
        settings.render_options().render_limits
    );
}
