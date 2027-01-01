# `pdfcer-gui-foundation/linespacing`

## What "single" means

Single spacing is 1.2 times the font size. That is the engine's own default:
`pdfcer_text_edit`'s boxed add-text layout and its reflow of a one-line
paragraph both use it. A word processor takes single from the font's own
ascent, descent and line gap. Those values are often missing or wrong in an
embedded PDF font, so a multiple taken from them would mean a different
distance in two files that look alike. The size is always known.

The size is the paragraph's largest line size, the one the engine lays a
paragraph out by.

## Why the types are here

`pdfcer-gui-base` carries them in `TextAction::Paragraphs` and in the text
pen, and the feature crates above it draw and apply them. This crate is the
one place beneath all of them.

## `LineSpacing::describing`

A PDF stores positions, not a spacing setting, so the value shown is always
measured. A measured value within half a percent of a preset is named by the
preset. Anything else is shown in points.
