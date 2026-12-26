# `text::panels` — the Signatures panel's wording

Source: `crates/pdfcer-gui-signdialog/src/text/panels/mod.rs`. The posture these strings share, and the
shared panel strings, are in `docs/modules/pdfcer-gui-base/text/panels/mod.md`.

## Item notes

### `fn full_coverage_and_a_tail_read_as_different_answers`

One is reassurance and one is a warning, and both are about a
conforming file. An operator who cannot tell them apart at a glance
gets no value from the panel at all.

### `fn signatures_file_unreadable`

Distinct from "no signatures": pdfcer could not read the file's length
from disk, so it has nothing to compare a byte range against. Saying
"no signatures" here would be a claim about the document made from an
inability to look.

### `fn signature_leaves_tail`

Worded as under-protection rather than as damage. ISO 32000-1 §12.8.1
makes whole-file coverage a `should`, so this document is CONFORMING —
and an operator told "invalid" about a legal file has been misled just as
surely as one told nothing.

### `fn signatures_measured_on_disk`

**New at salvage, and not decoration.** The old panel's doc comment
carried this fact and the panel never said it out loud:

> Unsaved edits are not counted, and cannot be: they are not in the file
> yet. The panel says which state it is describing rather than leaving an
> operator to assume.

The second sentence was a promise the code did not keep — the panel
stated the numbers and left the reader to work out that they are about
bytes on disk. `/ByteRange` is a claim about bytes, so it can only be
checked against bytes, and the length used is the file **on disk right
now**. Once this shell can edit, "does the signature cover the file as it
currently exists" and "does it cover what I am looking at" are different
questions with different answers, and only one of them is being answered.
