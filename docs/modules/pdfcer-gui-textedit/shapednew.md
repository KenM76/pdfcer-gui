# `pdfcer-gui-textedit/shapednew`

The engine's `edit_text_preview` needs text that exists. For text not placed
yet, `shape` runs the commit's own request (`actions::addtext::request`) against
a blank document in memory, reads the glyphs back and hands them to the same
outline loader and painter as an edit in place.

## Why the real request

Every pen setting reaches the page through that one request. A preview that
laid text out itself would have to repeat the engine's face widths, wrapping,
alignment and spacing, and would drift from it.

## Contract

- A dragged box (`Anchor::Box`) and a click (`Anchor::Origin`) are covered. A
  comment's text is not page text and keeps the shell-font box.
- The crop box passed is the real page's, because a multi-line click is boxed
  to the sheet's edge. The scratch sheet's own size limits nothing.
- Blank lines and the carets on them come from `preview_wrap`, which the engine
  runs through the same layout as the commit. The `x` of a caret comes from the
  glyphs, since `preview_wrap` does not report a justified line's slack.
- `Shaped::fresh` carries the pen's opacity and says there is no older text
  beneath: no paper cover is drawn.
- A pen set to invisible text is laid out as visible text and drawn as the
  recognised-text layer, as an existing invisible run is.
- The pen is part of the cache key, so a setting changed while typing shows at
  once.

The scratch document is built once per change of text or pen, not per frame.
