# `text::export_text` — export's share of the wording

Source: `crates/pdfcer-gui-export/src/text/export_text.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/export_text.md`.

## Item notes

### `fn separator_marker_hint`

The operator is asking for something readable and getting something the
document does not contain. That is worth one clause, because a later reader
of the file has no way to tell the marker from a line that was on the page —
and on a drawing whose title block genuinely says `Page 2 of 6`, they would
be right not to be able to.

### `fn encoding_line`

A CAD drawing carries degree signs, diameter marks, plus-or-minus and
occasionally a Greek letter, and every one of those is multi-byte in UTF-8
and mangled by anything that guesses a code page. Saying so costs one line
and answers the question an operator asks after the mangling, not before.

### `fn loses_breaks`

`text_extract`'s negative result S5: line breaks are **always** derived,
even in Tagged PDF, because a PDF content stream records where glyphs were
painted and nowhere records that two of them are in the same word. Saying so
matters because the operator is about to diff, grep or re-import this file,
and every one of those acts treats a line break as a fact about the source.

### `fn no_text_at_all`

The most important string in this catalog, and the reason the export refuses
before the save picker opens rather than after it.

A scanned drawing is a **picture of** text. There is no text layer, so the
extraction is correct, complete, and empty — and a zero-byte `.txt` on disk
is indistinguishable from a successful export of a page that happened to be
blank. The operator would find out when they opened it, or worse, when
whoever they sent it to did.

So it says three things in order: that nothing was written, **why** (the
page is a picture, which is a fact about their file rather than a pdfcer
failure), and the command that fixes it — named exactly as it appears on the
ribbon, because a remedy the operator cannot find is not a remedy.

### `fn wrote_with`

Reported only when a departure was chosen, on the image export's rule that a
bar which narrates non-events stops being read. UTF-8 without a mark is what
the window promised and what the clipboard already carries.

### `fn marker_lines_added`

Repeated here even though the window said it, because the window is gone
and the file is not. This is the one added-text disclosure that survives the
act — an operator who sends the file on has sent lines pdfcer wrote.

### `fn undecodable_characters`

The engine's headline honesty metric, and it is reported as a **fraction**
rather than a bare count: 40 failures out of 200 characters is a broken
export and 40 out of 400,000 is a stray glyph, and the two need different
reactions from the operator.

It **describes** the replacement character rather than printing one.
`text::glyphs` proves the font stack cannot draw U+FFFD, so a literal one
here would render as a substitution box — and a sentence explaining that
unreadable characters became a box, in which the box is itself unreadable,
is a joke at the operator's expense. The name is also what they can search
their text editor for.

### `fn pages_unreadable`

A different fact from [`pages_without_text`] and kept apart from it: an
empty page is a page pdfcer read successfully and found nothing on; this is a
page pdfcer could not read. Rolling the two together would let a damaged
file present as a scan.

### `fn pages_resources_defaulted`

# Why this is one of the few `TextDiagnostics` counters worth a sentence

[`honesty_notes`](pdfcer_gui_export::honesty_notes) takes three of roughly
thirty, on the test *"does it change what the operator should do next?"*.
This one passes that test for a reason that is easy to miss: §7.8.3 lets a
**Type 3 font** omit its own `/Resources` and inherit **the page's**, so a
page with no dictionary of its own can be the reason text on it decoded to
nothing. An operator reading a short export and no explanation concludes
the file is a scan.
