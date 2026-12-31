# `text::new_document` — pages's share of the wording

Source: `crates/pdfcer-gui-pagedialogs/src/text/new_document.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-files/text/new_document.md`.

## Item notes

### `fn size_custom`

Listed **last**, after the sixteen standard sizes, rather than first. A
custom size is the rarer case and putting it at the top would make the
common case scroll.

### `fn custom_refused`

# The refusal is the shell's, and it is made BEFORE the engine's


So the dialog checks first and simply does not offer Create. The engine's
guard stays where it is — a shell-side check that replaced it would be the
second implementation this project keeps warning about — and this sentence
exists so the missing button is not a mystery.

# Why the ceiling is stated rather than clamped

A sheet larger than the ceiling is refused, not silently reduced. A
silently shortened sheet is a wrong document that looks like a pdfcer
scaling bug — the same reasoning `pdfcer-print` gives for refusing rather
than clamping a custom `DEVMODE` sheet, arrived at independently on the
other side of the application.

# Where the ceiling comes from, and the caveat on it

**14,400 default user space units = 200 inches = 5,080 mm**, from
ISO 32000-1 Annex C.2: *"The minimum page size should be 3 by 3 units in
default user space; the maximum should be 14,400 by 14,400 units."*

That is a **`should`, not a `shall`**, and the caveat matters enough to
write down: ISO 32000-2:2020 retitles Annex C *"Advice on maximising
portability"*, makes it informative, and **drops every numeric limit in
it** — the page-size range included. So this is 1.7-era portability advice
with no 2.0 successor, and pdfcer is choosing to honour it.


Sourced from `D:\Dev\Rag-Specialized\PDF_Spec\iso32000\iso32000__annex__c.md`,
which carries both the 1.7 text and the measured 2.0 delta. It is written
down here because a number in a validity check with no provenance is
indistinguishable from a number somebody guessed.

### `fn create_tooltip`

**It replaces what is open**, which is `file.new`'s behaviour and is stated
in that command's tooltip too. Repeated here rather than referenced,
because an operator who reached this window from the ribbon has not
necessarily read the other control's tooltip — and the consequence is the
one thing about this dialog that is not undoable.

A document with unsaved edits is not replaced: the action is declined at
`crate::app::actions::apply`, exactly as `file.new` is. That is not stated
here, because a tooltip is not the place to describe a guard the operator
will only meet if it saves them.
