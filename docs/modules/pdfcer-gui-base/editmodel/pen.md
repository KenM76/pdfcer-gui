# `editmodel::pen` — the face, size and colour **new** page text is
written in

## What this closes

`FEATURES.md`'s Phase 5 row, verbatim:

> **`edit.add_text` has no font, size or colour surface** — it arms, sets an
> origin, takes keystrokes and commits through `EditSession::add_text` with
> the engine's documented default face. Unit-tested, **not driven**.
> *Choosing what those three controls are is a decision, not an omission.*

The decision is made here, and the operator's instruction of 2026-08-19 is
why it is made now rather than deferred again: *"finish off phase 1 and
phase 5. Get everything unblocked on phase 5 — no excuses."*

Nothing in the engine was blocking it. `AddTextRequest` has carried `face`,
`size` and `color` since it shipped, and `apply.rs`'s arm passed
`AddTextRequest::new(…)` — *a bundled 12-pt black Helvetica run* — and
overrode none of them.

## Why this is a TOOL option and not a Format-tab property

`RIBBON_IA.md` §5.8 sends `Text run → Font · Size · Colour · Spacing ·
Alignment` to the Format tab, and that is right **for a run already on the
page**. This is the opposite question: *what will the next thing I type look
like*, which is the definition `crate::panels::tool` gives of its own
subject — *this panel is about the NEXT gesture; Properties and Format are
about the placed thing.*

It is the same split `pdfcer_gui_base::markuppen` already makes, in the same words:
the Markup ▸ Style group sets the pen for the next markup, and changing a
placed one is Format's job.

## Why it lives in `egui::Memory` and the markup pen does not

`pdfcer_gui_base::markuppen::Pen` is a field on `PdfcerApp`, and `panels::tool`'s
header records the consequence: a panel body is handed `&OpenDoc` and
`&mut PanelsState` and **nothing else**, so it cannot reach that pen — which
is why the markup swatch is still absent from the Tool panel and why the
honest interim there is to show nothing rather than a control that accepts a
click and discards it.

This one is in `egui::Memory`, beside the armed tool and the measure tool's
authoring group, so **a panel can read and write it through `ui.ctx()` with
no plumbing at all**. That is the precedent `canvas::measure::set_active_group`
set and `panels::dimension_groups` already uses: transient UI state that
decides what the *next* gesture produces is not document state, contributes
nothing to the undo log, and has nothing to order against.

It is **application-scoped**, like the armed tool itself: an operator who
picks 8 pt Courier for a note expects it still to be 8 pt Courier in the next
document, and a per-document reset would be a preference silently thrown
away.

## The invisible switch

`invisible` writes the run in rendering mode 3 (`render_mode`), the storage
of a scan's recognised text, so the operator can add a word the recognition
missed (O286). Only modes 0 and 3 are offered: the other six paint outlines or
clip, which are styling questions for Format, not a way of adding text.
`pdfcer_gui_textedit::actions::addtext::request` also sends the run into the page's OCR layer
(`AddTextRequest::into_ocr_layer`, recorded as `/Engine (manual)`), so Remove
OCR text takes it with the recognised words.

## What is deliberately NOT here

- **A donor font.** `NewTextFace::Embedded` takes a whole `FontEmbedPlan`,
  which is a font *file* the operator has to choose and pdfcer has to subset.
  That is a real feature with a file picker and a licensing disclosure, and
  it is what the `gui` column means by *"add non-Latin text via donor
  font"* — offering a fourteenth entry in this combo that opened a file
  dialog would be two features wearing one control.
- **Alignment and a wrap box.** `AddTextRequest` carries both, and both
  describe a *paragraph*. This gesture places a caret and takes keystrokes;
  there is no box to align inside, and inventing one would be inventing the
  text-box tool, which is `markup.text_box` and is a different command.

## Item notes

### `fn default`

Matching it exactly is what makes this addition invisible to anybody
who does not touch the controls. A shell whose default differed from the
engine's would change what every existing operator's next Add-text
produced, silently, on the release that added a control they had not
asked for.

### `fn the_default_is_the_engines_default`

A shell whose default differed would silently change what every
operator's next Add-text produced, on a release that added a control
they had not asked for. Asserted against the values `AddTextRequest::new`
documents — Helvetica, 12 pt, black — because that is the claim.

### `fn black_ink_is_written_as_black`

One operator and one byte instead of four, for the same ink. The
property is worth a test rather than a comment because a colour picker
hands back `Rgb(0, 0, 0)` and the obvious implementation forwards it.

### `fn cmyk_and_grey_are_written_in_their_own_space`

The picker offers grey and CMYK so a drawing's ink can be matched; a pen
that converted them to RGB on the way out would undo that silently.

### `fn an_opaque_pen_writes_no_opacity`

`None`, not `Some(1.0)`: an opaque run must produce the same bytes it did
before the slider existed.

### `fn every_bundled_face_is_offered_once`

The count is the claim: `Std14` has fourteen members, and a list that
quietly held thirteen would be a face an operator could never reach
with no error anywhere. Asserted as a set as well as a length, so a
duplicate cannot make up the number.

### `struct TextPen`

# Why the colour is an `Ink` and not the engine's `NewTextColor`

Because the engine's type has a `Black` variant *and* `Gray(0)` *and*
`Rgb(0, 0, 0)`, three spellings of one ink. A control bound to it would have
to decide which one a picker produces — a distinction with no meaning on the
page. So the pen holds the shared picker's own value (`colourpick::Ink`: grey,
RGB or CMYK, in the space the operator picked), and `engine_colour` resolves
it, **preferring `Black`** for grey or RGB black: `0 g` is one operator and one
byte where `0 0 0 rg` is four. CMYK black stays CMYK, because `0 0 0 1 k` and
`0 g` separate onto different plates.

`opacity` is the run's fill opacity, `1.0` opaque. `fill_alpha` returns
`None` at full opacity so an opaque run writes no graphics state at all, the
request the engine's own default builds.

### `const MIN_SIZE_PT`

Below about four points a Standard-14 face is unreadable at any zoom this
shell allows, so a smaller value would be a number an operator could set and
could not then find on the page.

### `const MAX_SIZE_PT`

A title block's largest text is rarely past 24 pt and a drawing title rarely
past 48; 144 is two inches, which is beyond any use this operator's
documents have and is a round number to stop at rather than a measured one.

### `fn engine_face`

Kept even though `apply` reaches for `AddTextRequest::with_font`,
which takes a bare `Std14`. The two builders exist because
`NewTextFace` has a second variant — `Embedded(Box<FontEmbedPlan>)` —
and this is the accessor a donor-font surface will use when it lands.
It is a **statement about the boundary**, and its test is what would
notice if `Std14` stopped being expressible as a `NewTextFace`.

### `fn size`

Applied at **read** time rather than at write time, so a
hand-edited or future value that falls outside the range is corrected
where it is used rather than silently rewritten where it is stored —
the same rule `app::prefs`' loader follows for a clamped setting.

### `const FACES`

Grouped by family and then by weight — Helvetica, Times, Courier, Symbol,
ZapfDingbats — because that is how an operator looks for a face, and it is
the order Acrobat's own font list uses. **Not** alphabetical, which would
interleave the four Helveticas with the four Times.
