//! # `text::panels::formfield` — form-field wording the Properties section, the
//! create dialog and the Form tab share.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/panels/formfield.md`.

/// `/MK` `/BG` — the widget's background colour.
#[must_use]
pub const fn label_background() -> &'static str {
    "Background"
}

/// `/MK` `/BC`.
#[must_use]
pub const fn label_border_colour() -> &'static str {
    "Border and mark"
}

/// The popup entry that writes Table 189's empty array into `/BG`.
#[must_use]
pub const fn background_no_colour_entry() -> &'static str {
    "No background"
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn background_no_colour_unavailable() -> &'static str {
    "This box already states that it has no background."
}

/// The popup entry that takes `/BG` out of the file altogether.
#[must_use]
pub const fn background_remove_entry() -> &'static str {
    "Back to the usual background"
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn background_remove_unavailable() -> &'static str {
    "This box already says nothing about its background."
}

/// The popup entry that takes `/BC` out of the file altogether.
#[must_use]
pub const fn border_colour_remove_entry() -> &'static str {
    "Back to a black outline"
}

/// Why that entry is greyed. R9: greying is for a **temporarily** unavailable
/// capability and is always explained on hover.
#[must_use]
pub const fn border_colour_remove_unavailable() -> &'static str {
    "This box already says nothing about its outline colour, so it is drawn black."
}

/// The popup note over a `/BG` the file is silent about.
#[must_use]
pub const fn background_unstated_note() -> &'static str {
    "This file says nothing about a background colour, so the box is painted the way its kind is \
     normally painted — nothing behind a text field, the grey plate on a push button."
}

/// The popup note over a `/BG` that states the empty array.
#[must_use]
pub const fn background_no_colour_note() -> &'static str {
    "This box states that it has no background, so nothing is painted behind it — not even a push \
     button's plate. Picking a colour below replaces that."
}

/// One border style, in the operator's words.
#[must_use]
pub fn border_style_label(style: pdfcer_annot::style::BorderStyle) -> &'static str {
    use pdfcer_annot::style::BorderStyle;
    match style {
        BorderStyle::Solid => "Solid",
        BorderStyle::Dashed => "Dashed",
        BorderStyle::Beveled => "Raised edge",
        BorderStyle::Inset => "Sunken edge",
        BorderStyle::Underline => "Underline only",
        // NO catch-all arm, and that is deliberate rather than an oversight
        // the compiler let through. `BorderStyle` is **not**
        // `#[non_exhaustive]`, so exhaustiveness here means a sixth style added
        // to `pdfcer-core` fails to build in this file — which is exactly where
        // the decision belongs. A `_ => "Another style"` would compile for ever
        // and put a word in the operator's mouth about a style nobody had
        // looked at.
        //
        // A malformed `/S` cannot reach here: the engine degrades an
        // unrecognised name to Solid on the way in, per Table 166's own
        // default.
    }
}

/// The face chooser's label.
#[must_use]
pub const fn label_text_font() -> &'static str {
    "Font"
}

/// How a size of zero is written on the face of the spinner.
#[must_use]
pub const fn text_size_auto() -> &'static str {
    "Auto"
}

/// The operator-facing name of one of the fourteen built-in faces.
#[must_use]
pub const fn text_font_name(font: pdfcer_fonts::fontdata::Std14) -> &'static str {
    use pdfcer_fonts::fontdata::Std14 as F;
    match font {
        F::Helvetica => "Helvetica",
        F::HelveticaBold => "Helvetica Bold",
        F::HelveticaOblique => "Helvetica Italic",
        F::HelveticaBoldOblique => "Helvetica Bold Italic",
        F::TimesRoman => "Times",
        F::TimesBold => "Times Bold",
        F::TimesItalic => "Times Italic",
        F::TimesBoldItalic => "Times Bold Italic",
        F::Courier => "Courier",
        F::CourierBold => "Courier Bold",
        F::CourierOblique => "Courier Italic",
        F::CourierBoldOblique => "Courier Bold Italic",
        F::Symbol => "Symbol",
        F::ZapfDingbats => "Zapf Dingbats",
    }
}
