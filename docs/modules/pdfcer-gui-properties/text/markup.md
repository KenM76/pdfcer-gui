# `text::markup` — pdfcer-gui-properties's part

Source: `crates/pdfcer-gui-properties/src/text/markup.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/markup.md`.

## Item notes

### `fn opacity_suffix`

A percent sign, because opacity is the one property in this group an
operator already thinks about as a percentage — every other program that
offers it says 40%, not 0.4. The value written into `/CA` is the fraction;
the conversion happens at the control and nowhere else.
