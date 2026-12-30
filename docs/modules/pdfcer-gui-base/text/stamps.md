# `text::stamps` — the words for custom stamp collections

Two surfaces, one vocabulary: the **Save as stamp collection** window that
authors one, and the **Document Properties** section that discloses one
when the open file already is one. They share this catalog because they
share the concept, and a feature that calls the same thing a *category*
in one place and a *set* in the other has already lost the operator.


This header used to open with a section called *"the hardest sentence in
here, and what it must not say"*, and its subject was this:

> pdfcer can **make** a stamp collection and cannot **use** one — placing a
> custom stamp needs an engine verb that does not exist (`ENGINE_BACKLOG.md`,
> `Pass 288.0`). So the copy has to explain a feature whose payoff happens in
> *another application*, without either apologising or pretending.

That was true when written and is false now. Engine `Pass 293.0` shipped
`EditSession::place_page_artwork`, the operator's own stamps are read by
[`crate::stamps::library`], and the Markup ▸ Stamp gallery offers them
beside the standard ones. The payoff happens **here**.

⚠ **This is the eighth time a sentence in this project asserting an engine
limitation has gone stale within hours of being written.** The rule that
keeps coming back: *a sentence about what the engine cannot do is a dated
citation, not a property of the world*. It gets a date and a Pass number so
the next reader can check it, and it gets deleted the moment the Pass lands
— a stale limitation sentence in a doc comment is worse than no sentence,
because it stops the next session from looking.

What survives from that section, and still binds: **R9 — an unavailable
capability renders nothing.** There is no greyed control in any of these
surfaces, and no string here explains an absent one.

## What the placement copy must say, and must not

Four disclosures come back from one placement, and they are the rule-4
half of this feature: the artwork was stretched, the stamp is a *dynamic*
one whose words are frozen at design time, the source page carried form
widgets that did not travel, the source page carried annotations that did
not travel. **All four are off-canvas** — the status line — and none of
them marks the placed stamp. R8b rule 4: applied content renders exactly
as saved content will render, so a stretched stamp draws stretched and
says so in words, and never in a badge.

## The vocabulary, fixed here

| word | means | never used for |
|---|---|---|
| **stamp** | one page of artwork with a name | the `/Stamp` annotation the Markup tab places — those are *standard stamps* |
| **collection** | the file: one category, its stamps | "set", "library", "pack" |
| **category** | the collection's name, shown as Acrobat's submenu heading | "title", even though it is stored as `/Info` `/Title` |
| **display name** | what a picker shows for one stamp | "label" |

⚠ The **standard stamps** distinction matters. `crate::text::markup` and
`crate::text::textannot` already own the words for the `/Stamp` annotation
pdfcer *does* place — `Approved`, `Draft`, and the rest of §12.5.6.12's
closed vocabulary. Those are a different feature that happens to share a
noun, and no string in this file may imply that this window produces one.

## Rule 15

No string here says "dimension" in either sense, and none should acquire
one: a stamp collection has nothing to do with **ce dimensions** or with
**pdf dimensions**. The word to reach for when describing a page's extent
here is *size*.

## Item notes

### `fn default_stamp_name`

**One-based**, because it sits in a row beside a page number that is also
one-based. A set of stamps called `Stamp 0 … Stamp 11` is a set somebody
has to renumber by hand before showing it to anyone.

### `fn command_tooltip`

Names **Acrobat** explicitly. The whole value of this feature is that the
file lands somewhere another application reads, and a tooltip that said
only *"save this document as a stamp collection"* would describe the act
and hide the point.

### `fn intro`

Three facts, in the order an operator needs them: what becomes a stamp,
where the file goes, and what happens next. The last one is the one that
stops the question *"and now what?"*.

### `fn saved`

Says **restart Acrobat**, because that is true and finding it out by
experiment costs an operator ten minutes of believing the feature is
broken. Acrobat scans its stamps folder at startup.

### `fn write_failed`

The frame is ours and the detail is the engine's, on `app::save`'s rule: a
sentence this shell invents about a failure it did not diagnose is a
sentence that will eventually be wrong.

### `fn properties_stamp_no_page`

# It is now a claim, and it was not before


⚠ **Still not *"this stamp is broken"*, and that is not leftover caution.**
A collection legitimately outlives the document it was cut from; Acrobat
shows such an entry too. *"Names no page in this document"* is a fact about
the pairing. *"Broken"* is a verdict on the file, and pdfcer does not have
the standing to make it.

### `enum CustomStampUnavailable`

# Why these are declines and not disclosures, and why that distinction
cost a correction

The first version of this route recorded both through `record_note`, which
draws under **`⚑ About your last edit:`**. Nothing had been edited. The
rule `pdfcer_gui_statusbar::decline`'s own docs state is exact about it — *"an
operator who reads 'About your last edit' after a gesture that did nothing
has been told a small lie confidently"* — and it applies here more sharply
than usual, because the gesture that did nothing was a **drag on the page**.
He dropped a rectangle where he wanted his signature, and the honest report
is that his drawing is exactly as it was.

⇒ Both wear `⊗`, both mean *nothing happened*, and both are still true
until his next command — the epoch did not move, so there is no later state
for the sentence to go stale against.

# Fieldless, and both facts it might have carried are better lost

It carries neither the stamp's label nor the loader's own words, and each
omission is a rule rather than a shortcut.

- **The label**, because [`pdfcer_gui_statusbar::decline::Declined`] is
  `Copy` and one `String` in one variant would take that from every other
  decline in the enum. The label was also the weaker half of the sentence:
  the operator picked that stamp and dragged that rectangle two seconds ago.
- **The loader's words**, because `check-ui-strings.sh`'s exclusion 3 says
  in as many words that an error type's `Display` is *"not permission to
  route UI text through an error type"*. `pdfcer_core`'s account of why a
  file would not parse belongs in the trace line, which keeps it verbatim,
  and the first draft of this module put it in parentheses in front of the
  operator.

# Two variants, because the DIAGNOSIS differs

Both sentences end by telling him to reopen the window, because the gallery
rescans on every open and that genuinely fixes both. What differs is what
he learns: [`Self::Unreadable`] means the collection **file** is gone from
the stamps folder, and [`Self::PageGone`] means the file is there and has
been **rewritten** since. One sends him looking for a file; the other tells
him somebody — usually Acrobat — edited a collection he was using.

### `fn place_declined`

A single entry point rather than two exported functions, so the decline
channel holds a **reason** and not a rendered string — the catalog rule
[`pdfcer_gui_statusbar::decline::Declined`] is built on.

### `fn place_source_page_gone`

Says **reopen this window**, because that is literally the remedy: the
gallery rescans on every open, so the next one shows the collection as it is
now. Naming the remedy is what separates a decline from a complaint.

⚠ It does not say *"page 3 of 2"*. The engine's variant carries both
numbers and the trace line prints them, but an index into somebody's stamp
collection is not a fact the operator has any use for — he never chose a
page, he chose a stamp with a name on it.

### `fn place_source_unreadable`

Names the FILE's problem, not the stamp's. The stamp list was read at the
moment the dialog opened; a file that will not load now has been moved,
renamed or deleted since — usually by Acrobat, which rewrites its stamps
folder — and the operator's next act is to look in that folder.

⚠ The loader's own account of the failure is **not** in here. See
[`CustomStampUnavailable`]'s header: it is in the `custom-stamp-refused`
trace line, verbatim, and nowhere the operator reads.
