# `pdfcer_gui_fieldprops::fieldedit::textlook` — the face, size and colour of a field's text

Source: `crates/pdfcer-gui-fieldprops/src/fieldedit/textlook.rs`.

## Item notes

### `fn text_appearance_rows`

# Three controls and ONE struct, so every press re-states the other two

`FieldEdit::with_appearance` takes a whole `FieldAppearance` — font, size and
colour together — because `/DA` is one string and there is no way to write a
colour into it without writing a `Tf` beside it. So picking a colour here
re-sends the face and the size the file already had.

⇒ The failure that shape invites is a control that silently resets the other
two to whatever this pane thinks a default is. [`current_appearance`] is the
single place the existing values are recovered, and all three rows start
from it.

It is still one property per press as far as the operator is concerned,
which is what `StyleChange`'s rule is about: one gesture, one undo entry, and
the two values nobody touched come back unchanged.

## The whole group disappears over an ink pdfcer will not narrow

A `/DA` may set its colour in a space this engine models as a flag rather
than a value — `/Separation`, `/DeviceN`, `/ICCBased`. There is no
`TextColor` that round-trips one, so **any** write from this pane would
replace it with black: not a refusal the operator could see, a silent
narrowing written into their document. So the rows render nothing and say
why, which is R9 applied to three controls at once rather than to one.

### `fn font_row`

A document's own embedded face is the **selected** entry and is not in the
list, because `FieldFont::Resource` is refused by name unless the key is
already in `/AcroForm` `/DR` `/Font` — so this pane can offer a key it read
out of this field and cannot offer one it made up. Picking any of the
fourteen replaces it; there is no route back, and that is the file's
property rather than this control's limit.

### `fn text_size_row`

Committed on release or on losing focus, never on `.changed()`, for the
reason [`max_len_row`] states: a drag across the spinner would otherwise
author one `/DA` rewrite per pixel, each one separately undoable.

### `fn text_colour_row`

The shared picker (`pdfcer_gui_colourpick::colourpick::show`), opened in the
`/DA`'s own space: grey, RGB or CMYK, with the file's numbers on that space's
tab. Nothing is converted unless the operator switches tab, and the tab open
at close is the space written (O321, which supersedes O202 decision 4's
refusal of CMYK: the refusal guarded against a converted RGB swatch, and the
picker shows and writes the CMYK numbers themselves). The `TextColor` ↔ `Ink`
conversions live beside the picker. Driven:
`a_fields_text_colour_is_stored_in_cmyk`.

### `enum Face`

Two variants rather than reusing `FieldFont`, which is `#[non_exhaustive]`
and therefore forces a wildcard arm on every match — and a wildcard here
would mean a future engine variant silently becoming Helvetica. This enum is
exhaustive, so a third case would fail to compile instead.

### `fn current_appearance`

`Field::default_appearance` is already the **inherited** value — `forms`
falls back to `/AcroForm` `/DA` when the field states none — so this reads
what the field actually draws with, not only what it states.

⚠ A field with no `/DA` anywhere, and one whose `/DA` does not parse, both
land on Helvetica at auto size in black. That is a guess, and it is the one
guess this pane cannot avoid: `with_appearance` writes all three or none,
and a field with no `Tf` is one §12.7.3.3 already calls malformed.

### `fn face_of`

# Why this table is here and not a call into the engine

`pdfcer_fonts::fontdata::std14_by_base_font` takes a **`BaseFont` name** —
`Helvetica`, `Times-Roman` — and a `/DA` carries a **resource key**, which by
Acrobat's long-standing convention is a four-letter abbreviation: `Helv`,
`TiRo`, `Cour`, `Symb`, `ZaDb`. The engine's own resolver for those is
`pub(crate)`, so it cannot be called from here.

⇒ The canonical spellings still go through the engine's function, so the
fourteen names are stated once. Only the abbreviations are local, and a key
this table does not know becomes [`Face::Embedded`] — which is the right
answer for one anyway, because it is then re-authored verbatim.

### `fn appearance_edit`

`FieldAppearance` is `#[non_exhaustive]`, so a caller outside `pdfcer-core`
cannot build one with a struct literal — the two constructors are the only
route, and they are what selects between the two `FieldFont` variants.
