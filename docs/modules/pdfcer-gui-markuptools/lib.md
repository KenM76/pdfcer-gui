# `pdfcer-gui-markuptools` — drawing a markup annotation

The gestures that draw a mark and the controls that set what the next mark
looks like. The output is an `Action`; the verbs that author and change an
annotation live in `pdfcer-gui-annots`.

| Module | Holds |
|---|---|
| `markup` | the kinds' engine specs, the `Host` the application fills, the refusals |
| `markup::{band, ink, vertex, text, highlight}` | one gesture family each |
| `markup::route` | which family one drag reaches |
| `markupswatch` | the Markup ▸ Style group |
| `toolhighlight` | the highlighter's Tool Options block |
| `nodeplan` | the engine edit one node-drag frame asks for |

## Edges

This crate and `pdfcer-gui-annots` do not use each other. What they share is
below both: the pen, palette and line style in `pdfcer-gui-base`; `MarkupKind`,
`Geometry`, `TextMarkKind` and `HighlightShape` in `pdfcer-gui-prefs`; the
cloud intensity in `pdfcer-gui-properties`. None is re-exported here.

The armed tool, an IME composition and the page's text sweep are asked through
`markup::Host`, which the canvas supplies as `canvas::markup::HOST`.
