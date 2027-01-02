# `text::mkcolour` — what a `/MK` swatch reads when it has no colour to draw

### `fn colour_mark_unstated`

The same em dash the properties grid already uses for *no value*, and for
the reason that function's own doc comment gives: every property grid in
this class shows a dash for a field the document is silent about.

### `fn colour_mark_no_colour`

A word rather than a second dash. *The file is silent* and *the file says
there is no colour* are different facts and the whole reason `/MK`'s
colours are modelled as `Option<MkColor>` with an `MkColor::None` inside;
two controls showing the same glyph for both would throw that away on the
surface the operator actually reads.
