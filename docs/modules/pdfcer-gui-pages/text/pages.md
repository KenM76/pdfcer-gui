# `text::pages` — pages's share of the wording

Source: `crates/pdfcer-gui-pages/src/text/pages.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/pages.md`.

## Item notes

### `fn pages_selected`

**This number is the operand list the ribbon's Pages tab already
promises.** Every one of those commands' tooltips says *"the selected
pages"* — `pages.delete` is *"Remove the selected pages from this
document"* — so the count here is not decoration, it is the answer to
*"selected where?"* that the tooltips leave open. Wording it as a plain
count rather than as an instruction keeps it a statement of fact.

### `fn pages_none`

Rare and not impossible: a damaged `/Pages` node can flatten to an empty
vector while the file still opens. Saying so beats an empty grid, which
reads as a panel that failed rather than as a document that is empty.

### `fn page_tile_tooltip`

The page size is in **millimetres**, from the page's own extent in points
— because the operator this panel is for is looking at a drawing sheet
set, and "A1" or "841 × 594" is how they identify a sheet. It is also the
one useful fact a tile can carry before its picture exists, which is why
the tooltip is worth having on an undrawn tile at all.

The gestures are named because none of them is discoverable: nothing on
screen says that Ctrl adds to the selection.
Takes **points**, not millimetres, and rounds here.

The caller has the sheet's extent in PDF user-space units and nothing else;
asking it to convert was how this surface came to disagree with the print
dialogue about a 210.5 mm sheet. `units::whole_mm_from_points` rounds half
away from zero, the same rule every other length in this program now uses,
and the result is printed with `{}` rather than `{:.0}` — `{:.0}` rounds
half to EVEN and is what produced the disagreement.

### `fn thumbnail_previews_off`

Distinct from [`thumbnail_not_drawn_yet`] on purpose. "Not drawn yet"
promises a picture is coming; with previews off, none is, and an operator
waiting for one that will never arrive has been misled by a word.

### `fn thumbnail_abandoned`

Reachable when the document is edited, or the panel closed, while a page
is being drawn. Not a failure — nothing is wrong with the page — so it
must not read like one.

### `fn thumbnail_failed`

Names the *page* as the subject, because that is what is true: the panel
works, and this one page did not draw. The canvas will say the same thing
at more length if the operator navigates to it, which is the right place
for the detail.

### `fn previews_tooltip`

**The number in this sentence is measured, not estimated.**
`BENCHMARK.md` records a real CAD drawing whose content stream costs
~0.74 s to interpret *at any scale* — a one-by-one-**point** region of it
costs 691 ms — so a thumbnail of such a page is not cheap merely because
it is small. That is the single most surprising fact about this panel and
it belongs where the operator meets it.

### `fn previews_budget_suffix`

Seconds rather than milliseconds because the operator is choosing how long
they are prepared to wait for one picture, and nobody has ever had an
opinion about that in milliseconds. The leading space is the gap between
the number and its unit; `egui` concatenates the two without one.

### `fn previews_budget_prefix`

A bare `2.0 s` beside a checkbox is a number with no verb — the operator
has to hover to learn whether it is a limit, a delay, or an interval.
`≤ 2.0 s` reads as a bound at a glance, in three characters, which is what
a 260 pt panel can afford. The tooltip carries the sentence.

### `fn previews_budget_tooltip`

The operator cannot pick a per-page time limit without knowing what a page
costs, and pdfcer is the only party that has measured it. Quoting the two
ends of the measured range — an ordinary drawing-office sheet against the
densest CAD page in the benchmark set — turns "type a number" into a
choice between two outcomes the operator recognises.

⚠ Both numbers are measured, not estimated: `thumbnails.rs`'s
`PAGE_BUDGET_DEFAULT` carries the table they come from.

It also states the consequence of the limit being hit, because that is the
part an operator would otherwise have to infer from a tile going blank:
**that page alone** is skipped. The rule this replaced skipped the rest of
the document too.

### `fn previews_budget_never`

# Why the box shows a word and not the number

Because `0` and *no limit* are opposite readings of the same glyph, and
the wrong one is the intuitive one. A box reading `≤ 0.0 s` beside a
grid of blank tiles says *give up immediately*, which is what O187
predicted the operator would otherwise be left to discover — and the
operator who typed `0` on purpose would have no confirmation that pdfcer
understood them. One word removes both readings.

It is deliberately the whole contents of the box, prefix and suffix
included: `≤ never s` is not English, and a control that keeps its units
while its value stops being a quantity reads as a formatting accident.

⚠ It is also what `crate::panels::pages::previews::parse_budget` must
accept back, because a
`DragValue` re-parses what it displayed the moment the operator clicks
into it. A word shown and not accepted is a control that empties itself
on a click.

### `fn previews_skipped_note`

Named parts: the page, the limit, and the control that changes the limit.
A message that said only "a page was skipped" would leave the operator
hunting for a cause pdfcer already knows.

⚠ **It states the limit, not the cost**, and the difference is not
pedantry. pdfcer abandoned the render, so it does not know what the page
would have cost; printing a number as though it did would be inventing
evidence. *"more than 2.0 s"* is the whole of what was measured.

Printed in **seconds to one decimal** because the number's job is to be
compared against the box beside the checkbox, which is also in seconds. A
disclosure quoting a different unit from the control it points at makes
the operator do arithmetic before they can act on it.

### `fn deleted_dangling_bookmarks`

Singular and plural spelled out rather than assembled with `(s)`, exactly
as [`pages_count`] does and for the same reason: one broken bookmark is a
perfectly ordinary outcome of deleting one page, and `1 bookmark(s)` reads
as a form field rather than as a sentence.

### `fn deleted_dangling_links`

"on the pages that remain" is load-bearing: links that left with their own
page are deliberately not counted by the engine, because reporting them
would inflate the number with references that no longer exist to be broken.
The sentence says which set it is talking about so the number can be
trusted.

### `fn deleted_dangling_destinations`

Named destinations are reached from *outside* this document as well as from
within it — another PDF's link, a URL fragment, a script — which is why they
are disclosed separately from bookmarks rather than added to that count.

### `fn deleted_page_labels_stale`

A sentence rather than a count, because the underlying fact is a boolean:
the tree is one object and the operator's question is *"are my page numbers
wrong now?"*.

It says pdfcer left them **deliberately**, because the alternative reading —
that pdfcer failed to update them — invites the operator to report a bug
against behaviour that matches Acrobat's and was chosen. Acrobat leaves them
stale and silent; this is the "and says so" half.

### `fn deleted_separations_repaired`

The one class of broken reference the engine **repairs** rather than
reporting, and it is still disclosed for exactly that reason: something in
the file changed that the operator did not ask for. `DeleteOutcome`'s own
docs draw the line — a bookmark's target is a question about *authorial
intent* that pdfcer must not guess at, while a separation dictionary's
`/Pages` array is a *structural* fact pdfcer knows the answer to.

### `fn insert_failed`

`detail` is `pdfcer-core`'s own error `Display`, passed through for the same
reason [`crate::text::canvas_render_failed`] passes one through: those
errors are specific, and replacing one with *"could not open the file"*
discards the half that says whether it was encrypted, truncated or not a
PDF at all.

**Says nothing was inserted.** A failure part-way through a multi-page
insert would otherwise leave the operator wondering whether some of it
landed; the verb is one command and either records it or does not.

### `fn insert_empty`

A separate sentence from [`insert_failed`] because it is not a failure: the
file opened, it is a valid PDF, and it is empty. Collapsing the two would
send an operator looking for corruption in a file that has none.

### `fn insert_source`

The **count is the point**. An operator about to insert a document they
picked from a folder has no other way to know whether it is the four-page
revision or the forty-page one, and finding out afterwards means an undo.

### `fn insert_range_hint`

It states the two behaviours that surprise people, because both are useful
here rather than merely tolerated: a range is a **sequence**, so `3,1-2`
inserts page 3 first, and it is not de-duplicated, so `1,1` inserts a page
twice. An operator who wants either has no other way to ask for it in one
gesture.

### `fn insert_range_unparsable`

One sentence for every way it can fail — a number past the end, a backwards
range, a typo — because the remedy is the same for all of them and the
source's own page count is already on screen two lines above.

### `fn insert_commit`

The count is on the control rather than beside it, for the reason the print
dialog's commit button carries its clip count: it is on the thing the
operator's hand is already on, where it cannot be looked past.
