# `a_dimensions_override_box_takes_lines_and_symbols`

**Asks:** O471, O472, O473 — the override box shows `<DIM>`, holds several
lines, and has a clickable symbol library.

**Drives:** on `dimension-scaled.pdf`, a click on the ce dimension's line
selects it. In the Properties panel the override box
(`properties.dimension.label`) is pressed, Home moves to the line start and
`2X` is typed. The diameter button (`properties.dimension.symbol.2300`) is
pressed. Then End, Enter, `THRU` and Tab.

**Passes when** the palette press traces
`dimension-label-requested source=palette text=2X⌀<DIM>`, the Tab traces
`source=box text=2X⌀<DIM>\nTHRU`, and the engine answers
`dimension-label-applied changed=true lines=2`.

**Why the first text proves the default.** `2X` typed at the start of an empty
box followed by the symbol gives `2X⌀`; only a box that started at `<DIM>`
gives `2X⌀<DIM>`. The symbol landing between them proves it went to the caret,
not the end.

**Not measured:** pixels. The caption's two lines are the engine's layout and
are covered by its own tests; this check measures what the box sends.
