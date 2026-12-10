//! How long a flick glides before it stops, as the operator sets it.

use std::fmt::Write as _;
use std::ops::RangeInclusive;

use egui::{Response, Slider, Ui};

use crate::text;

/// The preferences-file key.
pub const KEY: &str = "flick_glide_percent"; // ui-text-exempt: a preferences-file key

/// The settings a glide may take, in percent of Android's own.
pub const RANGE: RangeInclusive<u16> = 50..=400;

/// The step the slider moves in, percent.
const STEP: f64 = 10.0;

/// A glide's length, in percent of Android's own; 100 is the shipped feel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glide(u16);

impl Default for Glide {
    fn default() -> Self {
        Self(100)
    }
}

impl Glide {
    /// A glide of `percent`, held inside [`RANGE`].
    #[must_use]
    pub fn percent(percent: u16) -> Self {
        Self(percent.clamp(*RANGE.start(), *RANGE.end()))
    }

    /// What a flick's distance and its duration are multiplied by, so the
    /// pages leave the finger at its own speed whatever the setting.
    #[must_use]
    pub fn factor(self) -> f32 {
        f32::from(self.0) / 100.0
    }

    /// Read one preferences line: `None` when `key` is not [`KEY`],
    /// `Some(false)` when its value is not a whole number.
    pub fn parse_key(&mut self, key: &str, value: &str) -> Option<bool> {
        if key != KEY {
            return None;
        }
        let read = value.trim().parse().map(Self::percent);
        if let Ok(glide) = read {
            *self = glide;
        }
        Some(read.is_ok())
    }

    /// Append the preferences-file block.
    pub fn write_block(self, out: &mut String) {
        out.push_str(
            "\n\
             # flick_glide_percent: 50 to 400 (default 100). How far and how long\n\
             # a finger flick keeps the pages moving before they stop.\n",
        );
        let _ = writeln!(out, "{KEY} = {}", self.0); // ui-text-exempt: a preferences-file line, never displayed
    }

    /// The slider that sets it, with the note that says how to choose.
    pub fn slider(&mut self, ui: &mut Ui) -> Response {
        let slider = ui.add(
            Slider::new(&mut self.0, RANGE)
                .step_by(STEP)
                .suffix(text::SUFFIX)
                .text(text::SLIDER),
        );
        ui.label(egui::RichText::new(text::NOTE).small().weak());
        slider
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_survives_the_file_and_a_bad_one_changes_nothing() {
        let mut out = String::new();
        Glide::percent(250).write_block(&mut out);
        let (key, value) = out.lines().last().unwrap().split_once(" = ").unwrap();
        let mut back = Glide::default();
        assert_eq!(back.parse_key(key, value), Some(true));
        assert_eq!(back, Glide::percent(250));
        assert_eq!(back.parse_key(KEY, "far"), Some(false));
        assert_eq!(back.parse_key("other", "70"), None);
        assert_eq!(back, Glide::percent(250));
    }

    #[test]
    fn a_setting_past_the_range_is_held_to_it() {
        assert_eq!(Glide::percent(9000), Glide::percent(400));
        assert_eq!(Glide::percent(0), Glide::percent(50));
        assert!((Glide::default().factor() - 1.0).abs() < f32::EPSILON);
    }
}
