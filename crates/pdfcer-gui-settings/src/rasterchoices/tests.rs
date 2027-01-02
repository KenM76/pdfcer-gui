//! The page's answers, driven headless: each stores the value it names.

use super::{UNSET, group};
use crate::Draft;
use crate::text::settings as t;
use pdfcer_settings::{RASTER_CHOICE_KEYS, RasterChoiceSettings, Settings, raster_choice_values};

/// Every question: its key, its title and its answers.
fn questions() -> Vec<(&'static str, &'static str, Vec<t::RasterAnswer>)> {
    vec![
        (
            "image_edges",
            t::picture_edges_title(),
            t::picture_edges().to_vec(),
        ),
        (
            "text_stroke_width",
            t::thin_letters_title(),
            t::thin_letters().to_vec(),
        ),
        (
            "sub_pixel_fill",
            t::tiny_shapes_title(),
            t::tiny_shapes().to_vec(),
        ),
        (
            "glyph_raster",
            t::letter_shapes_title(),
            t::letter_shapes().to_vec(),
        ),
    ]
}

/// The page in a headless window, tall enough to show every answer.
struct Page {
    ctx: egui::Context,
    draft: Draft,
}

/// What one frame drew: each text and where, and every circle.
struct Drawn {
    texts: Vec<(String, egui::Rect)>,
    circles: Vec<egui::epaint::CircleShape>,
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

    fn frame(&mut self, events: Vec<egui::Event>) -> Drawn {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 1600.0),
            )),
            events,
            ..Default::default()
        };
        let draft = &mut self.draft;
        let output = self.ctx.run_ui(input, |ui| group(ui, draft));
        let mut drawn = Drawn {
            texts: Vec::new(),
            circles: Vec::new(),
        };
        for s in &output.shapes {
            match &s.shape {
                // The layout's rectangle: with no fonts loaded there are no
                // glyph meshes, so the visual one is not a number.
                egui::Shape::Text(text) => drawn.texts.push((
                    text.galley.text().to_owned(),
                    text.galley.rect.translate(text.pos.to_vec2()),
                )),
                egui::Shape::Circle(c) => drawn.circles.push(*c),
                _ => {}
            }
        }
        drawn
    }

    /// The row an answer's label is on, by its vertical centre.
    fn label_at(&mut self, label: &str) -> egui::Pos2 {
        let drawn = self.frame(Vec::new());
        let hit = drawn.texts.iter().find(|(s, _)| s == label);
        hit.unwrap_or_else(|| panic!("no answer reads {label:?}"))
            .1
            .center()
    }

    fn press(&mut self, label: &str) {
        let at = self.label_at(label);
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

    /// Whether the radio beside `label` has its dot.
    fn selected(&mut self, label: &str) -> bool {
        let y = self.label_at(label).y;
        let drawn = self.frame(Vec::new());
        // A radio draws its ring, and inside it a dot when it is selected.
        drawn
            .circles
            .iter()
            .filter(|c| (c.center.y - y).abs() < 3.0)
            .count()
            == 2
    }

    fn choices(&self) -> RasterChoiceSettings {
        self.draft.working.raster_choices
    }
}

/// The page asks about exactly the choices the store carries, and offers every
/// value of each.
#[test]
fn every_choice_the_store_carries_is_offered_with_every_value() {
    let keys: Vec<&str> = questions().iter().map(|q| q.0).collect();
    let mut stored = RASTER_CHOICE_KEYS.to_vec();
    let mut asked = keys.clone();
    stored.sort_unstable();
    asked.sort_unstable();
    assert_eq!(asked, stored);
    for (key, _, answers) in questions() {
        assert_eq!(
            answers.iter().filter(|a| a.1).count(),
            1,
            "{key}: one normal"
        );
        for value in raster_choice_values(key).expect("a known key") {
            assert!(answers.iter().any(|a| a.0 == *value), "{key} lacks {value}");
        }
    }
}

/// The answer marked normal is what the renderer does with nothing stored.
#[test]
fn the_normal_answer_is_what_the_renderer_does_by_itself() {
    use pdfcer_gui_base::settings::SettingsExt as _;
    let plain = Settings::default().render_options();
    for (key, _, answers) in questions() {
        let normal = answers.iter().find(|a| a.1).expect("one normal answer");
        let mut settings = Settings::default();
        let set = settings.raster_choices.set(key, normal.0);
        set.expect("a stored value");
        let with = settings.render_options();
        assert_eq!(with.image_edges, plain.image_edges, "{key}");
        assert_eq!(with.text_stroke_width, plain.text_stroke_width, "{key}");
        assert_eq!(with.sub_pixel_fill, plain.sub_pixel_fill, "{key}");
        assert_eq!(with.glyph_raster, plain.glyph_raster, "{key}");
    }
}

/// Each answer stores its own value under its own key and nothing else, and
/// the normal one stores nothing.
#[test]
fn every_answer_edits_its_own_choice_and_no_other() {
    for (key, _, answers) in questions() {
        let normal = answers.iter().find(|a| a.1).expect("one normal answer");
        for a in answers.iter().filter(|a| !a.1) {
            let mut page = Page::new();
            page.press(a.2);
            let mut want = RasterChoiceSettings::default();
            want.set(key, a.0).expect("a stored value");
            assert_eq!(page.choices(), want, "{key} = {}", a.0);
            page.press(normal.2);
            assert!(page.choices().is_default(), "{key}: back to normal");
        }
    }
}

/// A value another program wrote is shown selected, and pressing it again does
/// not rewrite it, even where it is the normal one written out.
#[test]
fn a_stored_value_is_shown_and_kept() {
    for (key, _, answers) in questions() {
        for a in answers.iter().filter(|a| a.0 != UNSET) {
            let mut page = Page::new();
            let store = &mut page.draft.working.raster_choices;
            store.set(key, a.0).expect("a stored value");
            let before = page.choices();
            for other in &answers {
                assert_eq!(page.selected(other.2), other.0 == a.0, "{key}: {}", other.0);
            }
            page.press(a.2);
            assert_eq!(page.choices(), before, "{key} = {}", a.0);
        }
    }
}
