# `textstyle::paragraphs`

The verb behind `TextAction::Paragraphs { page, blocks, change }`. `change` is
an alignment, passed to `textstyle::align`, or a `LineSpacing`.

## Contract

- The distance asked of a paragraph is `LineSpacing::points(size)`, where
  `size` is the largest type size in that paragraph. Single is 1.2 times it.
  A multiple chosen over paragraphs of different sizes therefore gives each its
  own distance; an exact value gives all of them the same.
- Alignment and width are not in the request, so the engine keeps what it
  detects.
- Paragraphs are done last first: a reflow can renumber those after it, never
  those before.
- One press is one undo step, folded when more than one paragraph was written.
- A refusal is said in the status bar. Paragraphs already done stay done.
- A change of the line count is disclosed: reflow always refills the lines.

## Trace

`text-spacing-applied page= spacing= leading= blocks=done/asked lines=before->after`.
`spacing` is `LineSpacing::token`: `x1.5` for a multiple, `20pt` for an exact
distance. `leading` is the distance asked of the topmost paragraph done.
