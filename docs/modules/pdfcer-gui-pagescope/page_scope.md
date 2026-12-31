# `page_scope` — which pages a run covers

One group, drawn by the scan windows, the prepress windows and Redact outside
the region, so they all answer "which pages" with the
same four choices and the same range parser.

## The choices

| Scope | Pages |
|---|---|
| All pages (default) | every page |
| This page | the page shown when the window opened |
| Selected pages (n) | the thumbnail rail's selection at open; offered only when it is not empty (R9) |
| Pages: | a typed range, parsed by `pdfcer_gui_pagescope::pageselection::parse_page_range` — the print dialog's too, so every range field in the program accepts the same text |

`PageScope::pages(count)` resolves the answer to zero-based ascending
indices, or `None` when it names no page. The caller greys its run button on
`None`: the operator is mid-way through typing a range, which is R9's
*temporarily* unavailable case.

## Captured at open

The current page and the rail's selection are both read once, when the
window opens. The operator can page the document or work the rail while the
window is up; a run that read either live would act on a set he had stopped
thinking about, and the label would change under him as he read it. A picked
page deleted since is dropped by `Scope::pages`, never handed on as an index
past the end.

## Typing is the choice

Focusing or editing the range field selects the range radio; nobody types a
range and expects the run to ignore it.

## Trace and regions

- The group's rect under the caller's region name, and each radio's under
  `<region>.all`, `<region>.current`, `<region>.picked`.
- `<tag> pages= first= last=` on every change of the resolved list — not per
  frame; a line per frame is a haystack.

Recognise text passes `ocr-scope` for both; Remove OCR text passes
`remove-ocr.scope` and `remove-ocr-scope`.

## Wording notes (`text`)

### `fn scope_all`

First in the list **and** pre-selected, which are two decisions and both
deliberate. First because the surveyed tools put it first; pre-selected
because recognising a scan means recognising the scan, not one sheet of it.
The old behaviour is the second option and one click away.

### `fn scope_current`

It names the number rather than saying *"the current page"* because the
operator can page the document while this window is up, and by the time
they read the label "current" may no longer mean what the run will do. The
number cannot drift.

### `fn scope_picked`

The operator: *"I should have options to do the whole document, or the
pages I have selected in the thumbnails."*

`count` is how many are picked, so the label states the operand rather than
naming a place the operator then has to go and count. *"Selected pages"*
alone would be a promise whose size is invisible from the dialog — and this
is a run that can take minutes, so the number is the part that decides
whether he presses the button.

#### Why it is drawn only when something is picked

R9. With an empty rail selection this option has no operand at all, and a
greyed radio saying *"Selected pages (0)"* would be a control explaining
its own uselessness in a window that already has three working answers. The
remedy is not on this surface — it is *go and pick some pages* — so there
is nothing a hover could usefully say either.

The plural is written out for the same reason every count in this crate is:
*"1 pages"* costs credibility on a surface whose whole job is being
believed.

### `fn scope_range_hint`

Shows the syntax by example rather than describing it, because the syntax
is `pdfcer_gui_pagescope::pageselection::parse_page_range`'s and an example is both shorter
and harder to get subtly wrong than a description of it.
