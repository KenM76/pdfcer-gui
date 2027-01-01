# `pdfcer_gui_textprops::spacing`

One line-spacing control, drawn in three places: the Format tab
(`pdfcer_gui_bands::spacingband`), the text Properties (`rows`) and the text
pen (`pdfcer_gui_panels::properties::penlines`).

- Closed, it shows the preset and its distance, or the distance alone when no
  preset matches, or that the paragraphs differ.
- Open, it lists the presets and an exact distance in points. The exact value
  is taken on Enter or the end of a drag; closing the popup discards it.
- A choice over paragraphs is parked in egui memory and run as
  `format.line_spacing`, so the ribbon, Properties and the command share one
  route, one enablement and one undo step.

`rows` adds the paragraph's width, in points like the size and spacing beside
it. A typed width sends `TextAction::Reflow { page, block, width }`, which is
what the grip on the page sends. It is for one paragraph at a time: with
several, the field is greyed and says so.

Trace: `text-width-typed page= block= width=` when a width is sent.
