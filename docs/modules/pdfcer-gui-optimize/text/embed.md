# `text::embed` — optimize's share of the wording

Source: `crates/pdfcer-gui-optimize/src/text/embed.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/embed.md`.

## Item notes

### `fn embed_row`

It names the **source**, not just the face. Two files on a machine can
advertise one name and produce visibly different letters, and an operator
embedding into a drawing they will send out is entitled to know which one is
going in.

Three rungs, three sentences, and the collapse to two would be the
defect. `FontMatch`'s own doc calls them *"three materially different acts:
honouring a name the file already spells, applying a well-known family
equivalence, or falling back to a face pdfcer ships"* — and the third is the
one an operator would most want to know about and least expect, because
nothing they configured produced it.

### `fn own_fonts_offer`

**The offer: which fonts pdfcer could stand in for, by name.**

# A LIST, NEVER A COUNT

*"3 fonts would be substituted"* is a number an operator cannot act on.
*"Helvetica, Helvetica-Bold, Times-Roman"* is a sentence he can read and
answer — *"those are the title block, so no"*, or *"those are notes nobody
reads, so yes"*. The whole reason this control is safe to offer is that the
consequence is stated **before** the press, and a count does not state it.

The document's own spelling, subset tag and all, because that is the
string he saw in the Fonts panel and in whatever told him a font was
missing. Translating it to a tidier family name here would make the window
and the panel disagree about what the document contains.

### `fn own_fonts_consequence`

Both sentences are consequences he cannot see by looking at the drawing,
which is exactly the class rule 4 says an inference owes a report for.

1. **The letters change on somebody else's screen.** It is his drawing and
   his client's monitor, and a stand-in is a different face however good the
   metrics match — the page does not reflow, and every letterform differs.
2. **It is a licence he takes on, not just a look he accepts.** pdfcer's
   fourteen substitutes are BSD-3-Clause (`THIRD_PARTY_LICENSES.md`,
   *"Bundled Foxit substitute faces"*), and embedding one puts it inside a
   file he then sends out, carrying that licence's attribution condition
   with it. `pdfcer`'s own command line states this as the reason its
   equivalent switch is off by default: *"That is your decision to make, so
   pdfcer does not make it for you."*

⇒ The second is why this is a decision rather than a default. Written in
plain words, because "BSD-3-Clause attribution condition" is not a sentence
that helps anybody decide anything.

### `fn own_fonts_checkbox`

Phrased as what it does, not as what it is. *"Use pdfcer's own copies"*
answers *"what will happen if I tick this"*; a label like *"Bundled fonts"*
names an implementation detail and makes the operator work out the rest.

*"where none of yours match"* is in the label rather than only in the
prose above, because that clause is what makes the control safe: it is the
**last** rung, so ticking it can never displace a real font he owns. A label
without it reads as *"use substitutes instead of my fonts"*, which is not
what it does and is a reason to refuse it.

### `fn size_ceiling`

A **ceiling**, said as one. `bytes_added_uncompressed` is explicit that
the writer deflates every program stream and a face typically halves, so
this number is always larger than what lands on disk. Reporting it as a
prediction would make pdfcer wrong on every single embed; reporting it as a
bound makes it right on all of them, and it errs in the direction an
operator can absorb.

### `fn still_missing_partly_unexplained`

Gated on `unexplained_missing`, and the engine's own docs demand exactly
this gate: under a named selection a font nobody asked about is neither a
target nor a refusal, so *"each one is listed below"* becomes a claim the
window cannot keep and an operator is sent looking for reasons that were
never printed. It is zero under `AllMissing` by construction — which is the
only selection this window sends today, and precisely why the wrong wording
would never have been caught here.

### `fn nothing_to_embed`

It points at the **evidence already on screen** rather than naming a
cause. The window is open precisely because there is a list, every row of
that list carries its own reason, and those reasons differ — one font needs
a folder, another is a Type 3 that never can be. A single hover sentence
that picked one of them would be wrong about the others; one that pointed
at the list is right about all of them and is two inches from the answer.
