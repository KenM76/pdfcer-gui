# `line_spacing`: three checks

All three run on a copy of `fixtures/paragraph.pdf` (six lines of Helvetica
12 pt from (72, 700), 16 pt apart), off the desktop, through the scripted
pointer. Each ends with Ctrl+S and reads the `Tm` origins of the last content
stream in the saved file, so a trace alone cannot pass them.

| Check | Drives | Asserts |
|---|---|---|
| `the_ribbon_spaces_the_paragraph_at_the_caret` | a caret in the third line, Format tab, Line spacing, 1.5 | `text-spacing-applied spacing=x1.5 blocks=1/1 lines=6->6`; the 6 saved lines each have the words and the left edge they had, 21.6 pt apart |
| `properties_takes_an_exact_spacing_and_a_width` | a caret, the Properties chooser's exact field typed 20, then the width field typed 180 | `spacing=20pt lines=6->6`, then a `text-width-typed` line, which does re-wrap; at least 7 saved baselines, 20 pt apart |
| `new_text_takes_the_pens_alignment_and_spacing` | Add text armed, the pen's Right and Double, a dragged box, words that wrap | `text-pen align=right spacing=x2`, `text-edit-shaped shaped=1 tier=New`; 3 or more saved lines, 2.4 x the pen's size apart, that do not share a left edge |

21.6 is 1.5 x 1.2 x 12: single spacing is 1.2 times the font size
(`pdfcer_gui_foundation::linespacing`).

## What makes them fail

- Ribbon: dropping `LINE_SPACING` from
  `pdfcer_gui_formatverbs::textformat::handles`, or `LineBreaks::Keep` from
  `textstyle::paragraphs`, which re-wraps the fixture's ragged lines into fewer.
- Properties: dropping `.with_leading` from `textstyle::paragraphs`, or
  the width from `TextAction::Reflow`.
- New text: dropping `.with_alignment` or `.with_leading` from
  `pdfcer_gui_textedit::actions::addtext::request`.
