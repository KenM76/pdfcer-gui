# `text::stamps` — docprops's share of the wording

Source: `crates/pdfcer-gui-docprops/src/text/stamps.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/stamps.md`.

## Item notes

### `fn properties_heading`

Appears **only** when the open document actually is a collection, which is
the name-tree test rather than the title test. An ordinary PDF shows
nothing here at all.

### `fn properties_no_category`

Not "Unknown". The category is genuinely **absent** from the file, which
is a fact about the file, and Acrobat would list this set without a
heading. Saying so is more useful than saying pdfcer does not know.

### `fn properties_dynamic_note`

Written so it reads as a **fact about the file**, not as a pdfcer
limitation notice. He is looking at somebody else's collection; what he
needs to know is what those entries do, not what pdfcer declines to author.

### `fn properties_stamp`

Shows the display name, falling back to the identifier when the stored
string had no `=` at all. That fallback is the engine's reading of a
malformed entry reported rather than repaired, and showing the identifier
is the only true thing available.

### `fn properties_stamp_page_unreadable`

Deliberately not *"names no page in this document"*. That sentence is a
statement about the stamp; this situation is a statement about the
document, and pdfcer knows nothing at all about which page this stamp
names. On the operator's own signature file the old, merged wording told
him both of his signatures pointed at nothing when both were fine.

The cause is not repeated on every row — it is the same cause for all of
them, and it is stated once by [`properties_page_tree_unreadable`].

### `fn properties_page_tree_unreadable`

# Rule 4 — disclosure, off-canvas, and not a refusal notice

The names, display titles and dynamic flags above are read from the file's
`/Names` → `/Pages` **name** tree and are entirely unaffected by whatever
is wrong with the **page** tree. So this says what pdfcer could not work
out and why, and explicitly says the list itself still stands — an operator
who reads *"the page tree could not be read"* and nothing else will
reasonably assume the twelve names above are suspect too.

`why` is the engine's own `PageTreeError` text, passed through rather than
paraphrased: a cycle in `/Kids` and a missing `/MediaBox` are different
repairs, and a shell that flattened both to *"damaged"* would cost him the
one word that says which.
