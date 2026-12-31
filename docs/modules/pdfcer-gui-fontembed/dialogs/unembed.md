# `unembed` — the confirmation before font programs come OUT of a document

The window behind **Unembed fonts…** (`UnembedDialog`, opened by `open_for`).
Three of unembedding's consequences are invisible on the canvas: a broken
PDF/A claim, an invalidated signature and a renamed font. The window is the
disclosure surface for them (`text::unembed::pdfa_line`, `remove_row`,
`removed_disclosure`).

## The fourth consequence: this shell cannot deliver the bytes

`UnembedPlan::bytes_reclaimable` is the number an operator opens this window
for, and the engine warns that an incremental save reclaims none of it: the
update section is appended, so the freed objects' bytes stay in the prior
revision. `app::save` writes incrementally (`to_incremental_bytes`), so the
window states the number and states that Save will not deliver it
(`text::unembed::size_note`).

## Rule 4

Nothing here marks the canvas. Every disclosure is a sentence in the window or
the status line, and the document renders identically before and after except
for the letterforms.
