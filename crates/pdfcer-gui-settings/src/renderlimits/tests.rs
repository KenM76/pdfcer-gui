//! The page's controls, driven headless: each edits the limit it names.

use super::{ROWS, group};
use crate::Draft;
use crate::text::settings as t;
use pdfcer_gui_foundation::renderlimits::built_in;
use pdfcer_settings::{
    LimitSetting, RENDER_LIMIT_KEYS, RenderLimitSettings, Settings, parse_limit_setting,
};

/// The page in a headless window, tall enough to show every row.
struct Page {
    ctx: egui::Context,
    draft: Draft,
}

impl Page {
    fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            draft: Draft::new(
                &Settings::default(),
                &pdfcer_gui_prefs::prefs::Prefs::default(),
            ),
        }
    }

    /// Draw one frame with `events`; every text drawn and where.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 1600.0),
            )),
            events,
            ..Default::default()
        };
        let draft = &mut self.draft;
        let output = self.ctx.run_ui(input, |ui| group(ui, draft));
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                // The layout's rectangle: with no fonts loaded there are no
                // glyph meshes, so the visual one is not a number.
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    text.galley.rect.translate(text.pos.to_vec2()),
                )),
                _ => None,
            })
            .collect()
    }

    fn click(&mut self, at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }

    /// Click the first text reading `text` below the row named for `key`.
    fn press(&mut self, key: &str, text: &str) {
        let drawn = self.frame(Vec::new());
        let name = t::render_limit_name(key);
        let row = drawn.iter().position(|(s, _)| s == name);
        let row = row.unwrap_or_else(|| panic!("no row names `{key}`"));
        let hit = drawn[row..].iter().find(|(s, _)| s == text);
        let at = hit
            .unwrap_or_else(|| panic!("`{key}` offers no {text:?}"))
            .1
            .center();
        self.click(at);
    }

    fn get(&self, key: &str) -> LimitSetting {
        let limits = &self.draft.working.render_limits;
        limits.get(key).expect("a known key")
    }
}

/// The page has exactly one row per limit the store carries.
#[test]
fn every_limit_the_store_carries_has_a_row() {
    let mut rows = ROWS.to_vec();
    let mut keys = RENDER_LIMIT_KEYS.to_vec();
    rows.sort_unstable();
    keys.sort_unstable();
    assert_eq!(rows, keys);
    for key in ROWS {
        assert!(!t::render_limit_name(key).is_empty(), "{key} has no name");
        assert!(!t::render_limit_note(key).is_empty(), "{key} has no note");
    }
}

/// Each row's answers edit that row's limit and no other.
#[test]
fn every_row_edits_its_own_limit_and_no_other() {
    for key in RENDER_LIMIT_KEYS {
        let mut page = Page::new();
        let mut want = RenderLimitSettings::default();

        page.press(key, t::render_limit_none());
        want.set(key, LimitSetting::Unlimited);
        assert_eq!(page.draft.working.render_limits, want, "{key}: no limit");

        page.press(key, t::render_limit_own());
        let normal = built_in(key).expect("every limit has a built-in value");
        want.set(key, LimitSetting::At(normal));
        assert_eq!(page.draft.working.render_limits, want, "{key}: my own");

        let normal = t::render_limit_default(&t::render_limit_amount(key, normal));
        page.press(key, &normal);
        assert_eq!(
            page.draft.working.render_limits,
            RenderLimitSettings::default(),
            "{key}: normal"
        );
    }
}

/// Typing in a row's box sets that limit, and the box shows what is stored
/// once it is left.
#[test]
fn a_typed_value_is_stored_and_the_box_does_not_go_stale() {
    for (key, typed, want) in [
        ("max_page_content", "3 MiB", 3 << 20),
        ("max_nested_paints", "1,234", 1234),
    ] {
        let mut page = Page::new();
        page.press(key, t::render_limit_own());
        let shown = t::render_limit_amount(key, built_in(key).expect("built in"));
        page.press(key, &shown);
        // Where the caret lands depends on whether this build loads fonts:
        // without them text has no width. Deleting both ways empties the box.
        let delete = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        page.frame(vec![delete(egui::Key::Delete); shown.len()]);
        page.frame(vec![delete(egui::Key::Backspace); shown.len()]);
        page.frame(vec![egui::Event::Text(typed.to_owned())]);
        assert_eq!(page.get(key), LimitSetting::At(want), "{key}");

        // Leave the box, then discard as Cancel does.
        page.click(egui::pos2(890.0, 1590.0));
        page.draft.working = Settings::default();
        let drawn = page.frame(Vec::new());
        assert!(
            !drawn.iter().any(|(s, _)| s == typed),
            "{key}: the box still shows a discarded value"
        );
    }
}

/// While every limit is lifted, the per-limit "No limit" is inert and a value
/// of the operator's own is still offered.
#[test]
fn lifting_every_limit_greys_the_answer_it_already_gives() {
    let mut page = Page::new();
    page.draft.working.render_limits.off = true;
    page.press("max_coverage", t::render_limit_none());
    assert_eq!(page.get("max_coverage"), LimitSetting::Default);
    page.press("max_coverage", t::render_limit_own());
    assert!(matches!(page.get("max_coverage"), LimitSetting::At(_)));
}

/// The master choice and the reset are real controls.
#[test]
fn the_master_choice_lifts_and_the_reset_restores() {
    let mut page = Page::new();
    let at = |page: &mut Page, text: &str| {
        let drawn = page.frame(Vec::new());
        let hit = drawn.iter().find(|(s, _)| s == text);
        hit.unwrap_or_else(|| panic!("no {text:?}")).1.center()
    };
    let lift = at(&mut page, t::render_limits_lift_label());
    page.click(lift);
    assert!(page.draft.working.render_limits.off);
    page.press("max_coverage", t::render_limit_own());
    let reset = at(&mut page, t::render_limits_reset());
    page.click(reset);
    assert_eq!(
        page.draft.working.render_limits,
        RenderLimitSettings::default()
    );
}

/// The shown amount reads back as the same value, so opening the box and
/// leaving it never changes a limit.
#[test]
fn every_shown_amount_reads_back_as_itself() {
    for key in RENDER_LIMIT_KEYS {
        for n in [0, 1, 999, 1000, 1025, 1 << 20, 3 << 30, 1_000_000] {
            let shown = t::render_limit_amount(key, n);
            assert_eq!(
                parse_limit_setting(key, &shown).ok(),
                Some(LimitSetting::At(n)),
                "{key}: {shown}"
            );
        }
    }
    assert_eq!(
        t::render_limit_amount("max_page_content", 512 << 20),
        "512 MiB"
    );
    assert_eq!(
        t::render_limit_amount("max_ps_steps", 1_000_000),
        "1,000,000"
    );
}
