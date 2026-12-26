# `text::panels` — the Bookmarks panel's wording

Source: `crates/pdfcer-gui-bookmarks/src/text/panels/mod.rs`. The posture these strings share, and the
shared panel strings, are in `docs/modules/pdfcer-gui-base/text/panels/mod.md`.

## Item notes

### `fn the_delete_promise_and_the_delete_report_name_the_same_quantity`

This is the one piece of arithmetic in the bookmark wording and it has a
genuine off-by-one waiting in it:

* `bookmark_delete_takes_subtree` is handed the shell's **exclusive**
  count (how many are filed *under* the row), because that is what the
  panel can see and what `tree::descendants` returns;
* `bookmark_deleted` is handed the engine's **inclusive** count, because
  `EditSession::delete_outline_item` returns how many items went
  *including* the one that was clicked.

So the second must subtract one to name the same set the first named. If
it did not, an operator promised *"also removes the 11"* would be told
*"along with the 12"*, and the only conclusion available to them is that
pdfcer removed a bookmark it was not asked to.

The fixture is deliberately chosen so the right and wrong answers are
different strings — the discipline the engine's `Pass 156.0` note asks
for after its own delete test survived every sabotage: *"when you assert
that A and B differ, check your fixture can tell them apart."*

### `fn a_leaf_removal_says_nothing_about_a_subtree`

`delete_outline_item` returns `1` for a childless bookmark, and
*"along with the 0 filed under it"* is the shape of sentence that makes
a program look like it is filling in a template. The two branches must
therefore be genuinely different sentences rather than the same one with
a zero in it.

### `fn the_removal_disclosure_names_the_way_back`

`panels::bookmarks::edit`'s header carries the choice: delete is
*undoable* rather than *confirmed*, on the grounds that one press is one
engine command so `Ctrl+Z` restores the whole subtree. A disclosure that
reported the loss without naming the remedy would be the worst of both —
no question beforehand and no way out afterwards that the operator has
been told about.

### `fn the_subtree_warning_agrees_in_number`

It is read beside a button the operator is deciding whether to press, so
*"the 1 bookmarks filed under it"* is exactly the sort of seam that
makes a warning read as boilerplate and stop being read at all.

### `fn the_pages_line_names_the_pages`

The operator's reasonable fear beside a control that takes several
things at once is that the pages are what is going. An outline is a
document-level structure (§12.3.3) and removing a bookmark removes a way
of *reaching* a page, so the sentence is a fact rather than reassurance —
and it must actually mention the pages to do its job.

### `fn the_three_bookmark_states_are_distinguishable`

"Points at a page", "is a heading" and "pdfcer could not follow it"
are one good outcome, one normal outcome and one problem. Collapsing
any two would send an operator looking for a fault in a document that
has none, or reassure them about one that does.

### `fn bookmark_add_destination`

Stated rather than chosen, and stated by **page number**, for the reason the
Insert-from-file dialog gives for its own destination: the panel is beside a
document the operator may have scrolled, and the number is what makes the
choice checkable.

### `fn bookmark_add_under_collapsed`

The engine called it *"not a footnote … the entire difficulty of the
feature"*: a bookmark added under a **collapsed** ancestor does not change
the document's visible total, because it is not visible — §12.3.3 defines no
`/Open` key, so the sign on `/Count` is the only carrier of open-or-closed.

Getting the count right is the low bar. The operator's actual problem is
that they will add a bookmark, look at the panel, and **not see it** — and
the panel will be correct. So this is said **before** the press, which is
the same posture the ce-dimension group window takes about re-measuring on
a move.

Worded as a fact about the parent, not as a warning about the action: the
add will work perfectly.

### `fn bookmark_add_needs_a_title`

Greyed **with** an explanation rather than absent, unlike the Rename
button in the groups window — and the difference is which control it is.
That one is an alternative to a field that already shows the name; this one
is the whole of the feature, and a row that vanished until you typed would
leave an operator looking for where bookmarks are added.

### `fn bookmark_edit_heading`

Names both verbs, because the block is only drawn when a row is selected
and an operator who has clicked a bookmark to jump somewhere needs to know
why two new controls appeared under it.

### `fn bookmark_edit_selected`

The selected row is named rather than merely highlighted, for the reason
the ce-dimension group window names its group: this block sits **above** an
unbounded scroll area, so the row it acts on may be scrolled out of sight by
the time the operator presses a button. A highlight nobody can see is not a
selection indicator.

### `fn bookmark_copy_takes_subtree`

*"Remove"*, not *"Delete"*: the operator-facing distinction this application
keeps is that removing a bookmark takes it out of the navigation and leaves
every page exactly where it was. A button reading "Delete" beside a document
How many bookmarks a copy will take with it.

The same shape as `bookmark_delete_takes_subtree`, deliberately: an
operator who has read one has read the other, and a copy and a delete take
exactly the same set. Two wordings for one fact is how a panel comes to
describe two different operations that are in fact identical in scope.

### `fn bookmark_paste_heading`

It counts the WHOLE subtree, not the roots, because that is what will
arrive — and an operator who copied one chapter heading and sees *"12
bookmarks"* has learned something true that the tree did not show them.

### `fn bookmark_paste_destinations_dropped`

A pasted bookmark whose destination names a page this document does not have
is **dropped, not clamped** — it arrives, shows, keeps its title, and does
nothing when clicked. Nothing on screen distinguishes it from one that
works, which is why this is the only pre-press warning in the panel.

# Why it names both numbers

*"needs 14 pages, this one has 6"* is a fact the operator can act on: add
the sheets first, or accept the loss. *"Some destinations will be dropped"*
is a warning they can only obey or ignore.

It does **not** say how many will drop, and that is honest rather than
lazy: the clip knows its deepest destination, not the distribution of the
rest, so any count here would be a guess. The engine reports the real number
after the paste, which is where an exact figure belongs.

### `fn bookmark_paste_dropped`

The panel predicted this before the press and this is what happened, and
the two are not duplicates: a prediction is a guess nobody confirmed, and a
report alone arrives too late to choose differently. The operator gets the
choice *and* the outcome.

### `fn bookmark_delete_takes_subtree`

The engine's rule, and the reason it is Acrobat's too:

> *"promoting orphaned children to the deleted item's parent silently
> reorganises a document's navigation, and an operator who deleted one
> chapter heading would find its ten sections spliced into the top level."*

So the subtree goes, which is the predictable act — and it is also an act
whose size the operator **cannot see** when the row is collapsed, because
§12.3.3 gives a closed item's ancestors a `/Count` contribution of exactly
one however large its subtree is.

⇒ Stated as a fact about what the button will do, before it is pressed, in
the same posture `bookmark_add_under_collapsed` takes about the add. The
count is the shell's own read of the tree it drew; the count reported
afterwards is the engine's, and `bookmark_deleted` explains why they are
allowed to differ.

### `fn bookmark_delete_keeps_pages`

An outline is a document-level structure reached from the catalogue's
`/Outlines` (§12.3.3), not from any page. Removing a bookmark removes a way
of *reaching* a page and changes nothing drawn on one. Worth saying beside a
control that removes several things at once, because the operator's
reasonable fear at that moment is that the pages are what is being removed.

### `fn bookmark_deleted`

`EditSession::delete_outline_item` returns how many items went, the clicked
one included, and that number is the answer to the question this verb raises
and cannot answer any other way: the subtree went too, and on a collapsed
parent the operator could not see how large it was.

**It may disagree with the number promised before the press, and that is
why both are said.** `read_outline` gives up part-way on a cycle, on
excessive depth, or on exhausting its item budget — the panel draws a
truncation notice when it does — so the pre-press count is a count of *what
pdfcer could read* and this one is a count of *what it removed*. On any
ordinary document they agree.

One is not spelled as none: *"including its 0 bookmarks beneath it"* is the
shape of sentence that makes a program look like it is reading from a
template, so the leaf case gets its own words.

### `fn bookmark_rename_needs_a_title`

Absent rather than greyed, unlike the Add button one block up, and the
asymmetry is deliberate in both directions. The Add button is the **whole**
of its feature and a row that vanished until you typed would leave an
operator hunting for where bookmarks are added; the Rename button sits
beside a field that already shows the bookmark's current name, so the field
alone reads as *"this is what it is called"*, which is true. This sentence
is the hover text on the field for the one case worth explaining — a name
typed down to nothing.

### `fn bookmark_untitled`

Its row still has to exist: a bookmark's children hang off it, and
omitting an untitled parent would show them at the wrong depth, silently
misrepresenting the document's structure.

### `fn bookmark_row_tooltip`

The destination page is stated rather than left to be discovered by
clicking: an operator scanning a long outline for "where is the parts
list" should not have to jump to find out.

### `fn bookmark_row_unresolved_tooltip`

Distinct from a bookmark with no destination at all, which is a heading
and perfectly normal. This one MEANT to point somewhere and pdfcer could
not work out where — the operator should know the difference before
concluding the document is broken.

### `fn the_collapsed_destination_sentence_matches_the_add_rows_posture`

Its whole purpose is that the operator watched a row leave and did not
see it arrive. A sentence that only stated the fact would leave them
where they started; the triangle is the way out and it is on screen
beside them.

Deliberately pinned against `bookmark_add_under_collapsed`'s two
properties, because the two sentences are the same disclosure for two
verbs and must not drift apart.
