# `embed` — the confirmation before font programs go into a document

The window behind **Embed fonts…**. It is a report plus one control, and it
marks nothing on the canvas (rule 4): the pre-commit report is this window,
and what the embed did lands in the disclosure line through
`pdfcer_gui_docprops::fontverbs`. The source is three files: `embed.rs` (the window),
`embed_plan.rs` (`Planned`, `Donors`, the rung mapping) and `embed_report.rs`
(the rows).

The one control is **use pdfcer's own copy of a standard-14 face where none of
your fonts answers** (`REGION_USE_OWN_FONTS`). It is off when the window
opens, it is drawn only when it would change something, and the fonts it would
stand in for are named beside it before it is ticked.

## Why the switch is off by default

1. **The letters change.** Embedding a stand-in changes how the document
   looks on the screen of whoever it is sent to. That is disclosed per row
   either way (`text::embed::embed_row`'s `Bundled` arm).
2. **It is a licence the operator takes on.** pdfcer's fourteen substitute
   faces are BSD-3-Clause (`THIRD_PARTY_LICENSES.md`, *"Bundled Foxit
   substitute faces"*), and embedding one puts it inside a file the operator
   distributes, with its attribution condition. The CLI's
   `EmbedFont::use_bundled_fonts` (`--use-bundled-fonts`) is off by default
   for the same reason: *"That is your decision to make, so pdfcer does not
   make it for you."*

The rung order is unchanged by the switch: pdfcer's own faces are consulted
last, after an exact name match and a standard-14 family equivalence, so a
machine with fonts configured reaches a real face first. Every substituted
row says *none of your fonts matched, so pdfcer used … It is a stand-in, not
the font the document asks for.*

## The preview is the commit's computation

`EditSession::embed_preview(&request)` is `&self` and side-effect-free, and
`embed_fonts` calls it internally before mutating: the engine's words are
*"the same value is returned by the preview query and by the committing
call, produced by the same function, so a front end cannot show one thing
and do another."*

## The plan is computed once, when the window opens

Building it scans every configured font folder, reading and parsing every
font file (3,359 face names on an ordinary Windows font directory), then reads
each matched donor's bytes. The document and the folder list cannot change
while the window is open.

## Item notes

### `const FOOTER_RESERVE_PTS`

The buttons, plus the checkbox and its two sentences when drawn. A constant
rather than a measurement: a scroll area sized from what is laid out under it
feeds a measurement into a size, the caption re-wraps on a narrow window, and
the body settles over several frames. Reserving for the taller case costs some
unused height.

### `struct Planned` (`embed_plan.rs`)

One planned embed: the engine's `EmbedPlan`, the `EmbedRequest` it came from
and `shown`, the blocked rows worth drawing. There are two of these because a
rebuilt plan could resolve a different donor (a file dropped into a folder
while the window was open), so the operator would tick one thing and commit
another; the request is carried, never rebuilt. `shown` omits rows the
engine reports blocked only because the font is already embedded; it keeps
`ProgramDeclaredButUnreadable`, which is a finding about the document.

### `fn active`

The one accessor that picks the plan, so the list the operator reads and the
request the commit sends are chosen by one piece of code. `with_own_fonts` is
`None` when the switch would change nothing, and that is what decides whether
the checkbox is drawn: a control that cannot change the outcome is not drawn
(R9).

### `fn rung` (`embed_plan.rs`)

The return leg of the conversion between the engine's `FontMatch` and the
shell's `Match`, which two crates cannot name in each other. Exhaustive rather
than wildcard-defaulted: `FontMatch` is `#[non_exhaustive]`, and a new rung
must fail to compile here.

### `fn chosen`

A free generic function holding the selection: `with_own` being `None` wins
over `use_own` being `true`, and the fallback is the operator's own fonts, so a
wiring mistake can never commit the substitutes. It is generic because an
`EmbedPlan` can only be built by the engine from an open document; the two
tests below assert the function the dialog calls, over strings.

### `fn the_switch_is_off_by_default_and_it_is_the_switch_that_decides`

Both positions are asserted in one test, so a build that ignores the switch
cannot pass the off-by-default half alone.

### `fn with_nothing_to_offer_the_switch_falls_back_to_the_operators_own_fonts`

The unreachable combination is asserted rather than left to a comment.

### `fn open`

`None` for a document with no missing fonts: a window to say there is nothing
to do is a modal to dismiss. The disclosure line says it instead.
