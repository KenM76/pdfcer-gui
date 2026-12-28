//! # `fieldlook` — how a form field looks, as plain data
//!
//! The settings every field kind shares and the Forms ▸ Style band edits.

use pdfcer_annot::style::BorderStyle;
use pdfcer_fonts::{fontdata::Std14, vartext::TextColor};
use pdfcer_forms::forms::MkColor;

/// **How the next field looks**: the three settings every kind shares and the
/// Forms ▸ Style band edits. Applying one over a draft is the band's whole
/// effect, so the dialog opens on what the band shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldLook {
    /// The border width, points..
    pub border_width: f64,
    /// The border style..
    pub border_style: BorderStyle,
    /// The fill..
    pub background: Option<MkColor>,
    /// The outline colour..
    pub border_color: Option<MkColor>,
    /// The text look..
    pub text: TextLook,
}

impl FieldLook {
    /// The look a new field opens with. `boxed` fields (text and choice) get a
    /// black outline: with no `/BC` an empty one draws no box and is invisible
    /// in a reader that does not highlight fields (O262). No background, so a
    /// push button keeps its plate.
    #[must_use]
    pub const fn fresh(boxed: bool) -> Self {
        Self {
            border_width: 1.0,
            border_style: BorderStyle::Solid,
            background: None,
            border_color: if boxed {
                Some(MkColor::Gray(0.0))
            } else {
                None
            },
            text: TextLook::ENGINE,
        }
    }
}

/// **The text a text or choice field's value is drawn in** — its `/DA`
/// (§12.7.3.3). Only the fourteen built-in faces: a new field has no `/DR`
/// font of its own to name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextLook {
    /// The face.
    pub font: Std14,
    /// Points; `0.0` is Table 224's auto-size.
    pub size: f64,
    /// The ink the glyphs are filled with.
    pub colour: TextColor,
}

impl TextLook {
    /// What the engine writes for a new field on its own: black Helvetica,
    /// auto-sized. A draft carrying this needs no second verb at placement.
    pub const ENGINE: Self = Self {
        font: Std14::Helvetica,
        size: 0.0,
        colour: TextColor::Gray(0.0),
    };

    /// The look a field's `/DA` states, or `None` when it names a face that is
    /// not one of the fourteen or does not parse. A `/DA` that sets no colour
    /// draws in black (§12.7.3.3).
    #[must_use]
    pub fn from_da(da: &[u8]) -> Option<Self> {
        let parsed = pdfcer_fonts::vartext::parse_default_appearance(da).ok()?;
        Some(Self {
            font: builtin_face(&parsed.font_name)?,
            size: parsed.font_size,
            colour: parsed.color.unwrap_or(TextColor::Gray(0.0)),
        })
    }
}

/// The built-in face a `/DA` resource key names: a `BaseFont` spelling, or one
/// of the short keys Acrobat and pdfcer write into `/DR` (`Helv`, `TiRo`, …).
#[must_use]
pub fn builtin_face(key: &[u8]) -> Option<Std14> {
    let name = std::str::from_utf8(key).ok()?;
    if let Some(font) = pdfcer_fonts::fontdata::std14_by_base_font(name) {
        return Some(font);
    }
    // ui-text-exempt: /DA resource keys read out of a file, never displayed
    match name {
        "Helv" => Some(Std14::Helvetica),
        "HeBo" => Some(Std14::HelveticaBold),
        "TiRo" => Some(Std14::TimesRoman),
        "Cour" => Some(Std14::Courier),
        "Symb" => Some(Std14::Symbol),
        "ZaDb" => Some(Std14::ZapfDingbats),
        _ => None,
    }
}

/// The five border styles the engine authors, in the order offered.
pub const STYLES: [BorderStyle; 5] = [
    BorderStyle::Solid,
    BorderStyle::Dashed,
    BorderStyle::Beveled,
    BorderStyle::Inset,
    BorderStyle::Underline,
];
