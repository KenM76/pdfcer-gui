# `text::pages` — pages's share of the wording

Source: `crates/pdfcer-gui-pagedialogs/src/text/pages.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/pages.md`.

## Item notes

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
