# `ink` — a document colour in the device space the file stores it in

`Ink` is the value the markup pen, the document readers and the colour picker
(`pdfcer_gui_colourpick`) share. It is in base because the pen holds one and
draws no picker.

## Decisions

- **Each component stays in `0.0..=1.0`, exactly as the file stores it.**
  Narrowing CMYK to RGB would make the first edit a silent change of colour
  space.
- **A conversion keeps the colour pdfcer draws.**
  - Into CMYK by `pdfcer_color::color::srgb_to_cmyk`, the inverse of the
    renderer's CMYK table; out of CMYK by `cmyk_to_srgb`; grey takes the
    §10.4.2 luminance of the drawn RGB.
  - §10.4.2's plain formulas are not used: they invert the naive forward
    formula, not the calibrated one pdfcer renders with, so a switch visibly
    darkened the colour.
  - A colour CMYK cannot draw (`CmykFit::in_gamut` false) becomes the nearest
    it can, and `Converted::in_gamut` says so.
- **`Ink::screen` is drawn from `annot_author::Color::to_device_rgb`**, the
  conversion the renderer uses, so a swatch matches the page.
