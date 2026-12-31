# `text::import_text` — pages's share of the wording

Source: `crates/pdfcer-gui-pagedialogs/src/text/import_text.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-files/text/import_text.md`.

## Item notes

### `fn margin_label`

**One margin, not four.** `PageTemplate` carries four and this window
offers one, which is a deliberate narrowing: an operator importing a text
file wants a readable page, and four spinners is a form to fill in rather
than a decision to make. The engine's four are still set — all to this
number — so nothing is lost that a later ask could not add.

### `fn face_note`

The one warning in the window, and it earns its place: `place_text`
embeds nothing (R79), so a file containing a character none of the Standard
14 can write is **refused entirely** rather than imported with gaps. That is
the correct behaviour and it is also the one an operator will not predict,
because every other program on his machine would have substituted a font.

### `fn window_title_for`

The file's name after an em dash, which is this program's title
convention — the window says what it does first, because that is what an
operator alt-tabbing back to it needs, and names the subject second.
