# `pdfcer_gui_textedit::paragraph`

A PDF page stores where each glyph sits. It stores no line spacing and no
paragraph width, so the controls that show them measure.

- `measure` runs the engine's block reflow as a preview, with the request the
  width grip and Align send, and reads the distance between baselines it would
  keep, the largest type size, the line count and the width.
- `current` is that answer over every paragraph a press acts on (an open edit,
  a sweep, a selected text object), memoised per selection and document
  revision. Paragraphs that differ read as mixed.
- A paragraph of one line has no spacing. It is left out when another
  paragraph of the press has one; alone, it has nothing to show and the control
  greys with that reason.

`MIN_WIDTH_PT` is the narrowest paragraph the grip or the typed field sends.
Both use the constant, so the two routes refuse the same widths.
