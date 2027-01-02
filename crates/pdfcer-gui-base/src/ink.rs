//! # `ink` — a document colour in the device space the file stores it in
//!
//! Contract: an [`Ink`] is never converted unless a caller asks for another
//! [`Space`]. [`Ink::convert`] keeps the colour pdfcer draws and says whether
//! the new space can draw it. The picker that edits one is
//! `pdfcer_gui_colourpick`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/ink.md`.

use egui::Color32;

/// A device colour space a target can store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    /// `DeviceGray`.
    Gray,
    /// `DeviceRGB`.
    Rgb,
    /// `DeviceCMYK`.
    Cmyk,
}

/// A device colour, each component in `0.0..=1.0` as the file stores it
/// (grey 0 is black; CMYK 1 is full ink).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ink {
    /// One component.
    Gray(f32),
    /// Red, green, blue.
    Rgb([f32; 3]),
    /// Cyan, magenta, yellow, black.
    Cmyk([f32; 4]),
}

impl Ink {
    /// Black in `space`.
    #[must_use]
    pub const fn black(space: Space) -> Self {
        match space {
            Space::Gray => Self::Gray(0.0),
            Space::Rgb => Self::Rgb([0.0; 3]),
            Space::Cmyk => Self::Cmyk([0.0, 0.0, 0.0, 1.0]),
        }
    }

    /// From 8-bit sRGB.
    #[must_use]
    pub fn from_srgb(rgb: [u8; 3]) -> Self {
        Self::Rgb(rgb.map(|c| f32::from(c) / 255.0))
    }

    /// The space this colour is in.
    #[must_use]
    pub const fn space(self) -> Space {
        match self {
            Self::Gray(_) => Space::Gray,
            Self::Rgb(_) => Space::Rgb,
            Self::Cmyk(_) => Space::Cmyk,
        }
    }

    /// 8-bit RGB, for an RGB colour only.
    #[must_use]
    pub fn srgb(self) -> Option<[u8; 3]> {
        match self {
            Self::Rgb(c) => Some(c.map(byte)),
            _ => None,
        }
    }

    /// This colour in `space`; itself when already there.
    #[must_use]
    pub fn to_space(self, space: Space) -> Self {
        self.convert(space).ink
    }

    /// This colour in `space` as pdfcer draws it, and whether `space` can
    /// draw it. Grey takes the §10.4.2 luminance of the drawn RGB.
    #[must_use]
    pub fn convert(self, space: Space) -> Converted {
        let exact = |ink| Converted {
            ink,
            in_gamut: true,
        };
        if self.space() == space {
            return exact(self);
        }
        let [r, g, b] = self.rgb();
        match space {
            Space::Gray => exact(Self::Gray(0.11f32.mul_add(b, 0.3f32.mul_add(r, 0.59 * g)))),
            Space::Rgb => exact(Self::Rgb([r, g, b])),
            Space::Cmyk => {
                let fit = pdfcer_color::color::srgb_to_cmyk(r, g, b);
                Converted {
                    ink: Self::Cmyk(fit.cmyk),
                    in_gamut: fit.in_gamut,
                }
            }
        }
    }

    /// Red, green and blue as pdfcer draws this colour.
    #[must_use]
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Self::Gray(v) => [v; 3],
            Self::Rgb(c) => c,
            Self::Cmyk([c, m, y, k]) => pdfcer_color::color::cmyk_to_srgb(c, m, y, k),
        }
    }

    /// A screen colour for the swatch, as pdfcer renders the stored colour
    /// (`annot_author::Color::to_device_rgb`), so the swatch matches the page.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // colour channels are 0..1
    pub fn screen(self) -> Color32 {
        let [r, g, b] = pdfcer_forms::annot_author::Color::from(self)
            .to_device_rgb()
            .map(|v| byte(v as f32));
        // DOCUMENT COLOUR: the ink being edited, not chrome.
        Color32::from_rgb(r, g, b)
    }
}

#[allow(clippy::cast_possible_truncation)] // colour channels are 0..1
impl From<pdfcer_forms::annot_author::Color> for Ink {
    fn from(colour: pdfcer_forms::annot_author::Color) -> Self {
        use pdfcer_forms::annot_author::Color;
        match colour {
            Color::Gray(v) => Self::Gray(v as f32),
            Color::Rgb(r, g, b) => Self::Rgb([r, g, b].map(|v| v as f32)),
            Color::Cmyk(c, m, y, k) => Self::Cmyk([c, m, y, k].map(|v| v as f32)),
        }
    }
}

#[allow(clippy::cast_possible_truncation)] // colour channels are 0..1
impl From<pdfcer_fonts::vartext::TextColor> for Ink {
    fn from(colour: pdfcer_fonts::vartext::TextColor) -> Self {
        use pdfcer_fonts::vartext::TextColor;
        match colour {
            TextColor::Gray(v) => Self::Gray(v as f32),
            TextColor::Rgb(r, g, b) => Self::Rgb([r, g, b].map(|v| v as f32)),
            TextColor::Cmyk(c, m, y, k) => Self::Cmyk([c, m, y, k].map(|v| v as f32)),
        }
    }
}

impl From<Ink> for pdfcer_fonts::vartext::TextColor {
    fn from(ink: Ink) -> Self {
        match ink {
            Ink::Gray(v) => Self::Gray(f64::from(v)),
            Ink::Rgb([r, g, b]) => Self::Rgb(f64::from(r), f64::from(g), f64::from(b)),
            Ink::Cmyk([c, m, y, k]) => {
                Self::Cmyk(f64::from(c), f64::from(m), f64::from(y), f64::from(k))
            }
        }
    }
}

impl From<Ink> for pdfcer_forms::annot_author::Color {
    fn from(ink: Ink) -> Self {
        match ink {
            Ink::Gray(v) => Self::Gray(f64::from(v)),
            Ink::Rgb([r, g, b]) => Self::Rgb(f64::from(r), f64::from(g), f64::from(b)),
            Ink::Cmyk([c, m, y, k]) => {
                Self::Cmyk(f64::from(c), f64::from(m), f64::from(y), f64::from(k))
            }
        }
    }
}

/// A colour as a trace value: its space, then its channels joined by commas
/// to three places (`rgb:1.000,0.000,0.000`). One token, so a trace line
/// stays splittable on whitespace.
#[must_use]
pub fn trace_key(c: pdfcer_forms::annot_author::Color) -> String {
    use pdfcer_forms::annot_author::Color;
    match c {
        Color::Gray(g) => format!("gray:{g:.3}"),
        Color::Rgb(r, g, b) => format!("rgb:{r:.3},{g:.3},{b:.3}"),
        Color::Cmyk(c, m, y, k) => format!("cmyk:{c:.3},{m:.3},{y:.3},{k:.3}"),
    }
}

impl Ink {
    /// A text run's fill in its own space; `None` for a space the picker
    /// cannot edit (`/Separation`, `/DeviceN`, ICC-based, or one the engine
    /// adds later), which must not be rewritten as process colour.
    #[must_use]
    pub fn from_text(colour: pdfcer_text::text_extract::TextColor) -> Option<Self> {
        use pdfcer_text::text_extract::TextColor;
        match colour {
            TextColor::Gray(v) => Some(Self::Gray(v)),
            TextColor::Rgb(r, g, b) => Some(Self::Rgb([r, g, b])),
            TextColor::Cmyk(c, m, y, k) => Some(Self::Cmyk([c, m, y, k])),
            _ => None,
        }
    }

    /// The text fill that writes this ink in its own space.
    #[must_use]
    pub fn fill(self) -> Option<pdfcer_core::text_edit::NewFill> {
        use pdfcer_core::text_edit::{FillModel, NewFill};
        let (model, parts): (FillModel, &[f32]) = match &self {
            Self::Gray(v) => (FillModel::Gray, std::slice::from_ref(v)),
            Self::Rgb(c) => (FillModel::Rgb, c),
            Self::Cmyk(c) => (FillModel::Cmyk, c),
        };
        NewFill::new(model, parts.iter().map(|&v| f64::from(v)).collect()).ok()
    }

    /// One whitespace-free token for a trace line: `cmyk:0.000,…`, `rgb:…`
    /// or `gray:…`.
    #[must_use]
    pub fn token(self) -> String {
        let parts: &[f32] = match &self {
            Self::Gray(v) => std::slice::from_ref(v),
            Self::Rgb(c) => c,
            Self::Cmyk(c) => c,
        };
        let joined: Vec<String> = parts.iter().map(|v| format!("{v:.3}")).collect();
        format!("{}:{}", key(self.space()), joined.join(","))
    }
}

/// A component in `0.0..=1.0` as 8 bits, clamped.
#[must_use]
pub fn byte(v: f32) -> u8 {
    // In range by the clamp, so the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    b
}

/// The result of [`Ink::convert`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Converted {
    /// The colour in the asked-for space.
    pub ink: Ink,
    /// `false` when the space cannot draw the colour and `ink` is the nearest
    /// it can.
    pub in_gamut: bool,
}

/// The machine name of a space, for regions; never displayed.
#[must_use]
pub const fn key(space: Space) -> &'static str {
    match space {
        Space::Gray => "gray",
        Space::Rgb => "rgb",
        Space::Cmyk => "cmyk",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_in_its_own_space_is_never_converted() {
        let cmyk = Ink::Cmyk([0.1, 0.2, 0.3, 0.4]);
        assert_eq!(cmyk.to_space(Space::Cmyk), cmyk);
        let gray = Ink::Gray(0.25);
        assert_eq!(gray.to_space(Space::Gray), gray);
    }

    #[test]
    fn black_and_white_cross_every_space() {
        // CMYK's black is full K, which pdfcer draws as a warm near-black, so
        // only grey and RGB cross exactly.
        for (a, b) in [(Space::Gray, Space::Rgb), (Space::Rgb, Space::Gray)] {
            assert_eq!(Ink::black(a).to_space(b), Ink::black(b));
        }
        for space in [Space::Gray, Space::Rgb] {
            let Ink::Cmyk([.., k]) = Ink::black(space).to_space(Space::Cmyk) else {
                panic!("not CMYK");
            };
            assert!(k > 0.99, "{space:?}: k {k}");
        }
        let white = Ink::Rgb([1.0; 3]);
        let Ink::Cmyk(ink) = white.to_space(Space::Cmyk) else {
            panic!("not CMYK");
        };
        assert!(ink.iter().all(|v| *v < 1e-3), "{ink:?}");
        assert_eq!(white.to_space(Space::Gray), Ink::Gray(1.0));
    }

    #[test]
    fn rgb_to_cmyk_keeps_the_colour_pdfcer_draws() {
        let rgb = [0.8, 0.4, 0.4];
        let converted = Ink::Rgb(rgb).convert(Space::Cmyk);
        assert!(converted.in_gamut);
        for (got, want) in converted.ink.rgb().into_iter().zip(rgb) {
            assert!((got - want).abs() <= 0.5 / 255.0, "{got} vs {want}");
        }
    }

    #[test]
    fn a_colour_cmyk_cannot_draw_says_so() {
        let converted = Ink::from_srgb([0, 160, 255]).convert(Space::Cmyk);
        assert!(!converted.in_gamut);
        assert_eq!(converted.ink.space(), Space::Cmyk);
        assert!(Ink::Gray(0.5).convert(Space::Rgb).in_gamut);
    }

    #[test]
    fn an_srgb_byte_triple_round_trips() {
        for rgb in [[0, 0, 0], [255, 255, 255], [92, 92, 70], [1, 128, 254]] {
            assert_eq!(Ink::from_srgb(rgb).srgb(), Some(rgb));
        }
        assert_eq!(Ink::Gray(0.5).srgb(), None);
    }

    #[test]
    fn a_stored_colour_keeps_its_space_through_the_picker() {
        use pdfcer_forms::annot_author::Color;
        for c in [
            Color::Gray(0.25),
            Color::Rgb(1.0, 0.5, 0.0),
            Color::Cmyk(0.0, 0.25, 0.5, 1.0),
        ] {
            assert_eq!(Color::from(Ink::from(c)), c);
        }
    }
}
