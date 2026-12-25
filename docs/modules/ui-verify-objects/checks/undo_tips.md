# `undo_tips` — the Undo and Redo buttons name their step

`the_undo_button_names_the_step` opens `two-lines.pdf`, draws a centre line
between its two lines with Measure ▸ Centre line (the same clicks as
`a_centre_line_is_drawn_between_two_lines`), and reads the `history-tips` line
the application writes whenever either button's hover text changes.

1. After the edit, Undo must say *Undo add ce dimension (Ctrl+Z).*
2. After Ctrl+Z, Undo must say its standing text (the log is empty) and Redo
   must say *Redo add ce dimension (Ctrl+Y or Ctrl+Shift+Z).*

The line is written from the registry the quick-access toolbar draws its
tooltip from, so it is what a hover shows; a hover screenshot is kept as an
artifact for a reader. A centre line that is never authored is a SKIP: the
centre-line check owns that failure.
