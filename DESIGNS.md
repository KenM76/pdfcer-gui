# DESIGNS.md

Designs that are argued and not yet built, one section per open
`OPERATOR_REQUESTS.md` row, written for the engineer who will build them.

A section is deleted when its design has been built **and driven**, in the same
commit. Until a driven check agrees with it, the section is the only record of
what the correct behaviour is supposed to be, and an implementation that
reintroduces the symptom is indistinguishable from one that fixed it.

Where a section says a question needs the operator's ruling, that is
load-bearing: do not build past it. Rulings are recorded in
`OPERATOR_REQUESTS.md`, and only the operator closes a row.

---

## O295 — a paragraph or a line behaves as one, and reflow just works

**Why each complaint happens.**

- **"Always one line."** A click opens one engine `TextRun`. `promote::widen`
  turns it into the paragraph (`Anchor::Block`) only when six conditions all
  hold: not OCR, run inside one paragraph, run text equals paragraph text, one
  font/size/colour, two or more lines, `edit_block_text_preview` accepts. Real
  files fail one of them, usually *mixed looks*. Every refusal goes to the
  trace only (`text-edit-widen-declined`), so he sees a line and no reason.
- **"OCR words only."** The engine's OCR writer gives every word its own
  `Tm`, size and `Tz`, with no space glyphs, so each word reads back as its
  own run. `promote::recognised` declines OCR runs outright. G197 and G201
  are consumed (lines lie along the words, one run per line), but
  `edit_block_text` repacks a paragraph with single word gaps, moving
  recognised words off their scan; a position-keeping paragraph edit is G203.
- **"Reflow does nothing."** It re-wraps at the paragraph's own width, which
  changes nothing for an unedited paragraph. The *already fits* sentence is
  hidden behind engine notes that are always present. When the click did open
  the paragraph, `dispatch::text::reflow` refuses it with a sentence that says
  the caret is placing new text, which is false.
- **"Settings I don't understand."** There is no reflow setting. The word-gap
  slider on the Text page decides where runs split, and so what a click opens,
  but its description says it affects only copied text.

**Ruling read from the request.**

R75 says the engine never re-wraps text the operator did not ask to re-wrap.
His ask 4 (automatic by default) is read as: **the paragraph he is editing
re-wraps as he types or resizes it**, which is what every editor he has used
does and is an explicit act on that paragraph. Untouched paragraphs never
move. A switch, globally and per page or per paragraph, keeps the old
behaviour (edits stay on their own lines). No operator ruling is needed for
that reading; if he means re-wrapping paragraphs he has not touched, it
conflicts with R75 and goes back to him.

**Slices.**

1. **Reflow is honest** (built). Accept `Anchor::Block` (commit the draft first; an
   edited paragraph is re-wrapped by its commit). Judge *already fits* by line
   count, not by an empty note list. Put each widen refusal in the status
   line in plain words (*mixed fonts in this paragraph*, *set in a composite
   font*). Fix the word-gap description.
2. **Width handle** (built). A paragraph open for editing has a right-edge handle;
   dragging it re-wraps at that width (`ReflowRequest::with_wrap_width`).
   This is the visible half of reflow and needs nothing from the engine.
3. **Select tool** (four clicks built). A fourth click of a burst selects
   the paragraph, a triple click the line, both across runs. One click on
   a paragraph drawn from several text objects (built) selects every one of
   them (`promote::objects::of`, the paragraph a text click would open, under
   the same switches); a second click on a held member narrows to it.
4. **Settings where the text is** (the switch built). *Paragraphs* on
   Edit ▸ Content, on the canvas text menu and in Settings ▸ Text, one
   preference (`open_paragraphs`, on): off, a click opens one line and an edit
   stays on it. It applies to the next click, so a section is edited line by
   line by switching it off, editing, and switching it back. *Paragraphs
   on this page* (built) gives the page on screen, or the pages picked in the
   thumbnails, their own answer while the document is open
   (`promote::enabled_on`). *This paragraph* (built), on the caret's menu,
   gives one paragraph its own answer (`promote::here`, keyed by its box's
   upper-left corner). *Word gap…* (built), on Edit ▸ Content and the
   caret's menu, opens Settings ▸ Text at the word-gap slider, so the
   setting that splits a line is one press from the text it splits.
5. **Engine (requests).** Derived word spaces as break points; mixed
   font/size/colour in `edit_block_text` and `reflow_block` (G079); OCR
   structure readable after writing (space glyphs or line marks), and an
   OCR-aware `block_at_point`; G133's paragraph splitting.

Test only on pages 1–5 and 34 of the TH83 copy (`D:\scratch\o294\th83.pdf`)
plus generated fixtures with mixed looks, positional word spacing and an OCR
paragraph. `reflowing_a_paragraph_rewraps_it` predates widening and must be
re-driven first.

## O258 — the assistant remote: an LLM drives the open window, with the operator's say-so

**What it is.** A local channel through which an assistant sends the same
commands a ribbon button sends, to the window the operator has open. Nothing
new can be done through it that the operator could not do by hand; everything
it does lands on the undo stack.

**Transport.** A Windows named pipe, `\\.\pipe\pdfcer-remote-<session id>`,
created with a DACL granting only the current user's SID and
`PIPE_REJECT_REMOTE_CLIENTS`. No TCP port, so no firewall prompt and nothing
reachable from another machine or another account. A client finds running
windows through a per-user discovery file listing pipe name, PID and open
document; the file is deleted on exit.

**Off by default, and the knock.** With the remote disabled the pipe still
exists but accepts exactly one message, `hello {client, purpose}`, and answers
every other one `not-enabled`. A hello raises a **non-modal** prompt (a banner
under the ribbon, never a dialog that steals focus mid-drag) naming the client
and what it says it wants:

- **Allow once.** This connection only.
- **Allow for this session.** Until pdfcer closes.
- **Always allow.** Persisted; revoked in Settings.

Closing the banner, or leaving it unanswered until it times out, is a refusal.
Settings also carries **Don't ask**, which stops the knock prompting at all.
Knocks are rate-limited (one prompt on screen at a time, a refused client gets
a cool-off), so a misbehaving client cannot bury him in prompts.

**While connected** a status-line item says an assistant is connected and
offers Disconnect. Every command it runs is written to a log panel as it
happens. That is the off-canvas disclosure R8b requires: the canvas renders
exactly what it would render had the operator done the same thing.

**What it can call (R8).** Only commands in the `CommandRegistry`, by the id
the ribbon uses, with arguments the command declares. `list-commands` returns
what this build registered, so a build without OCR offers no OCR to the
assistant either, with no special case. Reads (`state`: open documents, page,
selection, zoom; `describe-selection`; `find-text`; `render-page` to a PNG so
the assistant can see) are always allowed once connected. Writes run through
the same action funnel as a click. File-system verbs (Save As a new path,
Export, Open) ask a second time, in the same banner, naming the path.

**Where it lives (R7).** The pipe, the knock, the prompt and the log are
generic, so they belong in `egui-shell` as a "command remote" knowing command
ids and nothing about PDFs. pdfcer-gui supplies its read verbs as registered
commands. The extraction test's second application gets the remote for free.

**The assistant's side.** A small `pdfcer-remote` CLI (and later an MCP
server wrapping it), so a Claude Code session drives it with
`pdfcer-remote run view.zoom_fit` or reads with `pdfcer-remote state`. It is
the same pipe that `ui-verify` could use, instead of taking the real mouse,
for everything that is not a layout question.

**Not in scope.** Remote access from another machine; scripting languages
inside pdfcer; anything an assistant could do that the operator could not.

**Undo is one command per step, and the assistant decides how many.** What
"undo that" means depends on the prompt that asked for it — the last of five
changes, or all five — and only the assistant has read the prompt. So pdfcer
does not group: every remote command is its own undo step, Ctrl+Z rolls back
one, and the remote offers `undo n` / `redo n` plus `history`, which lists the
recent steps with the command that made each, so the assistant can count.

## O226–O229 — the OCR text-layer mode: two synced views, a PDF↔text slider, merge and split

### What the four rows are, as one build

O226 is the mode and its two views. O227 is merge-and-split, which is **not**
an OCR feature and must not be built as one. O228 is the selection echo between
the views. O229 is the overlay colour and its persistence. They ship together
because three of them are meaningless alone, and the fourth (O227) is the one
that will be wanted everywhere else afterwards.

### The measurement that decides the cost, taken before any of this was designed

The obvious fear is that a second view of one document is a rewrite, because
zoom and scroll are per-document everywhere in this shell. **It is not**, and
the reason is that the state was already gathered into one place:

- `viewer::ViewState` — the struct `OpenDoc::view` holds — already carries
  `zoom`, `fit`, `page_index`, `display`, `rulers`, `grid`, `guides`,
  `show_points`, `line_weights` and `off_page`. That is a per-**view** state
  object that happens to be stored one-per-document. Nearly everything a second
  pane needs to differ in is already inside it.
- `canvas::present::show` already takes a `&mut egui::Ui` and draws the whole
  canvas into it, with `show_in` beneath it drawing into the region the rulers
  left. It does not assume it owns the window.

So the shape of the work is **not** "make the canvas re-entrant". It is:

> `OpenDoc::view: ViewState` becomes a small owner of one or two views, and the
> frame bookkeeping that escaped onto `OpenDoc` moves beside the view it
> describes.

**The seven stragglers, and each is a per-view quantity mis-homed on the
document:** `observed_zoom`, `zoom_commit_at`, `zoom_commanded`, `zoom_anchor`,
`last_scroll_offset`, `deep_anchor` and `deep_zoom`. Every one of them is frame
bookkeeping about *a* canvas, and with two canvases on screen a single copy is
not a limitation — it is a bug that makes pane B's scroll steal pane A's
anchor. The move is mechanical and the compiler finds every site.

**They go into a sibling `viewer::frame::ViewFrame`, not into `ViewState`.**
`ViewState` is a record of **choices** — a zoom that was *set* — and its header
spends the argument that this is what licenses deriving `PartialEq` over an
`f32`: two states that reached 1.0 by different routes really are the same
state. None of the seven is a choice. `observed_zoom` is a measurement and
`zoom_commit_at` is a clock reading, so folding them in would quietly redefine
that equality as "and was arrived at during the same millisecond". A view is
therefore a *pair* — the stance it was put into, and what presenting that
stance measured — and a second pane gets a second `ViewFrame` for the same
reason it gets a second `ViewState`.

⚠ **Do not make `views` a `Vec`.** Two is the number he asked for, two is the
number the sync rule is written for, and a vector invites a third pane nobody
has a design for. A `primary` plus an `Option<secondary>` says the same thing
and makes "is the split open?" a `.is_some()` rather than a length test that
reads as arbitrary.

### Why the selection echo (O228) is nearly free, and must stay that way

**Selection lives on the document, not on the view**, and that is correct and
should not change. Both panes therefore read one selection with no
synchronisation of any kind: pane B draws an outline around whatever the
document says is selected because that is the only selection there is.

This is worth stating because the tempting refactor — "each view gets its own
selection, and they sync" — would be a second selection model, would need a
conflict rule nobody wants to write, and would break the thing he actually
asked for, which is that the two panes are two looks at **one** editing
session. The echo is not a feature to build; it is what falls out of not
breaking the existing model.

What *does* need building is the outline itself in the non-focused pane: the
focused pane draws handles and the caret, the other draws **box outlines only**.
Handles in both panes would give two drag targets for one object.

### The scroll-and-zoom sync rule, and the three ways it goes wrong

The rule is in `OPERATOR_REQUESTS.md` O226 and is repeated here because this is
where it gets built: **the two views agree on the document point at their
centres and on the zoom — never on the scrollbar offsets.**

```
follower.zoom   = author.zoom
follower.centre = author.centre          // in PAGE coordinates, not pixels
```

A wider pane sees more page around the same centre. That is the whole rule.

**Failure 1 — the feedback loop, already recorded in `D:\dev\rag\egui\`.** A
view whose fit-zoom is computed from its own rect, driving a second view whose
rect influences the first, oscillates and never settles. The guard is that
**exactly one pane is the author per frame** — the one that received the
gesture — and the follower writes nothing back that frame. Model it as: the
author publishes `(zoom, centre)` into a one-frame outbox; the follower
consumes it before it lays out; a pane never publishes in a frame in which it
consumed.

**Failure 2 — fit modes are not shareable.** `FitMode::Width` in a 400 px pane
and a 900 px pane are different scales. Fit is resolved **in the pane that
issued it**, producing a concrete zoom, and that concrete zoom is what
propagates. The follower's `fit` becomes `FitMode::Actual`-equivalent (an
explicit zoom), never a copy of the author's fit mode — copying the mode is how
you get two panes that each "fit" and therefore never agree.

**Failure 3 — the harness goes stale on a divider drag.** The RAG already
records that harness coordinates go stale when a dock width changes. A
draggable divider between two canvases is that same hazard with a new name.
Every `ui-verify` check that clicks a canvas point must take its rect **this
frame**, and the split's own checks must drive the divider and re-measure.

**The lock.** A padlock on the divider, on by default, which breaks the sync so
each pane scrolls and zooms alone. This is not a nicety: the moment he wants
the scan at 400 % beside the whole page, a mandatory sync is a wall.

### The overlay: how the text layer is actually drawn

The slider is a single `f32` in `0.0..=1.0` per view, living in `ViewState`.
It drives **two** things, and conflating them is the error to avoid:

| slider | the page raster | the text overlay |
|---|---|---|
| 0.0 | full opacity | not drawn |
| 0.5 | half | half |
| 1.0 | not drawn | full opacity |

- **The raster is not re-rendered.** Its opacity is a tint on the already-cached
  texture. Re-rasterizing per slider position would put a render request behind
  a drag, and this shell has learned that lesson once already.
- **The overlay is vector, drawn every frame** from the run geometry, in the
  colour O229 sets. It is never baked into a texture, because it must stay crisp
  at every zoom and because a cached overlay is a second rendering path for
  content that has exactly one.
- **At slider 1.0 the field behind the text is blank**, not the scan at 1 %.
  He said *"only the text layer is visible"* and meant it — the point is to read
  the OCR output without the paper arguing with it.

### R8b, settled here so it is not re-litigated

The one-line test asks whether the canvas differs from the saved-and-reopened
document **because pdfcer is marking its own uncertainty**. It is not. This is
an operator-thrown X-ray switch over content that is already in the file,
the same class as Acrobat's *Show OCR text*. The binding guards:

1. The slider is at 0.0 in every other mode and leaving the mode restores the
   true render with no residue.
2. The mode is named off-canvas while it is on.
3. Nothing about the overlay reaches the file. O229's colour is a `Prefs`
   field, beside `shade_form_fields` and `chrome`, and the driven check owes
   exactly this: change the colour, save, reopen, **the bytes are unchanged.**

### The two driven checks the built half already owes

The toggle, the blend slider and the colour are in the binary; nothing drives
them. Two checks, neither of which a unit test can stand in for:

- **The slider is reachable and moves the blend.** Turn the layer on, find the
  ribbon control by its `band_item("ocr_blend")` rect, drag it, and assert the
  `ocr-blend set=` trace carries the new value. Laid-out width is the oracle
  for the control's presence; the trace is the oracle for the effect. Also
  assert it is **absent** with the layer off — that is the whole of the R8
  `shown_when` claim, and a renderer that ignored the condition would still
  pass every unit test in the crate.
- **The colour survives a restart and reaches nothing else.** Set it in
  settings, quit, relaunch, and read it back off the swatch; then save the
  document and compare bytes, which is guard 3 above driven rather than argued.

### The trap that will ship silently if it is not asserted

OCR text is invisible on purpose — text render mode 3, drawn beneath the scan.
**An edit that loses that mode prints the correction over the picture of the
paper**, in black, at full size, and the operator finds out at the printer.

This cannot be verified by reasoning and cannot be verified by a unit test on
the shell's side, because the shell is not what writes the run. It needs a
driven check on a real scanned fixture that edits a run, saves, reopens, and
asserts the run is still invisible. **The fixture does not exist yet and is
part of this work**, not a prerequisite someone else supplies.

### O227, and why it is bigger than the mode

He asked for merge-and-split across *"all of our text editing"*. Taken
literally — and the standing sibling-kinds expectation makes it literal — that
is free text, callouts, form field values, text-bearing markup, ce dimension
labels, page content text, and this mode's OCR runs.

**Merge** joins selected runs in reading order; the separator comes from the
geometry (same baseline → space; consecutive lines → space, and no hyphen
unless one was already there; paragraph end → break). The merged run's box is
the union of what it consumed.

**Split** is the inverse at the caret or at a selection boundary, each half
keeping the geometry its text occupied.

**The invariant that makes it safe:** undo restores the exact prior runs, not
an approximation. A merge that cannot be undone into the same six boxes is a
destructive edit wearing a formatting label, and OCR output is exactly where
someone will merge forty runs and then want three of them back.

**Build it as a text verb pair, not as an OCR gesture.** If it lands inside the
OCR mode it will be re-implemented the first time he wants it on a callout, and
the two copies will disagree about hyphens within a month.

### ★★★ There are two OCR engines, and confidence is the reason this mode exists

`pdfcer-core::ocr` already carries an engine-independent seam — the
`OcrEngine` trait, `RecognizedWord`, `OcrPage`, `layer::add_ocr_layer` and
`models`. `engine_ocrs` binds the `ocrs` engine today and **its
`reports_confidence` returns `false`**. A second engine, **OCRcer**
(`D:\dev\OCRcer\`, designed and being built from scratch, MIT code *and* MIT
model), is built to the same trait and **its `reports_confidence` returns
`true`** — per-word confidence as a calibrated margin, plus per-character
boxes.

That single difference reshapes this mode.

**The mode is the disclosure surface R8b already demands.** OCR output is the
textbook case of *"an inference the operator cannot see"* — invisible text,
placed under a picture, asserting what the paper says. R8b's ruling on that is
not "mark it up", it is **render normally and report off-canvas, both**. This
mode is that report, made interactive.

**The engine already has the primitive; do not invent a second one.**
`OcrPage::words_needing_review(threshold)` returns exactly the words below a
confidence bar, and `OcrPage::mean_confidence` summarises a page. The panel
beside the two views is a view of that list: click a row, both panes centre on
the word, the text pane has the caret in it. **That, not the slider, is the
fastest route through a bad page** — the slider is for reading, the list is for
working.

**`reports_confidence()` is a capability, and R8 decides how it is expressed.**
On a layer produced by an engine that reports no confidence, the review list
and every confidence column **are not drawn at all** — not greyed, not zeroed,
not shown as "n/a". R9 is explicit and the trait method exists precisely so
this is answerable rather than guessed. The rest of the mode — the split, the
slider, the overlay, selection, merge and split — is unaffected and must not
be made conditional on it.

⚠ **Do not bind any of this to OCRcer.** It is the second implementation of a
trait that already has two, which is the moment a shell hard-codes one by
accident. Everything the shell touches is `OcrEngine` / `RecognizedWord` /
`OcrPage`; nothing names an engine.

**Word granularity is why O227 is the right verb pair.** Both engines return
**words**, each with a rect. A sentence is therefore *n* runs by construction,
and merge-and-split is not a convenience on top of OCR — it is the only way the
operator gets from what the engine produced to what the document says. Build
merge and split before the slider if something has to be cut.

### What the engine survey settled, and what it blocks

**Read-back works.** `extract_page_view` against `session.view()` — the `_view`
twin, or the model describes the page as it was before the last accepted edit —
with `ExtractOptions::with_provenance(true)` returns positioned runs, and
`ExtractedGlyph::invisible` is populated unconditionally. `EditableTextModel::recognize`
then groups them into lines and blocks with a hit test. That is the whole read
side of this mode and it needs nothing new.

**Replace-in-place works and stays invisible.** `edit_text` rewrites only the
show operator's operand, so the ambient `3 Tr` survives by construction;
`format_text` goes further and restores it through the R88 ambient ladder,
refusing by name rather than dropping it. The common correction is safe.

**Three things are blocked, and they are filed:**

| gap | filed |
|---|---|
| no write path can set text render mode — so insert-a-missed-word and any rebuild produce **visible ink over the scan** | **G034** |
| no merge verb anywhere in the crate; `split_text_object` has no inverse | **G035** |
| nothing finds or removes a previously written OCR layer, so re-OCR **stacks** a second invisible copy of every word | **G036** |

⚠ **The consequence for O227, and it must not be quietly dropped.** Merge and
split were asked for across *all* text editing, and on an **invisible** layer
neither can be offered until G034 and G035 land — delete + `add_text` is the
only route and it writes visible text. Under R8/R9 the command is therefore not
registered for mode-3 runs and nothing is drawn. The rest of O227, on visible
text, is blocked only by the missing merge verb.

### Two more blockers, filed; two lesser gaps, not

**Filed.**

| gap | filed |
|---|---|
| the extraction and surgery models index the same page in two spaces with **no engine-supplied mapping** — the shell joins them by byte span and nothing guarantees the join | **G037** |
| **no box-resize verb** — `move_text_run` translates, nothing sets a target width, and `set_h_scale` takes a percentage the shell must derive by re-implementing the engine's metrics | **G038** |

G037 is the single largest hidden cost in this mode and the most likely source
of a wrong-object edit: a mismatch does not panic and does not refuse, it edits
a different run than the one the operator clicked.

**Not filed — recorded so they are on disk and attributable.**

1. **No run-level split.** `split_text_object` cuts between show operators
   only. Splitting one word's `Tj` into two positioned words — which is exactly
   what correcting an OCR run-together needs — is not expressible. It is a
   sub-case of **G035**'s territory and should ride with it rather than open a
   fourth file on the same subject.
2. **No greyscale helper.** The OCR trait takes 8-bit luma; the RGBA→Rec.601
   step exists only in `pdfcer-cli`'s `main.rs`, so every consumer rewrites it
   and any two can disagree about the coefficients. A nuisance, not a blocker.

### The coordinate trap, recorded before it is hit

`ocr::words_to_page_space` is **`/Rotate 0` only**, while `pdfcer-render` does
honour `/Rotate`. Use **`words_to_page_space_on(words, img_w, img_h, PagePlacement)`**,
always. The rotation-blind form yields a transposed invisible layer that looks
perfect on screen — because it is invisible — and is wrong everywhere it
matters.

Likewise `models::resolve_model_dir_with(..., required)` rather than
`resolve_model_dir`: an empty `models/ocrs` otherwise resolves and shadows a
good directory.

---

## O181 — installed fonts in Add Text

### What is true

`pdfcer-gui-base/src/editmodel/pen.rs` types `TextPen::face` as `Std14` and holds
`pub const FACES: &[Std14]`, fourteen entries written out by hand. An installed
font is not expressible on the pen, and the module header says a donor font is
deliberately not there.

The rest of the chain is built, on both sides of the crate boundary:

| piece | where |
|---|---|
| walks `%WINDIR%\Fonts` and the per-user font dir | `app/prefs/fonts.rs` `os_font_dirs()` |
| parses every file, takes every advertised face name | `pdfcer-gui-base` `fontlibrary.rs`, via `FontProgram::parse` and `.face_names()` |
| holds name to path | `pdfcer-gui-base` `fontlibrary.rs` `Library`, private `paths: BTreeMap<String, PathBuf>` |
| engine: subset a donor for the characters typed | `pdfcer-render` `font::subset::plan_subset(donor, face_index, chars, base_name, subset_tag)` |
| engine: the Add-Text seam that takes the result | `pdfcer-core` `NewTextFace::Embedded(Box<FontEmbedPlan>)`, `AddTextRequest::with_embedded_face(plan)` |

Nothing is missing on the engine side and no engine request is owed. The two
hard stops are both in this repository: the `Std14` type on the pen, and the
fact that `Library` exposes no way to list what it scanned. Its public surface
is `source`, `scan`, `scan_with`, `donor_for`, `len`, `is_empty` — a resolver
keyed by a `/BaseFont` the document already names, never an offer list.

### The build

1. **`Library::names() -> Vec<&str>`**, sorted, from the private `paths` map.
   The engine's `FontEnvironment::named_faces()` exists for the same purpose and
   is called nowhere in this workspace; expose exactly one of the two.
2. **Widen the pen's face** to `enum PenFace { Standard(Std14), Installed(String) }`.
   `pen::FACES` stays as the first group.
3. **The combo grows a second group**, in the shape the restyle chooser already
   ships in `pdfcer-gui-properties/src/face.rs`: page faces first, faces pdfcer would
   add to the document second, with the disclosure drawn in the popup before any
   addable row. The check
   `the_face_chooser_offers_a_face_the_document_does_not_contain` asserts that
   disclosure is on screen before the click and passes today. Copy that shape
   rather than inventing a second vocabulary for the same idea.
4. **Commit**: on an `Installed` face, read the bytes, `plan_subset` over the
   characters actually typed, `with_embedded_face(plan)`.

### Three things that will bite

- **CFF donors are refused by name.** `pdfcer-core/src/font_embed.rs` takes
  TrueType `glyf` outlines only (`OutlineKind::{TrueType, Cff}`), and a great
  many installed `.otf` files are CFF. The scan already parses each file, so the
  kind is known at scan time: decide there, and when a face is filtered out, the
  count of what was filtered belongs in the popup's disclosure. A silently short
  list is the defect wearing the other coat.
- **`use_os_fonts` defaults to `false`** (`pdfcer-gui-base/src/prefs/mod.rs`), so the second
  group is empty until the operator finds a Settings checkbox. Default it to
  `true`. This is the same ruling as O180's trimming tick: defaulting it off
  fixes the report only for people who go looking in Settings.
- **No driven check enumerates what the Add Text font list contains.**
  `checks/properties_tool.rs` asserts the region is drawn and never opens the
  combo. That is the coverage hole behind this request.

### Driven check owed

`add_text_offers_a_font_the_machine_has` — arm Add Text, open the pen's font
combo, require a second group with at least one row that is not one of the
fourteen, pick it, type, and require the saved document to carry an embedded
program for it. SKIP, not fail, with a named reason when the machine's font
folders yield no embeddable TrueType face at all.

---

## O189 — bookmarks do not transfer when a page is dragged between documents

The engine has already written this rule down for a different verb, and the
rule should be the same one. `pdfcer-core`'s `pageops` decided that an *extract*
carries every outline entry whose destination lands on an extracted page, keeps
the ancestor headings above it as destination-less containers, and counts what
it dropped. A cross-document page drag is an extract that happens to land in an
already-open document, so it carries the same thing by the same rule. The one
genuinely new question — what happens to the source when the gesture was a move
— is the part that needs the operator's approval, not the carry itself.

### 1. The existing drag path

| stage | where |
|---|---|
| drag state that survives a document switch | `crates/pdfcer-gui-base/src/pagedrag.rs` |
| the drop resolves a gap and raises the action | `crates/pdfcer-gui-canvas/src/pagedrop.rs` — `pagedrag::end`, `wants_move`, `insert_position` |
| the cross-document arm | `pdfcer-gui-pages/src/actions/crossdoc.rs` — `insert_from_open_document(docs, host, policy, source_slot, pages, position, take)`; the app's `app/actions/pages.rs` `from_open_document` passes it the open documents |
| the transfer itself | `crossdoc.rs` calls `insert_from_view` (`pageinsert.rs`) |
| the shared insert half | `pdfcer-gui-pages/src/actions/pageinsert.rs` — `pub fn insert_from_view(doc, view, pages, position, labels) -> usize` |
| the engine verb | `pdfcer_core::edit::EditSession::insert_pages(view, pages, position)` |
| the move's second half | `crossdoc.rs` — `fn take_pages_from`, running `vector_edit(source, "page-move-take", ..)` around `delete` |

One engine verb performs the transfer, and a move is that verb followed by
`delete_pages_with` on the source, each on its own undo stack. `crossdoc.rs`'s
header carries the reasoning for why the default is a copy.

**Why nothing comes across today.** `insert_pages` copies outward from the
pages. `/Outlines` is a catalog entry, unreachable from any page, so the copier
never sees it. The bookmarks are not lost in transit — they were never in the
set of objects being copied. Carrying them means replaying the source outline
through `add_outline_item`, which is what the Bookmarks panel already does by
hand. `text/pages.rs` states this in the module itself.

**What the operator is told today.** `insert_pages` returns `InsertOutcome`
whose `source_outline_dropped` field is computed as a test for whether the
source catalog contains an `/Outlines` key at all — not for whether any bookmark
pointed at a page that was dragged. The shell turns it into one clause in
`text/pages.rs`: *That file's bookmarks did not come across.* So an operator
dragging one page out of a bookmarked manual is already told the bookmarks did
not come across. The report is honest and already off-canvas. What O189 asks for
is not disclosure — it is the capability the disclosure is apologising for.

### 2. What the engine offers for outlines

`D:\Dev\pdfcer\docs\core-api\index.md` documents none of this surface; every
signature below comes from the source.

**Reading the source outline with destinations resolved to page indices.**
`pdfcer-core/src/outline.rs` — `pub fn read_outline<G: ObjectGraph + ?Sized>(graph: &G) -> Outline`.

- Infallible by contract: malformed input yields a partial tree plus populated
  `OutlineDiagnostics`, never a panic, never an unbounded walk. Bounded three
  ways — `MAX_OUTLINE_ITEMS`, `MAX_OUTLINE_DEPTH` (32), and no object visited
  twice.
- It builds a `page_slots`-derived `ObjId` to 0-based index map and resolves
  destinations through it, so items come back as
  `Destination::Page { page_index, view }`, already in the source's page index
  space.
- `DestView` carries the full Table 151 fit style: `Xyz { left, top, zoom }`,
  `Fit`, `FitH`, `FitV`, `FitR`, `FitB`, `FitBH`, `FitBV`. An explicit XYZ
  destination survives reading with its zoom and point intact.
- Unresolvable destinations are kept as the most specific variant the file
  supports: `Destination::UnmappedPage`, `::Named`, `::Remote`, `::NonNavigation`.

It takes any `&dyn ObjectGraph`, and `pdfcer_model::view::DocumentView`
implements `ObjectGraph` and exposes `graph()`. The parked source document the
cross-document arm holds **is** a `DocumentView`, so the source outline is
readable from exactly the borrow the drag already has — no new borrow shape, no
`&mut` on the parked session.

**Inserting an outline entry at a given parent and position.**
`EditSession::add_outline_item(parent: Option<ObjId>, title: &str, destination: Option<Destination>) -> Result<ObjId, EditError>`.
`parent: None` means top level. It maintains `/Count` up the ancestor chain and
opens a parent that was a leaf. It refuses by name rather than silently
dropping: `EditError::UnsupportedDestination` for `Remote` / `UnmappedPage` /
`NonNavigation`, `NamedDestinationNotFound` for a `Named` key nothing defines,
`PageOutOfRange` for a page the target does not have. The refusal happens before
anything is allocated, so a refused add leaves the session byte-for-byte
untouched. Placement anchors are `OutlinePlacement::{FirstChild{parent},
LastChild{parent}, Before{sibling}, After{sibling}}`.

**Two existing import verbs.**

*(a) The clipboard trio*, which already works between two documents:
`copy_outline_item(&self, item_id) -> Result<OutlineClip, EditError>`,
`cut_outline_item(&mut self, item_id) -> Result<OutlineClip, EditError>`,
`paste_outline_item(&mut self, clip, placement) -> Result<OutlinePasteOutcome, EditError>`.

- `OutlineClip` / `OutlineClipItem` are the logical subtree: `title: String`,
  `destination: Option<Destination>`, `open: bool`, `color: Option<[f64;3]>`,
  `style_flags: Option<i64>`, `children: Vec<OutlineClipItem>`. Built by
  `outline_item_to_clip`, a field-for-field copy of `OutlineItem`, so a
  `Destination::Page` carries its XYZ or FitR parameters.
- `OutlineClip::deepest_page()` lets the shell say, before the press, how many
  destinations will not survive in the target. `to_bytes` / `from_bytes` make
  the clip survive leaving the process.
- `paste_outline_item` is one undo entry however many bookmarks arrive; it folds
  with `coalesce_last`, and the engine records that counting intended commands
  instead of committed ones once silently produced three undo entries.
- Its per-item worker `paste_outline_subtree` drops a destination the target
  cannot honour rather than clamping it — a `Destination::Page` survives only
  while `page_index < pages`, otherwise `outcome.destinations_dropped` rises and
  the entry arrives destination-less. Reported as
  `OutlinePasteOutcome { items_pasted, destinations_dropped }`.

**The gap, stated precisely: `paste_outline_item` does not remap page indices.**
It takes `page_index` from the source's page space and tests it against the
target's page *count*. For O189 the pages land at a known offset, so every
carried `Destination::Page` needs `page_index` rewritten from source space to
target space before the paste. That rewrite exists nowhere in the engine.

The GUI already drives this trio: `pdfcer_gui_bookmarks::clip` calls
`copy_outline_item` and anchors with `OutlinePlacement::LastChild`, and
`pdfcer_gui_bookmarks::actions` calls `paste_outline_item`. Acrobat cannot copy
bookmarks between files at all, so this is already an exceed.

*(b) The merge path*, which carries outlines wholesale.
`merge_document(&mut self, source: &DocumentView, position) -> Result<MergeOutcome, EditError>`
sets `MergeOutcome::outline_items_carried` from `merge_outline`, which imports
the source's top-level `/First` / `/Next` chain through `import_object` on the
same `PageSplice::mapping` the pages used — so `/Dest` page references re-point
automatically — then splices the arrivals onto the end of the target's top-level
chain via `append_outline_items`, creating `/Outlines` when the target has none.
The shell reports it in `text/pages.rs`: *N bookmark(s) came across, added after
this document's own.*

**This works only because a merge takes every page.** The mapping contains every
source page, so no `/Dest` can point outside it. For a page subset the same code
is actively dangerous — see the hazards list.

*(c) The policy that already answers the hard question.* The engine has written
this ruling down for extract and split in `pdfcer-core/src/pageops/outline.rs`
and, for the enum itself, `pdfcer-core/src/pageops/assemble.rs`:

```rust
pub enum OutlinePolicy {
    /// Carry every outline entry whose destination lands on a copied
    /// page, rewritten to point at the copy; drop the rest, counted.
    Subset,
    /// One top-level entry per source document, that source's entries nested.
    PerSource,
    /// No outline at all.
    Drop,
}
```

`pageops/outline.rs`'s header says why insert got neither: insert carries the
target's outline and does not import the source's, matching the recommended
default that plain Insert has no bookmark carryover and that a bookmark-carrying
insert should be a distinct, explicitly named mode if ever added. **A
cross-document page drag is that distinct, explicitly named mode.** It is not
plain Insert-from-file: the operator picked specific sheets out of a document
open in front of them, with its bookmark tree visible in a panel.

Two working parts of the `Subset` implementation, because the build below
reimplements them at the logical level:

- `Item::is_kept` — an entry is kept when its own destination is a kept page or
  any descendant's is. A container whose only value is holding kept children
  survives; dropping it would reparent its children to the root and destroy the
  hierarchy the operator can see on screen.
- `prune` — a kept container whose own destination left keeps its title and its
  children and simply has no destination: clicking it does nothing, expanding it
  works, which is what a chapter heading whose title page was not extracted
  should do. Dropped subtrees are counted whole by `count_all`, because
  reporting one dropped bookmark for a forty-entry chapter would be true and
  useless.

That answers the row note's objection — moving one page out of a five-page
chapter cannot carry the chapter heading without deciding what happens to the
other four — because pdfcer already decided it, in writing, for extract.

### 3. What happens today to a destination that pointed at a moved page

**In the source, after a move, a dangling entry is kept.** It is not fixed up,
and that is deliberate and documented. `delete_pages_with` runs `census_dangling`
before the splice and returns `DeleteOutcome.dangling: DanglingReport`
(`pdfcer-core/src/pageops/references.rs`):

| field | meaning |
|---|---|
| `outline_items` | outline items whose destination is a removed page |
| `links` | link annotations on surviving pages pointing at a removed page |
| `non_link_annotations` | non-link annots on surviving pages whose `/A /GoTo` names a removed page |
| `named_destinations` | named destinations resolving to a removed page |
| `page_labels_stale` | `/PageLabels` is now numerically stale |

Nothing repairs the outline; `delete_pages`' own doc contrasts it with
`DeleteOutcome::separations`, the one class of broken reference pdfcer does
repair.

It is already reported on the drag path. The move's second half captures the
source's notes and re-files them under the target's epoch, because `pdfcer_gui_statusbar`
draws only the active document's disclosure and a note filed against the parked
source would be recorded, correct, and invisible. The sentence is
`text/pages.rs`'s `deleted_dangling_bookmarks`: *N bookmarks now point at pages
that are no longer in this document.*

So a Shift-drag of a bookmarked page today produces, on the target's status row,
the removal sentence plus that dangling sentence — both true, and the second is
about the source while the operator is looking at the target. That is a live
wording defect, addressed below.

**In the target, after either a copy or a move**, nothing arrives. Its own
outline is untouched and the operator gets *That file's bookmarks did not come
across* whenever the source had an `/Outlines` key, whether or not any bookmark
pointed at a dragged page.

### 4. The rule — alternatives, argued

Four candidates. For each: what happens to the source, to a split chapter
heading, to an explicit XYZ destination, and to a target with no outline.

**Candidate 1 — flatten to the target's top level, in page order.** Carry only
entries whose own destination is one of the moved pages; discard ancestry;
append sorted by landing page.

- Source: unchanged on a copy; dangling entries left and counted on a move.
- Split chapter heading: lost. Dragging pages 3 and 4 of a five-page chapter
  gives two bookmarks named after the two sub-headings and no clue which chapter
  they were in. On a drawing set where every sheet's bookmark is *Sheet 12*, the
  target gains twelve identically shaped entries with no discipline heading.
- XYZ destination: survives; `DestView` is carried whole, only `page_index` is
  rewritten.
- Target with no outline: `/Outlines` is created.

Cheapest to build, and the only candidate that loses information the operator
can see in the Bookmarks panel at the moment they drag. **Rejected.**

**Candidate 2 — preserve ancestry, emitting the ancestor headings as containers.**
Carry every entry whose destination is a moved page, plus every ancestor of such
an entry, each surviving ancestor emitted as a destination-less container
carrying its original title.

- Source: identical to candidate 1.
- Split chapter heading: the heading comes across as a container with only the
  moved children under it. The other pages' entries stay where their pages are.
  Clicking the heading in the target does nothing; expanding it works. This is
  `prune`'s documented behaviour and what extract already ships. The wrinkle: if
  the heading's own destination happened to be one of the moved pages (a title
  page), it is kept with its destination, remapped — which is exactly what
  `prune`'s kept-pages filter gives.
- XYZ destination: survives whole.
- Target with no outline: created.
- Where: appended at top level, after the target's own entries, in the order the
  carried roots appeared in the source. This matches `merge_outline` and
  `append_outline_items`, and matches the existing merge sentence *added after
  this document's own*, so no second placement rule is introduced.

**This is the recommendation**, in order of weight:

1. **It is already pdfcer's ruling.** `OutlinePolicy::Subset` is exactly this,
   applied to extract and split. Deciding the opposite for a drag would mean the
   same operator, on the same five-page chapter, gets a chapter heading from
   Extract and no chapter heading from a drag — a divergence with no defence.
2. **The information exists and is free.** The source outline is readable from
   the `DocumentView` the arm already holds, destinations come back already
   resolved to page indices, and the target offset is already computed as
   `landing` inside `insert_from_view`.
3. **It answers the row note's objection honestly.** A chapter heading whose
   children were split is not a contradiction; it is a container in both
   documents, describing whichever pages each document actually holds.
4. **The failure mode is benign.** A destination-less heading is a legal §12.3.3
   shape — `paste_outline_item` relies on exactly that — and the worst an
   operator suffers is a click that does nothing on a node that expands.

**Candidate 3 — carry nothing, report off-canvas what was left behind.** This is
what ships today, and it is a correct rule, not a bug: the disclosure is
accurate and prominent. The complaint is that it apologises rather than doing
the work. **Rejected as the rule; retained as the decline path** for when the
carry cannot run.

**Candidate 4 — candidate 2, plus the mirror on the source.** When the gesture
is a move, also remove from the source the entries that were carried and whose
destination left with the page, by the same `is_kept` test, so the source is not
left with dangling bookmarks to clean by hand.

For it: a move that carries a bookmark to the target and leaves a broken copy in
the source has produced a third state, which is the exact failure `crossdoc.rs`
already names for pages.

Against it, and this is why it is the operator's call:

- It is a third command on the source's undo stack. A cross-document move is
  already two edits on two stacks with no single Ctrl+Z; `cut_outline_item`
  coalesces only its own pair.
- It deletes something the operator did not point at. A container heading whose
  destination left is still a heading for the pages that stayed.
- A narrower form exists: delete only leaf entries whose destination was a moved
  page and leave every container alone. That is defensible and small.

**Recommendation: ship candidate 2; put candidate 4 to the operator as a
follow-on, defaulted off.** Candidate 2 is purely additive and cannot make any
document worse than it is today; candidate 4 mutates a document the operator is
not looking at, on the gesture whose undo story is already the weakest in the
application.

**The rule, stated for the operator to approve.**

When pages are dragged from one open document into another, the bookmarks that
point at those pages come with them. A bookmark comes across when it points at
one of the pages dragged. Its parent headings come too, so the pages arrive
under the chapter they were in — but a heading whose own page stayed behind
arrives as a heading only: it expands, clicking it goes nowhere. Bookmarks
pointing at pages that were not dragged do not come.

The arriving bookmarks are added after the target document's own, and they keep
their zoom and position. A target with no bookmarks gets a bookmark list.

Bookmarks pdfcer could not carry — one that opens another file, or one whose
destination this file never defined — are left behind and counted, on the status
row, at the moment it happens.

The source document is not changed. On a Shift-drag the pages leave and its
bookmarks that pointed at them stay, now pointing at nothing, which pdfcer
already says. Cleaning those up is a separate decision.

### 5. The build

Three edits, one new text function, one new check. No engine change is required
— everything needed is public — but the last subsection argues for one.

**5.1 A new shell-side function: collect the carryable subtree, remapped.**
New in `pdfcer-gui-pages/src/actions/crossdoc.rs` (the only arm that reads two documents), or in
a sibling `crossdoc/outline.rs` if the arm gets long:

```
fn carried_outline(
    source: &DocumentView<'_>, // already held by the arm
    moved: &[usize],           // source page indices, as the action carries them
    landing: usize,            // target index where the first sheet lands
) -> (OutlineClip, CarryReport)
```

Algorithm, mirroring `pageops::outline::prune` at the logical level:

1. `let outline = pdfcer_annot::outline::read_outline(source.graph());` Check
   `outline.diagnostics.is_faithful()` — a truncated tree must not be carried as
   if it were the document's own.
2. Build `remap: HashMap<usize, usize>` from `moved`: source page index to
   target page index. `copy_and_splice` iterates `source_pages` **in the order
   given**, without sorting, and inserts each imported page reference
   contiguously at the splice point, so the *k*-th entry of `moved` as the
   action carries it maps to `landing + k`. Do not sort `moved` first; sorting
   would be correct only where the caller's order happened to be ascending.
3. Depth-first over `outline.items`, recursion capped at `MAX_OUTLINE_DEPTH`:
   - kept = this item's destination is a `Destination::Page` whose `page_index`
     is in `remap`, or any descendant is kept;
   - a kept item emits an `OutlineClipItem` with `title`, `open`, `color`,
     `style_flags` copied verbatim (as `outline_item_to_clip` does), `children`
     = the kept children, and `destination` =
     `Some(Destination::Page { page_index: remap[old], view: dest_view })`, where
     `dest_view` is the item's own `DestView` carried through unchanged,
     when its own destination is a moved page, else `None`;
   - a dropped subtree increments `report.dropped` by `1 + count_all(children)`,
     because reporting one for a forty-entry chapter is true and useless;
   - a kept item whose destination is `Named`, `Remote`, `UnmappedPage` or
     `NonNavigation` emits with `destination: None` and increments a **separate**
     `report.unresolvable`, because the remedy differs.
4. Return the clip and the report.

Rebuild the clip rather than calling `copy_outline_item`: that verb takes one
`item_id`, copies a whole subtree unfiltered, has no remap, and needs `&self` on
the source *session*, which the arm does not hold — it holds a `DocumentView`.
`read_outline` on the view is the right borrow and the right granularity.

**5.2 Splice it into the arm.** In `apply_insert_from_open_document`, after
`insert_from_view` returns a non-zero count and while the target is still
borrowed:

```
let inserted = super::pages::insert_from_view(target, &view, pages, position);
if inserted == 0 { return; }                     // unchanged ordering discipline
let (clip, carry) = carried_outline(&view, pages, landing);
if !clip.is_empty() {
    target.session.paste_outline_item(&clip, OutlinePlacement::LastChild { parent: None })
}
```

through the existing `super::apply::vector_edit` funnel, so the epoch bump,
render-worker cancel and `pages::resync` happen as they do for every other edit.
That funnel is not optional even for a parked document.

**Ordering is insert-then-outline and cannot be reversed**, for the same reason
the arm gives for insert-then-delete: `paste_outline_item` tests `page_index`
against the target's *current* page count, so pasting first would drop every
destination.

**`landing` must be lifted out of `insert_from_view`.** It is computed locally
from the `InsertPosition` (Start to 0, End to `doc.pages.len()`, `Before(n)` to
`n`, `After(n)` to `n + 1`, otherwise the current view page) and never returned;
the function returns only a `usize` count. Change the return to
`{ inserted: usize, landing: usize }`. `insert_from_view` has exactly two
callers, in `pageinsert.rs` and `crossdoc.rs`, both in `pdfcer-gui-pages/src/actions/`.

**5.3 Two commands on one stack, folded.** `insert_pages` commits one
`CommandKind::InsertPages`; `paste_outline_item` coalesces its own into one
`CommandKind::PasteOutlineItem`. They are on the **same** stack — the target's —
so unlike the insert/delete pair this one is foldable, and
`EditSession::coalesce_last(count, kind) -> bool` is **public**. Fold the two
into one entry with it, so a single Ctrl+Z undoes the arrival of pages and
bookmarks together. If the fold is declined, disclose the two-step undo in
words rather than leaving it silent.

**5.4 The engine change worth asking for (not required).** `insert_pages`
already computes the splice mapping and then discards it — there is a literal
`let _ = &mapping;` in the body, and that line is the hook. An
`insert_pages_with(..., OutlinePolicy)` reusing `pageops::outline`'s
`Item` / `is_kept` / `prune` against `PageSplice::mapping` would remap by object
identity instead of by position, removing the positional assumption above
entirely; fold to one command inside the engine; and put the rule in the one
place `pageops/outline.rs` already documents it, rather than in a second
shell-side implementation that will drift. File it as a request; ship the
shell-side build meanwhile.

**5.5 The text.** New function in `text/pages.rs`, beside `inserted` and
following `deleted_dangling_bookmarks`' singular/plural discipline — spelled
out, never `1 bookmark(s)`:

```
pub fn bookmarks_carried(carried: usize, dropped: usize, unresolvable: usize) -> Option<String>
```

- `carried > 0` — *N bookmarks came across with those pages, added after this
  document's own.* Reuse the merge sentence's phrasing verbatim so two verbs do
  not describe one outcome two ways.
- `dropped > 0` — *M bookmarks pointed at pages you did not drag and stayed in
  `<source>`.*
- `unresolvable > 0` — *K bookmarks opened another file or a destination this
  file does not define, and could not be carried.* A separate clause because the
  remedy is separate: nothing the operator can do here, versus drag the other
  pages too.
- Each clause is dropped when its count is zero, per the `Structures` ruling in
  the same module: a clause that always appears is a disclaimer rather than a
  disclosure.

**`Structures::outline_dropped` must stop firing when the carry ran.** It is set
from a bare `/Outlines` key test and prints *That file's bookmarks did not come
across*, which the carry makes false. The shell must suppress it on the
cross-document path whenever `carried > 0`; an engine-side `insert_pages_with`
would set it correctly instead.

### 6. Rule 4 — what gets reported, and where

The carry performs inferences the operator cannot see, and each owes a report:

| inference | report |
|---|---|
| which bookmarks matched the dragged pages | *N bookmarks came across…* |
| which were left behind because their pages stayed | *M bookmarks pointed at pages you did not drag and stayed in `<source>`.* |
| which could not be expressed at all (remote, named-undefined, unmapped) | *K bookmarks opened another file or a destination this file does not define, and could not be carried.* |
| a heading arrived without its destination because its own page stayed | *L headings came across without their own page — they group the sheets that arrived; clicking them goes nowhere.* |
| the source outline was truncated by `read_outline`'s guard rails | *That document's bookmark list is larger than pdfcer reads, so this carried only the part it can see.* |

Every clause is dropped at zero. `OutlineDiagnostics::is_faithful()` is the
single question for the last one, and `read_outline`'s contract is that a
truncated tree must be presented as truncated.

**Where:** the status-row edit disclosure, via
`super::record_edit_disclosure(Some(EditDisclosure { epoch, notes }))` in
`app/actions/disclosure.rs`, as the move arm already does. `pdfcer-gui-statusbar` names
this lane as rule 4 — what a move or a delete had to change. Not a badge on a
page, not a modal, not a Bookmarks-panel decoration.

**Epoch:** the target's. `pdfcer_gui_statusbar` draws only the active document's
disclosure, and the target is the document on screen.

**Order:** what happened before what it cost — the carry's sentence first, then
the leftovers, then the source's dangling report on a move. That is the
application-wide shape the arm already states.

**One live wording defect this exposes.** On a Shift-drag the operator sees, on
the *target's* status row, *3 bookmarks now point at pages that are no longer in
this document* — where "this document" means the source. With the carry shipped
the target will also be gaining bookmarks in the same breath, and the two
sentences will read as contradicting each other. The sentence needs a
source-naming variant for the move path — *…no longer in `<source>`* — and that
variant is required by this change, not optional.

### 7. What will bite

1. **`paste_outline_item` refuses the whole paste above half `MAX_UNDO_DEPTH`
   items**, with `SelectionTooLargeForOneUndo`. Dragging fifty pages out of a
   densely bookmarked manual can trip it. The decline path is candidate 3 —
   carry nothing, say why, in words that name the limit.
2. **`add_outline_item` refuses on an encrypted or certified target**, and so
   does `paste_outline_item` through it — but `insert_pages` has already
   committed by then. The pages land and the bookmarks do not, so the decline
   must be caught and reported, never allowed to unwind the insert.
3. **`Destination::Named` is a trap.** A carried `Named` destination is refused
   by `add_outline_item` with `NamedDestinationNotFound` unless the key is
   defined in the target first, and `insert_pages` does not carry `/Dests` —
   only `merge_document` does, via `merge_named_destinations`. **Every `Named`
   destination is unresolvable on this path.** Route them to `destination: None`
   plus `report.unresolvable` rather than letting the paste refuse.
4. **Truncation.** A hostile or merely enormous `/Next` chain is capped at
   `MAX_OUTLINE_ITEMS`. Carrying a truncated tree silently is precisely the
   rule-4 violation `read_outline`'s contract warns about.
5. **Do not reach for `merge_outline` for a page subset.** It imports the outline
   dictionaries verbatim through `import_object`, which follows `/Dest`
   references; on a subset, a bookmark pointing at an undragged page would drag
   that page's object into the target as a loose object. It is safe for merge
   only because merge takes every page.
6. **The source's `is_modified` guarantee must not change.** The arm promises
   that on a copy nothing is written to the source and nothing is read out of it
   destructively — the whole reason the gesture is safe to try. `carried_outline`
   reads through `&DocumentView` only. Candidate 4 would break this promise on
   the move path, which is a second reason it is the operator's call.
7. **`/Count` arithmetic in the target.** `add_outline_item` maintains `/Count`
   up the chain and opens a leaf parent that gains a child. Pasting at
   `LastChild { parent: None }` touches only the root, which is the least
   surprising place for it — but a target whose root `/Count` was already wrong
   in the file will now be wrong by a different amount. Not a regression; worth
   knowing.
8. **The Bookmarks panel's own cached tree.** A paste raised from the
   cross-document arm rather than from the panel may not refresh it. Establish
   that before the check is written, or the check will pass against a stale
   panel.

### 8. The driven check owed

The existing cross-document drag check is `tools/ui-verify-pages/src/checks/page_drag_between_documents.rs`,
registered in the pages family's `checks/mod.rs` and the bin's `checks/roster.rs` as two instances,
`PageDraggedBetweenDocuments::COPY` and `::MOVE`, whose `fn name` returns
`a_page_dragged_between_documents_is_copied` and
`a_shift_drag_between_documents_moves_the_pages`. For the current check count,
run `ui-verify --list | grep -cE '^  [a-z0-9_]+$'` (the check names it prints; the checks live in several crates).

**New file:** `tools/ui-verify-pages/src/checks/page_drag_carries_bookmarks.rs`,
three `const` instances on one struct following the `COPY` / `MOVE` pattern,
added to the pages family's `checks/mod.rs` and the bin's `checks/roster.rs`.

**Fixture:** a source document with five pages and a three-level outline —
`Chapter One` (destination page 1) over `Section A` (page 2), `Section B`
(page 3), `Section C` (page 4), plus `Appendix` (page 5); a target document with
two pages, in two variants, one with no outline and one with a bookmark of its
own. Whether `tools/ui-verify-core/src/fixture.rs` can author an outlined fixture is
not established; it may need building.

| check | assertion, on dragging source page 3 into the target between its two sheets |
|---|---|
| `a_page_dragged_between_documents_brings_its_bookmark` | the target's Bookmarks panel gains `Chapter One` over `Section B`; `Section B`'s destination resolves to the target's page 2, the landing index, not page 3; the status row carries the carried-count clause |
| `a_bookmark_for_a_page_left_behind_stays_behind` | the target's panel does not contain `Section A`, `Section C` or `Appendix`; the status row states how many stayed behind and names the source |
| `a_chapter_heading_whose_page_stayed_arrives_as_a_heading` | `Chapter One` is present in the target and expands, and clicking it does not navigate, its own page 1 having stayed; the status row carries the heading-without-its-page clause |

Each also asserts the source's page count and bookmark count are unchanged on
the copy drag, and, on a Shift variant, that the dangling-bookmark sentence names
the source rather than saying "this document".

The existing check's header documents the four mechanisms no unit test can
reach; cite it rather than restate it, and add the fifth: **the outline carry
reads a document that is not on screen, through a borrow that exists only for
the duration of the drop.**

### 9. What needs the operator's decision

1. **Approve the rule as stated in §4** — candidate 2: carry matching entries,
   keep ancestor headings as destination-less containers, drop the rest and
   count them. It is the rule pdfcer already applies to Extract and Split.
2. **Should a Shift-drag also clean up the source's now-dangling bookmarks
   (candidate 4)?** Recommendation: no, not in this change. It adds a third undo
   entry to the gesture with the weakest undo story in the application, and it
   deletes from a document the operator is not looking at. If yes, take the
   narrow form — leaf entries only, containers untouched.
3. **Where the carried bookmarks land.** Recommendation: appended after the
   target's own top-level bookmarks, matching merge. The alternative — inserting
   them at the position corresponding to where the pages landed — reads better on
   paper and requires deciding what "corresponding" means when the target's
   outline order and page order disagree, which they frequently do.
4. **The dangling-bookmark sentence must start naming the source document.**
   This is a wording fix the change forces; it alters an existing shipped
   sentence and so needs sign-off.

---

## O183 — the nine-part ce-dimension request

**Rule 15 governs every line below.** A **ce dimension** is one pdfcer authors —
a `/Line` (or `/Polygon` / `/PolyLine`) annotation with `/IT /LineDimension`, a
baked `/AP`, and a `/PieceInfo /pdfcer` sidecar carrying its measurement model.
A **pdf dimension** is CAD-exported page content pdfcer reads and must not
silently alter. O183 is entirely about ce dimensions. No fix here touches page
content; anything that did would be a defect, not a feature.

**Six of the nine are already built.** The dominant failure is not missing
capability — it is that a click on a ce dimension opens the comment window
instead of leading the operator to the Properties panel where all of this
already lives. Item 7 is the keystone: a small addition at one gate, and closing
it makes items 2, 4, 8a and 9 stop being complaints without writing a single new
control. Item 1 is half-true and its real defect is narrower than reported.
Item 3 is true and is a recorded decision, not a gap. Item 5 is a genuine scope
question with a partial answer in the engine. Item 6 is half-shipped: the live
preview exists on both create and move, the text-versus-line disclosure does
not. Item 8 is half-shipped: radius-versus-diameter ships; leader location,
leader style and centre mark are absent from the engine and need a hand-off.

### 1. "Units cannot be changed after creation" — partly false, with a different defect underneath

**Unit is changeable on an existing ce-dimension group.** The control is
`egui::ComboBox::from_id_salt("dimension-group-unit")` in
`pdfcer-gui-measure/src/dimension_groups/mod.rs`, populated from `Unit::all()`, raising
`Action::Dimension(DimensionAction::SetGroupScale { group, scale, format })`.
The group's scale is carried through unchanged — `set_group_scale` takes both,
and passing anything but the group's own scale would recalibrate the drawing
while the operator was only changing a unit. The action reaches
`session.set_group_scale(group, scale, format)` in `pdfcer_gui_measure::actions` (the module `groupverbs`).

**The real defect is the fraction mode.** The unit combo passes
`format: unit.default_format()`. The argument for that is sound — a
`NumberFormat` is a unit *and* how its fractional part is written, and carrying
eighths across a change to millimetres would produce a format nobody's drawing
uses — but the consequence is the report: an operator who has set
inches-in-sixteenths and then changes the unit loses the sixteenths, and there
is **no fraction or precision control anywhere on an existing group** to put it
back.

The only `fraction_combo` in the shell is in the Set-scale dialog
(`pdfcer-gui-measure/src/scale_dialog.rs`), fed by `const FRACTIONS` in the same file — Decimal 0/1/2/3
and Fraction 8/16/32 — committed through `DimensionAction::SetGroupScale`. The
dimension-groups panel's rows are unit, scale and drafting standard, plus
rename/delete in `pdfcer-gui-measure/src/dimension_groups/identity.rs`, and draw-into. There is
no fraction row.

The engine has no objection: `set_group_scale` takes a whole
`NumberFormat { unit, fraction, decimal_marker }`
(`pdfcer-core/src/dimension/units.rs`), so a fraction picker on an existing group
is purely a shell addition. The engine's feature table records that the unit is
writable only as a side effect of `set_group_scale`, which is the sanctioned
route rather than a hole.

**Class:** shipped-but-undiscoverable for the unit half; present in the engine
and unexposed in the shell for the fraction half.

**Fix, shell only.**

1. Add a fraction/precision row to `pdfcer-gui-measure/src/dimension_groups/mod.rs` beside the
   unit combo, reusing `pdfcer-gui-measure/src/scale_dialog.rs`'s `FRACTIONS` rather than inventing a
   second list.
2. When the unit combo changes, keep the operator's fraction mode if it is
   coherent with the new unit; otherwise fall to `default_format()` **and say so
   in the panel**. Rule 4: the substitution must be visible.
3. Per-ce-dimension precision already exists and overrides this
   (`crates/pdfcer-gui-properties/src/dimensionoverrides.rs`), so the group row is the default,
   not the only control.

**Driven checks owed:** `an_existing_group_offers_a_fraction_control`,
`changing_a_group_unit_discloses_a_fraction_it_could_not_keep`.

### 2. "The per-dimension override does nothing" — false as a capability claim; it is masked by item 7

All eleven cascade properties are drawn on the per-ce-dimension surface, by
`pub fn show(ui, group, overrides) -> bool` in
`crates/pdfcer-gui-properties/src/dimensionoverrides.rs`: unit, fraction/precision, decimal
marker, drafting standard, text height, line width, arrow length, arrow form,
colour, tolerance, tolerance precision. A test asserts the set is complete —
`const DRAWN: [&str; 11]` and `fn no_property_of_the_cascade_is_left_without_a_row`,
checked against the engine's
`StyleProvenance::each() -> [(&'static str, StyleSource); 11]`.

The action path is whole: `pdfcer-gui-properties/src/dimension/mod.rs` reads
`record.style`, calls `overrides::show`, and on a validated change raises
`DimensionAction::SetStyle { dimension, style }`; `pdfcer_gui_measure::actions`
routes it to `session.set_dimension_style`, wrapped in
`super::apply::vector_edit(doc, "set-dimension-style", 0, 1, ..)`. The panel is
drawn, not dead code — `panels/properties/mod.rs` calls `pdfcer_gui_properties::dimension::section` and
feeds its return into `something_drew`.

**Why the operator sees nothing.** Two candidates, both addressed elsewhere in
this survey rather than by building anything here:

1. **Item 7 masks it.** The click pops the comment window. The click also
   selects — the popup consumes nothing — so the Properties section *is*
   populated on the same click; the operator's attention is taken by the window
   that appeared on top of the canvas.
2. **Provenance can read as nothing happening.** `StyleSource::follows_group()`
   returns `true` for **both** `Factory` and `Group`, which the shell's own
   header flags as the easy thing to get wrong. A row whose checkbox is ticked
   but whose resolved value equals the inherited one draws identically. This is
   a hypothesis, not a measured defect; drive it before closing.

**One structural note that reads as a bug and is not one.** `unit`, `fraction`,
`decimal_marker` and `standard` have concrete fields on `Group` rather than
`Option`s, so their provenance can only ever be `Group` or `Dimension`, never
`Factory`, and the panel never prints a factory sentence for those four. That is
deliberate: saying "factory" for them would be a lie an operator could act on.

**Class:** shipped and undiscoverable. A discoverability fix is still owed, and
the cheapest one is item 7.

**Driven check owed:** `a_unit_override_on_one_ce_dimension_changes_what_is_drawn`.

### 3. "Tolerance is missing from the group entirely" — true, and it is a written decision

The engine supports it: `GroupStyle` (`pdfcer-core/src/dimension/style.rs`)
carries seven `Option` fields, of which two are `tolerance` and
`tolerance_places`.

The shell deliberately does not draw them. `pdfcer-gui-measure/src/dimension_groups/style.rs`
draws only the other five and carries a section arguing the case: a tolerance is
a statement about one manufactured feature, and two holes on the same drawing
routinely carry different ones even though they share the drawing's units and
precision. So tolerance belongs on the per-ce-dimension surface, where it is
drawn, and a second control at group tier would invite an operator to set a
default that almost every member then overrides — the shape that makes the
moving-count read as no change on screen on nearly every press. It is reachable
from the CLI for the drawing that genuinely wants one.

That moving-count is real: `fn will_move` in the same file computes how many
members a group-tier change visibly moves, and the panel shows it per press.

**Class:** present in the engine, deliberately unexposed. This is an
operator's-decision item, not a bug and not a hand-off. If the decision is
overruled, the work is small — a tolerance row and a tolerance-precision row in
`pdfcer-gui-measure/src/dimension_groups/style.rs` using the existing
`pdfcer-gui-properties/src/tolerance.rs` editor, routed through
`DimensionAction::SetGroupStyle` to `session.set_group_style`.

**The counter-argument is answerable.** SolidWorks carries a document-level
tolerance default, and the standing position is that SolidWorks is the floor, not
the ceiling. The shell's objection is not that a group default is wrong but that
it reads as a no-op press — which is a disclosure problem, and the panel already
solves disclosure problems the same way everywhere else: show the count of
members that will change, including when it is zero, and say why it is zero.

**Driven check owed:** `a_group_tolerance_default_reports_how_many_members_take_it`.

### 4. "Tolerance does not work on the override either" — false; same mask as item 2

`crates/pdfcer-gui-properties/src/dimensionoverrides.rs` draws the tolerance row
(`valid &= super::tolerance::show(ui, value, unit)`) and the tolerance-precision
row. `pdfcer-gui-properties/src/tolerance.rs` provides
`pub fn show(ui, value, unit) -> bool`, `const FORMS: [Tolerance; 7]`, a drag
speed constant, `fn same_form` and `fn reshape`. It renders fields, not a
specimen: the label is never previewed by concatenation, because a limit
tolerance suppresses the nominal and only `author_dimension` knows the exact
baked string.

**It raises nothing until it validates.** `overrides::show` returns `valid`, and
`pdfcer-gui-properties/src/dimension/mod.rs` pushes `SetStyle` only when
`valid && next != record.style`. An inverted limit pair is refused with the
engine's own sentence through `text/panels/dimension.rs`'s `tolerance_refused`,
with `tolerance_unit_note` carrying the note that tolerance values are in the
**displayed unit**, not points.

`Some(Tolerance::None)` is not `None`: the first is an override saying this ce
dimension carries no tolerance, the second is inherit. The checkbox is the
difference and both are legitimate states.

**Class:** shipped and undiscoverable. Closing item 7 closes this.

**Driven check owed:** `a_symmetric_tolerance_typed_on_one_ce_dimension_is_drawn`.

### 5. "Tolerance control is thinner than SolidWorks'" — the scope question

Do not promise anything here until SolidWorks is measured.

`pdfcer-core/src/dimension/tolerance.rs` implements seven of `swTolType_e`'s
thirteen forms: none, basic (boxed), bilateral/deviation, limit, symmetric, min,
max.

| SolidWorks form | Status | Reason recorded in the engine |
|---|---|---|
| `swTolFIT`, `swTolFITWITHTOL`, `swTolFITTOLONLY` | not implemented | ISO 286 fit classes; the reference RAG's class list is flagged unverified, and a wrong `H7/g6` deviation is a manufacturing defect |
| `swTolBLOCK`, `swTolGeneral` | not implemented | need a general-tolerance table pdfcer does not have |
| `swTolMETRIC` | not implemented | shares enum value 7 with `swTolFIT`; cannot be distinguished |

Item by item against what was asked:

| asked for | state |
|---|---|
| bilateral | shipped, as the deviation form |
| limit | shipped — and it suppresses the nominal; never preview a limit label by concatenation |
| symmetric | shipped |
| min / max | shipped |
| fit | not built; blocked on an unverified ISO 286 table |
| precision per side | not built, and it is a data-model change, not a control — there is exactly one `tolerance_places`, on `GroupStyle` and on `StyleOverrides`, where SolidWorks carries upper and lower precision independently |

**What must be measured in SolidWorks before any promise:**

1. Does SolidWorks let the upper and lower tolerance carry different decimal
   places on the same dimension, or is that only true across the two fields of a
   limit display? This decides whether "precision per side" is one new field or a
   twelfth cascade property, with everything that implies — `StyleOverrides` is
   eleven fields and a test counts them.
2. Which fit-class table does the shop use: ISO 286-2, ANSI B4.1, or a house
   table? A sourced table turns three tolerance forms from blocked into a day of
   typing.
3. Is block/general tolerance a per-dimension property in this workflow, or a
   title-block note?

Until those are answered this item has no estimate. It is the only item in O183
with no tranche, and the engine's refusal to guess is the right refusal.

### 6. "No live preview when creating or moving, and no way to tell TEXT from LINE" — first half false, second half real

**The preview ships, on create and on move, drawn by the same function that
draws the committed article.** `pdfcer-gui-measure/src/dimdrag.rs` states the rule: the segments
come from `measure::pick::dimension_preview_segments`, the same function a
committed dimension is drawn from.

- Create: `pdfcer-gui-measure/src/measure/pick.rs` — `pub fn placing_preview(&self, p: Point) -> Option<DimensionKind>`
  and `pub fn dimension_preview_segments(kind: &DimensionKind) -> Vec<(Point, Point)>`;
  wired from `pdfcer-gui-measure/src/measure/mod.rs` for the scale/line, linear and remaining
  tools, with the `Preview` struct and `pub(super) fn preview` in the same
  module. Asserted by the unit test
  `the_placing_preview_is_exactly_what_the_placing_click_authors`.
- Move and drag: `pdfcer-gui-measure/src/dimdrag.rs` returns
  `Some(dimension_preview_segments(&moved))` every frame that is not the
  committing frame. Nothing is previewed on the committing frame: the annotation
  is about to be regenerated and drawn for real, and a preview left over it would
  be a second copy of the same line, one frame stale. A vertex drag
  (`pub fn drag_vertex`) uses the same function plus a snap marker, and
  `pub fn annot_shapes` supplies the shapes for a selected ce dimension from the
  same segment source.
- Painted through `crates/pdfcer-gui-canvas/src/painting.rs`'s
  `pub dimension_preview: Option<&'a [(Point, Point)]>`, fed from
  `crates/pdfcer-gui-canvas/src/interact.rs`, stored in `crates/pdfcer-gui-canvas/src/previews.rs` and `crates/pdfcer-gui-canvas/src/dragroute.rs`.

**The second half is real: nothing says whether the text or the line is being
dragged.**

- **There is one grab box and it is the whole `/Rect`.** `pdfcer-gui-measure/src/dimdrag.rs`'s
  `pub fn grab_box` returns `map.rect_to_screen(annot.outline)` — label and lines
  together.
- **One drag moves both.** The commit pushes
  `DimensionAction::Place { dimension, offset, text_along }`: `offset` is the
  standoff perpendicular to the measured axis, `text_along` is where the label
  sits along the dimension line, and both are set from one gesture. This is
  `place_dimension`, the value-preserving verb, distinct from `move_dimension`,
  which translates the measured points.
- **The label is deliberately excluded from the selection shapes.**
  `annot_shapes`' doc says a dimension is selected by its lines, and that if that
  proves too strict in use, the fix is to ask the engine for the label's box
  rather than to guess one in the shell. That sentence is the hand-off this
  requirement needs.
- **No distinct cursor exists.** `crates/pdfcer-gui-chrome/src/cursor.rs` gives custom shapes only to
  Crosshair and Text/Ibeam; `crates/pdfcer-gui-canvas/src/tool/arm.rs` maps `DragKind` to `CursorIcon`
  with `Move`, `Rotate` and `MarkupVertex` all to `Grabbing` and `TextSelect` to
  `Text`. There is no ce-dimension-label case.
- `pdfcer-gui-measure/src/dimdrag.rs`'s header records that the label drag itself failed twice
  before it worked, so this surface is harder than it looks.

**Class: split.**

- **Shell-only and cheap:** two cursors or two hover highlights — the dimension
  line lit one way, the label anchor another. This is a pre-commit affordance
  Rule 4 welcomes; it changes no document state.
- **Engine-dependent:** the shell does not know the label's box. `annot.outline`
  is the whole `/Rect`. To highlight or hit-test the label region the shell must
  ask the engine for its rectangle, and guessing is forbidden.

**The intermediate that needs nothing from the engine is two grips rather than
two highlights.** Drag the dimension line to set `offset`; drag a small handle at
the label anchor to set `text_along`. The anchor position is derivable from
`text_along` and the measured axis, both of which the shell holds. Per R9, if the
label handle cannot be honoured for a kind — a circular ce dimension has no axis
to slide along, and `place_dimension` refuses it by name — the handle is **not
drawn**, never greyed.

**Driven checks owed:** `hovering_a_ce_dimension_line_says_it_is_the_line`,
`hovering_a_ce_dimension_label_says_it_is_the_label`,
`the_label_handle_moves_the_label_and_not_the_line`.

### 7. "Clicking a ce dimension pops the comment box" — the keystone

**True, root cause measured, and it is a small addition at one gate.**

1. **Every ce dimension is authored with a non-empty `/Contents`.**
   `pdfcer-core/src/dimension/author.rs` inserts the printed measurement as
   `/Contents`, and it is never empty. The dict shape is documented in the same
   module: `/Type /Annot /Subtype /Line /IT /LineDimension /Rect /L /C /Contents`.
2. **The popup's has-anything-to-say gate therefore always passes.**
   `notepopupmodel.rs` in `pdfcer-gui-base`:
   ```rust
   pub fn has_something_to_read(note: &NoteView) -> bool {
       if matches!(note.subtype.as_str(), "Text" | "FreeText") { return true; }
       note.contents.as_deref().is_some_and(|c| !c.trim().is_empty())
   }
   ```
   A ce dimension is `/Line`, so it falls to the second clause, and its
   `/Contents` is the label. The clause is always true.
3. **`clicked_on` toggles the window on that gate and nothing else.**
   `crates/pdfcer-gui-canvas/src/notepopup/mod.rs`'s `pub fn clicked_on(ctx, doc, page_index, point, map) -> Option<ObjId>`
   returns `None` only when `!model::has_something_to_read(note)`, and toggles
   immediately after — toggle, not open.
4. **The popup sits above the click ladder and consumes nothing.**
   `crates/pdfcer-gui-canvas/src/clicking.rs` is the single call site and says so. Selection still
   happens on the same click, so the Properties panel *is* populated; the popup
   merely competes for attention, and nothing has to be re-plumbed. The separate
   `annot_hit` is gated on `caps.author_markup`; `clicked_on` deliberately
   repeats the hit test so Read mode still opens notes.
5. **The popup already knows about ce dimensions.** `crates/pdfcer-gui-canvas/src/notepopup/mod.rs`
   carries `is_ce_dimension: bool` on the per-frame context — decided once per
   frame in `show`, never per popup — populated from
   `crate::panels::comments::model::ce_dimension_annots(&doc.session)`, which
   walks `dimension_model().dimensions()` and collects each `d.annot`, and it has
   bespoke ce-dimension heading and caption wording. The model's header is
   explicit that Rule 15 applies: a ce dimension is a `/Line` and it is not
   excluded there.
6. The empty-popup case was closed earlier by adding the gate that exists today.
   The ce-dimension case was seen and left in on purpose. O183 overrules that.

**The fix — shell-only, at the gate.** `clicked_on` already takes `doc`, so it
can reach the sidecar set the way `show` does:

- compute `panels::comments::model::ce_dimension_annots(&doc.session)` once per
  *click*, not per frame — `clicked_on` runs on press only, and its own cost note
  already budgets one `/Annots` walk per click;
- if the note is a ce dimension **and** the preference says do not pop, return
  `None`, so the press falls through to selection alone.

`ce_dimension_annots` deserializes the `/PieceInfo` sidecar and is bounded by the
number of ce dimensions; it is called once per frame by `panels::comments::body`,
never per row. One extra deserialization per click is acceptable; per frame would
not be. **There is no cheaper test available:** `NoteView` carries
`id, subtype, contents, author, modified, anchor, popup, authored_open, locked,
in_reply_to` and does **not** expose `/IT`, so the subtype marker cannot be read
off it. The fix stands on the once-per-click sidecar walk.

**The preference, which does not exist today.** `measuring.rs` (in `pdfcer-gui-settings`)
exposes exactly one function, `pub fn parallel(ui, draft)`. Its header says the
group exists rather than folding into Pages and printing because dimensioning is
a growing subject with an obvious next tenant — which is this preference's
invitation. That header also applies Rule 15 to operator-facing copy, saying
"new dimensions you draw" rather than the bare word; the new setting's wording
must do the same. `app/prefs/` carries no popup key. the `pdfcer_gui_settings` crate has a
`comments` module the setting could live in, but `measuring` is the
symptom-driven home: *my dimension opens a comment box* is a dimensioning
symptom.

**Which way the default goes.** Recommendation: default off — a ce-dimension
click does not pop. The popup's caption for a ce dimension is descriptive text
about a measurement; the operator's editing controls are in Properties, which
the same click already populates. The setting then exists for whoever wants the
old behaviour, which is the direction that does not need a second complaint to
discover.

**Class:** shipped and undiscoverable, plus a small deletion. The
highest-return, lowest-cost item in O183, and the one that makes items 2, 4, 8a
and 9 stop being complaints.

**Driven checks owed:**
`clicking_a_ce_dimension_does_not_open_the_comment_window`,
`clicking_a_cloud_with_a_comment_still_opens_it`,
`clicking_a_ce_dimension_selects_it_and_fills_the_properties_panel`,
`the_comment_window_on_a_ce_dimension_can_be_turned_back_on`.

### 8. "Radius ce dimensions have no controls at all" — two shipped, two absent

**8a. Radius versus diameter is shipped.** `pdfcer-gui-properties/src/dimension/mod.rs`
draws `display_toggle`, a radio pair raising
`DimensionAction::SetDisplay { dimension, show_diameter }` under the region
constant `REGION_DISPLAY = "properties.dimension.display"`; the measured readout
comes from `model.display(record.id)`, the one producer, and
`NO_SCALE_DISCLOSURE` is carried verbatim. `pdfcer_gui_measure::actions` routes it
to `session.set_dimension_display(dimension, show_diameter)`, and the engine's
feature table marks switching a placed circular dimension between radius and
diameter as `core [x] cli [x] gui [x]`. **Class: undiscoverable**, the same mask
as items 2, 4 and 9.

**8b. Leader location, leader style and centre mark are absent from the engine.**
In `pdfcer-core/src/dimension/`:

- `fn draw_circular` in `author.rs` authors a fitted circle outline (four kappa
  cubics), **one** radius leader from centre to rim, and **one** arrowhead at the
  rim. There is no parameter for which side the leader leaves on, no enum for
  leader style, and no centre mark drawn at all.
- `fn leader_endpoints` is the only leader geometry in the module;
  `fn draw_angular` is its angular sibling.
- Grepping the whole `dimension/` directory for
  `center_mark|centre_mark|CenterMark|Leader` returns no type, no field, no
  variant. There is nothing to expose.
- `ENGINE_BACKLOG.md` has no row for centre marks or leader style. This is a new
  hand-off, not an existing one.

**Class: absent from the engine.** Hand-off A below, not filed.

**Driven checks owed, for after the engine ships it:**
`a_radius_ce_dimension_offers_a_leader_side`,
`a_radius_ce_dimension_offers_a_centre_mark`.

### 9. "Arrow display is not controllable" — false; it is controllable on both tiers

- **Engine:** `pub enum ArrowForm { Filled, Open, Slash, Dot, None }` in
  `pdfcer-core/src/dimension/style.rs`, mapped in the file header to `swCLOSED`,
  `swOPEN`, `swSLASH`, `swDOT`, `swNO_ARROWHEAD`. Arrow length is a separate
  property: `GroupStyle::arrow_length`, `StyleOverrides::arrow_form` and
  `::arrow_length`.
- **Per ce dimension:** the arrow-form combo and arrow-length row in
  `crates/pdfcer-gui-properties/src/dimensionoverrides.rs`, named through
  `crate::text::dimension_groups::arrow_form_name`.
- **Per group:** the arrow-form row in `pdfcer-gui-measure/src/dimension_groups/style.rs`, one of
  the seven `GroupStyle` properties the panel draws, with the members-will-move
  count from `fn will_move`.

**Class:** shipped and undiscoverable. Closing item 7 closes this.

**If "arrow display" meant something narrower** — first arrowhead versus second
independently, or arrows-inside versus arrows-outside, both of which SolidWorks
carries — **that is not built at any level.** Nothing in `style.rs` or
`author.rs` distinguishes the two ends. That would be a third engine hand-off,
not a shell row.

**Driven check owed:** `changing_the_arrow_form_on_a_group_redraws_its_members`.

### 10. Tranches, ordered by operator-visible return per unit of work

| Tranche | Contents | Size | Why it is here |
|---|---|---|---|
| T1 — stop the comment box | Item 7: the ce-dimension arm in `clicked_on`'s gate, the preference in `measuring.rs` (in `pdfcer-gui-settings`), one key in `app/prefs/` | half a day | The single highest return. It makes items 2, 4, 8a and 9 stop being complaints, because it stops hiding the panel they all live in. Four of nine, closed by one gate. |
| T2 — say where the controls are | Pure discoverability: on selecting a ce dimension make the Properties section visibly the place — expand it by default, and if the panel is closed surface a one-line affordance pointing at it. No new control, no engine call. | half a day | T1 removes the distraction; T2 supplies the direction. They ship together — T1 alone is a subtraction. |
| T3 — fractions on an existing group | Item 1's real defect: a fraction/precision row beside the unit combo, reusing `pdfcer-gui-measure/src/scale_dialog.rs`'s `FRACTIONS`, and disclosure of a fraction mode that could not survive a unit change | one day | Genuinely missing, cheap, shell only, and the half of item 1 that is true. |
| T4 — two grips, not one | Item 6's second half, the free part: a distinct grip and cursor for the label anchor versus the dimension line, so `text_along` and `offset` are separately draggable | two to three days | The disclosure Rule 4 wants, built from geometry the shell already holds. No engine dependency. |
| T5 — group-tier tolerance | Item 3, if the recorded decision is overruled: two rows in `pdfcer-gui-measure/src/dimension_groups/style.rs` through the existing tolerance editor and `SetGroupStyle`, with the members-will-move count saying when it is a no-op and why | one day | Small because both the engine field and the editor exist. Gated on a decision, not on work. |
| T6 — label box from the engine | Item 6's engine half, hand-off B: a read verb returning the label rectangle, so the label can be highlighted rather than merely gripped | a week, mostly waiting on the engine | Only worth doing if T4 proves insufficient in use. It is the sanctioned fix; guessing the box is forbidden. |
| T7 — radius leaders and centre marks | Item 8b, hand-off A: leader side, a leader-style enum, and a centre-mark model in the engine first, then a shell section | a week minimum in the engine, then two to three days in the shell | Genuinely new capability with no engine substrate. The largest real work in O183 and the only class-(b) item. |

Item 5 has no tranche and no estimate: it is blocked on a SolidWorks
measurement, and promising anything before it would be promising an unverified
ISO 286 table into a manufacturing drawing.

**If only one thing ships: T1 and T2 together, in one day.** They close or
unmask five of the nine. T1, T2, T3 and T5 are day-scale; T4 is a few days; T6
and T7 are week-scale, and both are week-scale because of the engine, not the
shell.

### 11. What needs an engine change — drafted, not filed

Written in the shape `ENGINE_BACKLOG.md` uses. Not added to it. Filing is the
operator's call.

**Hand-off A — radius/diameter ce dimensions: leader control and centre marks.**
Three properties `draw_circular` has no substrate for:

1. **Leader location / side.** `draw_circular` draws exactly one leader, centre
   to rim, on a side the caller cannot choose. SolidWorks lets the leader leave
   on any side and lets the text sit inside the circle, outside it, or beyond a
   broken/shouldered leader. Needs a parameter — an angle, or a side/placement
   enum — on the circular kind, persisted in the `/PieceInfo` sidecar, honoured
   by `draw_circular`, and readable back.
2. **Leader style.** There is no enum. SolidWorks carries a set of leader glyphs
   (straight, bent/jogged, underlined/shouldered). Needs a `LeaderForm` enum
   alongside `ArrowForm`, most naturally as a **twelfth cascade property** so it
   inherits factory to group to ce dimension like every other one. That means
   extending `StyleOverrides` (eleven fields, with a `count()`), `GroupStyle`,
   and `StyleProvenance::each()`.
3. **Centre mark.** Nothing in `dimension/` mentions one. Needs a
   `CentreMark { shown, form, size }` model and drawing code in `draw_circular`.
   SolidWorks' forms are cross, cross-with-centrelines, and dashed centrelines;
   size is a document property there, which argues for the group tier.

**Why the shell cannot do it.** All three are drawn geometry inside the baked
`/AP`. The shell never authors a ce dimension's appearance — the engine does, and
`author_dimension` returning the exact baked article is the invariant that keeps
preview and commit identical. A shell-side centre mark would be a fourth thing
on screen that the document does not contain.

**Cascade note.** If leader style becomes the twelfth property, the shell change
is mechanical: `overrides.rs`'s `no_property_of_the_cascade_is_left_without_a_row`
test fails against `DRAWN: [&str; 11]` until the row is added — exactly the right
failure.

**Rule 15 check.** All of this authors ce dimensions. Nothing here reads,
rewrites or re-bakes a pdf dimension from a CAD export.

**Hand-off B — read a ce dimension's label rectangle.** A read verb returning the
rectangle the label occupies, in page space, for a given ce dimension id,
distinct from the annotation `/Rect`. `grab_box` returns the whole `/Rect`, which
covers label and lines; to hover-highlight or hit-test the label separately the
shell needs its box, and the module forbids guessing one. Read-only, no document
mutation, alongside `dimension_rects`, and derived from the same placement the
`/AP` was baked from so preview and reality cannot disagree. Lower priority than
A: T4 delivers most of item 6's value without it.

### 12. What needs the operator's decision

1. **Item 3 — overrule the recorded no-group-tolerance decision, or leave it?**
   The shell argues a group default would read as a no-op press on nearly every
   drawing. SolidWorks carries a document-level default, and SolidWorks is the
   floor. If parity is wanted, T5 is a day. If the real objection is the no-op
   disclosure, the existing members-will-move count already answers it. This is
   the only "missing" item in O183 that is a decision rather than work.
2. **Item 5 — the three SolidWorks measurements**: precision per side or per
   field of a limit; which fit-class table the shop uses; whether block/general
   tolerance is a per-dimension property or a title-block note. No estimate
   exists until these are answered.
3. **Item 7 — which way the default goes.** Recommended: a ce-dimension click
   does not open the comment window, with a setting to restore it. The
   alternative means the next operator meets the same complaint.
4. **Item 9 — did "arrow display" mean more than form and length?** Form and
   length are controllable on both tiers today. Independent first/second
   arrowhead, and arrows-inside versus arrows-outside, are SolidWorks features
   pdfcer does not have at any level. If those are what was meant, they are a
   third engine hand-off.
5. **Items 2, 4, 8a and 9 — is "undiscoverable" an acceptable close?** These are
   shipped. The position taken here is that a discoverability fix is still owed
   (T1 and T2) and that closing them as "already works" without it would be
   filing a record over a real complaint.

### 13. Open questions that outlive this survey

- **Whether the eleven override rows change the drawn article on the operator's
  own file.** The source path is whole from control to action to engine verb, and
  the engine's feature rows say the panel is reachable — but reaching the verb is
  not the operator seeing the number change. The `follows_group()` Factory-versus-
  Group trap is a live candidate for a row that looks inert. Drive it before
  closing items 2 and 4.
- **Whether the Properties panel is open by default**, and what it takes to find
  it. `panels/properties/mod.rs` calls `pdfcer_gui_properties::dimension::section`; whether the panel is
  visible at the moment of the click is a layout and session-state question. This
  is load-bearing for T2.
- **The ui-spec the overrides panel was built against.** `overrides.rs` and
  `pdfcer-gui-measure/src/dimension_groups/style.rs` both cite it, the latter by clause (§C.11.1),
  but there is no `docs/ui_specs/` directory in this repository and
  `tool-options-dock-and-ce-dimension-properties.md` is not present. The spec is
  cited but absent where the code points, and one of the cited clauses reads as
  direct support for item 3. Find the spec before settling decision 1.
- **Whether any of this behaves differently on a rotated page or inside a
  form-wrapped CAD sheet.** Not in scope for the nine, not established.

### 14. Driven-check names, collected

Lowercase words joined by underscores, no digits.

```
clicking_a_ce_dimension_does_not_open_the_comment_window
clicking_a_cloud_with_a_comment_still_opens_it
clicking_a_ce_dimension_selects_it_and_fills_the_properties_panel
the_comment_window_on_a_ce_dimension_can_be_turned_back_on
an_existing_group_offers_a_fraction_control
changing_a_group_unit_discloses_a_fraction_it_could_not_keep
a_unit_override_on_one_ce_dimension_changes_what_is_drawn
a_symmetric_tolerance_typed_on_one_ce_dimension_is_drawn
a_group_tolerance_default_reports_how_many_members_take_it
changing_the_arrow_form_on_a_group_redraws_its_members
hovering_a_ce_dimension_line_says_it_is_the_line
hovering_a_ce_dimension_label_says_it_is_the_label
the_label_handle_moves_the_label_and_not_the_line
a_radius_ce_dimension_offers_a_leader_side
a_radius_ce_dimension_offers_a_centre_mark
```

---

## The Objects panel re-describes every object on every frame

`summary::describe_object` is called once per visible row with no cache, at two
points inside the row map in `pdfcer-gui-objects/src/lib.rs`, and it counts every anchor
of every subpath — its own doc in `pdfcer-gui-base/src/objectsummary.rs` says so. The cheap
classifier `object_kind`, in the same module, exists precisely because the full
description is not cheap, and it is what the panel's kind census uses instead.

The benchmark CAD sheet carries objects of 4,405, 4,972 and 6,681 anchors, so a
scroll over those rows re-counts them every frame. To re-derive those figures,
open `D:\Dev\pdfTests\ncored-benchmark-cad-drawing.pdf` and read the anchor
counts off the Objects panel rows.

The design owed is a cache keyed by object identity and invalidated on the edit
epoch, with `object_kind` left as the census path either way. The driven check
owed is that scrolling the Objects panel over that sheet holds the frame budget.

---

## The GUI is one crate, and its five largest modules call each other in both directions

### What is true

`crates/pdfcer-gui` is **419,150 lines / 166,188 code lines across 720 files**,
compiled as a single unit. Nothing is over the 1,500-line file limit — the four
largest files sit at 1,486, 1,481, 1,473 and 1,471 — so `check-file-size.sh`
reports a well-factored crate. R2 bounds the file; nothing bounds the crate.

Two costs, and the second is the one that matters.

**The build cost, measured.** A leaf-file edit and a rebuild, both crates
incremental:

| crate | code lines | rebuild |
|---|---|---|
| `egui-shell` | 22,122 | **1.36s** |
| `pdfcer-gui` | 166,188 | **27.6s** (25.0s lib + 2.6s link) |

7.6× the code, 18× the wait. The relationship is superlinear, which is why
subdividing is worth more than the line counts suggest.

**The encapsulation cost.** A crate is Rust's only enforced boundary. One crate
means one boundary, and inside it everything can reach everything. Counting item
declarations by visibility —

```bash
grep -rhoE '^[[:space:]]*pub (fn|struct|enum|trait|const|static|type|mod|union) ' \
  --include='*.rs' crates/pdfcer-gui/src | wc -l          # and again for pub(crate)
```

— gives **5,924 bare `pub` against 322 `pub(crate)`**, in a crate whose sole
external consumer is its own `main.rs`. There is no layer a compiler will defend, so none formed.

### What that permitted, and it is the reason a split is not one commit

Cross-module reference counts, `crate::<module>` paths with comment lines
stripped — `python tools/module-graph.py`, which also prints the cycle list
below and is the only thing worth quoting, because these numbers move:

| module | code | depends on (top) |
|---|---|---|
| `canvas` | 43,977 | `app`:273, `viewer`:82, `text`:54, `panels`:46 |
| `app` | 32,135 | `text`:346, `canvas`:263, `shell`:96, `panels`:77 |
| `text` | 26,025 | `app`:27, `canvas`:24, `redact`:10 |
| `panels` | 23,581 | `app`:192, `canvas`:97, `text`:87, `pagedrag`:16 |
| `dialogs` | 18,977 | `app`:207, `text`:88, `canvas`:25, `sign`:20 |

Those five are 87% of the crate, and **every pair among them is mutually
recursive**: `app`→`canvas` 263 against `canvas`→`app` 273, `app`→`text` 346
against `text`→`app` 27, and so on. The crate as a whole carries **25 mutually
recursive module pairs, `app` in eleven of them**.

**Cargo forbids a dependency cycle between crates.** So no arrangement of these
five into separate crates compiles until the cycles are cut, and cutting them
is the work — the `git mv` afterwards is an afternoon.

The shape of the cycle is the same everywhere: `app` owns `PdfcerApp`, the
drawing modules take `&mut PdfcerApp` because they need the whole of it, and
`app` calls them to draw. State and painting are in one graph.

### The staged plan

**Stage 0 — done.** `incremental = true` on the release profile: 60s → 28s.

**Stage 1 — done.** `diag`, `units`, `secret` and `acrobat` — fan-out zero,
fan-in 16, 6, 4 and 3 — are a `pdfcer-gui-base` crate. The build win was near
zero — the base crate is 3,060 lines, 1,096 of them code — and was never the
point: a crate boundary is an
arrow the compiler enforces, so nothing down there can quietly call back up into
the application, which is the mechanism that produced the cycles above.

Two things it established that Stages 2 and 3 inherit.

**The call sites need not move.** `pdfcer-gui`'s crate root re-exports the four
names, so ~1,200 `crate::diag::…` spellings compile unchanged and the stage was
a handful of files instead of a several-hundred-file mechanical diff. This is not
a softening of the boundary: **the arrow is in the crate graph, not in how a
caller spells a path.** See the scheduling constraint below for what it buys and
for why it will not stretch as far in Stages 2 and 3.

**What silently breaks is the gates, not the code, and every later stage pays it
again.** Fourteen gate scripts hard-code `crates/pdfcer-gui/src` as their scan
root. One names its table file by path and fails loudly; the rest go **vacuously
green** — the subject leaves the root, the detector finds nothing, and a clean
report is indistinguishable from an empty one. Any stage that moves files
re-points those roots and then **falsifies each one against a planted violation
under the new root**. Re-running a re-pointed gate green proves nothing; it was
green while blind. A gate's own `--self-test` usually cannot supply the evidence
either, because it plants into a temp directory and therefore exercises the
scanner rather than the root list — the one part a move does not touch.

Two generated artefacts move with a workspace member and are named in no code
diff: `THIRD_PARTY_LICENSES.md` (`cargo-about` enumerates members, so a new
crate is a new line even when it adds no dependency) and the fold-in runbook's
copy list and manifest edits in `PROJECT_PLAN.md` §7.3.

**Stage 2 — what Stage 1 made acyclic.** `ocr` is in `pdfcer-gui-base`: it
referenced only `units`, which Stage 1 put beneath it. It brings base its first
engine dependency beyond core (`pdfcer-render`, to rasterise the page the
recogniser is shown) and the `ocrs` feature, which `pdfcer-gui` forwards; base
takes it as a default only so it builds and tests alone. `trust` is in base
too, with the wall `clock` it read (standard library only), which `app`
re-exports so `app::clock` still names it. `pagetree` is in base: its one
upward edge was the refusal sentence, so it now returns a `RefusalOrigin` and
`text::pagetree::refusal_sentence` words it. `pagedrag` is in base on the same
split: it returns a `DragPhase` and `text::doctabs::drag_caption` words it.

`redact` and `sign` are in base. `redact` owns `RedactionReach`, which
`app::prefs` re-exports; `sign::suggested_path` takes the filename suffix as an
argument, so its caller in `dialogs` supplies the wording. Base carries a
`signing` feature that `pdfcer-gui` forwards. `redact::sealed` sweeps both
crates' source, since the monopoly it enforces is over every caller, not only
those beneath it.

The settings funnel, `SettingsExt`, is in base: it reads only the engine.
`app::settings` re-exports it and keeps its `syn` sweeps, which walk both
crates for the same reason `redact::sealed` does.

Engine-reach instruments must scan base as well as `pdfcer-gui`, since base
now calls the engine: `check-backlog-verdict-drift.py` and
`security-coverage.py` walk both crates.

`icons` is in base. Its one edge up to `shell` was a test duplicating
`shell::commands::tests`' icon-key check, and its edge to `render` was the
upload ledger, which is now `pressure` in base; `pdfcer_gui_canvas::pressure` keeps the
page-raster recorder and the per-frame GL poll. The glyph-coverage tests sweep
the text catalogue, so they are `text::glyphs`. Base takes `egui-shell` and
`native-gl`.
`stamps` is in base on the `sign` pattern: `Plan::new` takes the default
page name and `folder::suggested_file_name` the fallback stem, so both
wordings stay in `text`. `protect` and `clipboard` hold an `app::state::OpenDoc`
and wait for Stage 3.

**Stage 3 — the one that pays, and the one with real risk.** Cut
`app` ↔ {`canvas`, `text`, `panels`, `dialogs`} by extracting the *state* the
painters need from the *wiring* that calls them, into a crate beneath both. The
target shape is: base → state → {canvas, text, panels, dialogs} as siblings →
a thin top crate that wires and owns `main`.

**The direction is load-bearing and easy to get backwards.** A split only pays
when the big pieces sit at the BOTTOM and their dependents are small: editing a
crate recompiles it and everything above it. Put `canvas` beneath a 32,000-line
`app` and a canvas edit still recompiles `app` — 18× on nothing. The top crate
must end up thin, or Stage 3 buys a directory rearrangement and no seconds.

**Where Stage 3 stands.** `OpenDoc` and every type its fields name are in
`pdfcer-gui-base`, with `prefs`, `clipboard` and `protect`. Behaviour that
must stay in the gui is a `pub(crate)` trait implemented for `OpenDoc`
(`app::settle`'s `ZoomSettle`, `prefetch`'s `Prefetch`): an inherent
`impl` can only live in the defining crate. Test fixtures cross the seam
through the base's `test-fixtures` feature, enabled only from the gui's
`[dev-dependencies]`. Next: the modules `python tools/module-graph.py` shows
reaching only `OpenDoc`; the `text` catalog is done (its remaining
gui-side files are tests that read the app's build or sources). A home that still reaches `app` has an edge to cut first.

**Stage 4 — feature crates, paired with the engine's own cuts.** Stages 1–3
moved code down into `pdfcer-gui-base`, which would otherwise sit over the 40,000-line crate
cap (`check-crate-size.py`) and hold unrelated features. Stage 4 lifts a
feature out of base into its own crate, together with its `text/<feature>`
wording, when the engine splits the matching capability into its own crate
(Pass 801's order: import, page marks, redact, sign, ocr, …).

- **Built: `pdfcer-gui-foundation`, `pdfcer-gui-sign` and `pdfcer-gui-ocr`.**
  The foundation holds `diag`, `secret`, `CommandText` and `units`; the sign
  crate holds the Sign logic and its five wording modules (`archive`,
  `digital_id`, `evidence`, `sign`, `sign_picture`); the OCR crate, paired
  with the engine's `pdfcer-ocr-host`, holds `ocr`, `ocrlayerpref`, the
  `text::ocr*` wording and Recognise text's two option groups (`widgets`).
  Base re-exports each at its old path (the option groups as `ocrwidgets`), so
  no caller changed beyond those two groups' own.
- **Built: `pdfcer-gui-touch`.** Touch scrolling: fling momentum, axis lock, edge clamp and page centring (O481); the core carries only the wiring in `crates/pdfcer-gui-canvas/src/offset.rs`, `crates/pdfcer-gui-canvas/src/input.rs` and `deep.rs`.
- **Built: `pdfcer-gui-readmode`.** Read mode and full screen (O485): their state, the status row and the words; the core carries the wiring.
- **Built: `pdfcer-gui-filedialog`.** The system pickers (O487): rfd on the desktop; on Android every pick named by its seam key, answered on a later frame by re-running the action, command or Browse button that asked, with a Cancel row while the picker is up. A folder pick is a local copy whose new and changed files are copied back.
- **Built: `pdfcer-align` and `pdfcer-gui-align`.** Align and Distribute (O484): the geometry, and the panel with its icons, wording and handles; the core measures the selection and commits the moves.
- **Built: `pdfcer-gui-3d`, paired with the engine's `pdfcer-3d`.** It holds
  the 3D viewer's modules that reach neither `ModelView` nor the app:
  `animate`, `bindings`, `drone`, `figure` (with its `.figure` files),
  `gimbal`, `gpu_lens`, `gpu_uniforms`, `panorama`, `partstree`, `shadow`,
  `stick`, `sundisc`, and the wording
  `text::model3dlens`, `model3dlight`, `model3dmap`, `model3dmeasure`,
  `model3dreadout` and `model3dselect`, which `pdfcer-gui`'s `text`
  re-exports. `pdfcer-gui` takes it behind `3d`; `pdfcer_gui_3d::model3d`
  imports each module at its old path. The window itself, `dialogs/model3d`
  (`ModelView` and its files), is `pdfcer_gui_3d::model3d`, and the assembly
  the assembly half of the old models verbs is `pdfcer_gui_3d::assembly`, the rest `pdfcer_gui_attachments::models`; `pdfcer-gui`
  re-exports both at their old paths (`dialogs::model3d` under `3d`). The
  seams are arguments: `ModelView::open` takes `own_poster` (the app computes
  `has_own_poster`), the close question's `Closing` is `{Tab, Quit}` with the
  path kept in `DialogsState::close_pending`, and `model3d::set_drafting`
  carries the canvas caret to `model3d::composing`. Design:
  `docs/modules/pdfcer-gui-3d/model3d.md`.
- **Built: `pdfcer-gui-print`, paired with the engine's `pdfcer-print`.** It
  holds `printspooler`, `imposition`, `poster`, `sheettext`, `printink`,
  `printregions`, `printpreviewkey`, `printverdicts`, `printgeometry`,
  `printautopaper`, `printposition`, the preset-name rule `presetname`
  (`prefs::printpresets` re-exports it), and the wording `text::print` and
  `text::printmarks`; base re-exports each at its old path. Its `dialog`
  module holds the print dialog's parts that reach neither `PrintDialog` nor
  `OpenDoc` (`finishing`, `permission`, `plates`), which
  `pdfcer_gui_printdialog::print` imports at their old paths. The print
  preferences stay in base's `prefs`, beside every other preference.
- **Built: `pdfcer-gui-printdialog`**, the Print window, the Imposition window
  and Printer's marks (`print`, `printmarks`), beside `pdfcer-gui-print`
  because it depends on base and that crate cannot. `pdfcer-gui` re-exports
  both at `dialogs::`. One seam: Save as PDF asks through
  `print::set_save_picker`, which `PdfcerApp::new` points at
  `pdfcer_gui_files::pick_save_path`. `dialogs::filename` moved to
  `pdfcer-gui-foundation`. Design: `docs/modules/pdfcer-gui-printdialog/print/mod.md`.
- **Built: `pdfcer-gui-signdialog`**, the Sign window, *Sign here*, the
  signature warning on save, Add validation evidence and Add archive
  time-stamp (`sign`, `handsign`, `signature`, `evidence`, `archive`), beside
  `pdfcer-gui-sign` because base depends on that crate. `pdfcer-gui`
  re-exports each at `dialogs::`. The app's file pickers, its scripted-answer
  test and the canvas grip painter reach the windows through `host::Host`,
  supplied once by `dialogs::signhost::HOST`. Design:
  `docs/modules/pdfcer-gui-signdialog/sign.md`.
- **Built: `pdfcer-gui-optimize`**, Save a compacted copy and Format ▸ Make
  pictures smaller: `compact` and its rows (`compact_classes`,
  `compact_compare`, `compact_images`, `compact_profile`, `compact_streams`,
  `compact_target`, `compact_version`), `recompress` and `shrink_images`.
  `pdfcer-gui` re-exports each at `dialogs::`. The settings-profile picker's
  scripted answers reach the app through `host::Host`, supplied once by
  `dialogs::optimizehost::HOST`; the native file dialog is called in place.
  Design: `docs/modules/pdfcer-gui-optimize/dialogs/compact.md`.
- **Built: `pdfcer-gui-ocrdialog`**, Straighten scans and Enlarge scans
  (`deskew`), Recognise text (`ocr`, with `ocr_model`, `ocr_reading` and
  `ocr_phase`), Remove OCR text (`remove_ocr`) and the page-scope radios they
  share (`page_scope`), beside `pdfcer-gui-ocr` because base depends on that
  crate. `pdfcer-gui` re-exports each window at `dialogs::`. The interpreter
  that turns each page is `pdfcer_gui_ocrdialog::deskew`; it reports each turn
  and the run's fold through `pdfcer_gui_ocrdialog::runlog`, which the window
  reads, and that shared log is why it lives beside its dialog. Recognise text's word-list picker (the scripted answer and the native
  dialog) reaches the window through `host::Host`, supplied once by
  `dialogs::ocrhost::HOST`. Design:
  `docs/modules/pdfcer-gui-ocrdialog/dialogs/ocr.md`.
- **Built: `pdfcer-gui-redact`**, Apply redactions (`redact`, with
  `commit`, `gates`, `report` and `staged`) and the off-page census
  (`offpage`). Redaction's model is base's `redact`, so the crate sits beside
  base rather than beside a feature crate. `pdfcer-gui` re-exports both at
  `dialogs::`; the edits they queue (`Action::Redact`) stay in the app's
  funnel. The save picker reaches Apply through `host::Host`, supplied once by
  `dialogs::redacthost::HOST`. Redact outside the region window stays in the app: it
  shares `page_scope` with the OCR windows, and a redaction crate depending on
  the OCR dialog crate would be a wrong edge. Design:
  `docs/modules/pdfcer-gui-redact/dialogs/redact.md`.
- **Built: `pdfcer-gui-forms`**, PDF form fields: the field model the canvas
  fills (`canvas`: widget boxes, the typing focus, the text and choice
  editors, the Tab ring) and the Forms panel (`panel`). `pdfcer-gui`
  re-exports them at `canvas::forms` and `panels::forms`. The app keeps the
  per-frame canvas layer that needs its tools and drawn pages (`overlay`,
  `offer`, the selection, the signature tags, the button looks, the marks)
  and the action dispatch in `app::actions::forms`; the field verbs
  themselves are `actions`, reached through `actions::FieldDoc` and the
  app's `actions::Host`. Seams: the app finds the
  clicked page and calls `canvas::click_at` with a page-space point; `editor`
  takes `(page, PageMapping)` pairs; Tab's scroll-into-view comes through
  `canvas::set_reveal`, which `PdfcerApp::new` points at
  `canvas::minreveal`; the armed group deletion is `panel::armed`, which the
  dispatch writes through `set_armed`. Design: `docs/modules/pdfcer-gui-forms/canvas.md`.
- **Built: `ui-verify-pixels`**, the harness's counterpart cut: the pixel
  oracle (`image`, `png`, `pixels`) and the `geom` and `error` types it
  speaks in, std only. `ui-verify` re-exports each at its old path.
- **`text::ocrmanage` is in `pdfcer-gui-files`** with the other single-feature
  wording that moved out of base.
- **Ready when the engine reaches them:** `redact` and `stamps` read only
  `diag`, `units` and `prefs`, plus the wording that names their refusal
  types. The `prefs` types join the foundation first.
- **Import has no worthwhile counterpart.** The engine's `pdfcer-import`
  matches only the clipboard decoders `clippaste::{dib, page, textbox}` (482
  lines, no crate edges). That is too small to repay a workspace member. The
  rest of the paste path holds `clipboard`, which holds `OpenDoc`.
- **Structure, optimize, sound and vector have no worthwhile counterpart.**
  The engine owns the table finder and the spreadsheet writers; the GUI's
  `tableexport` is 410 lines mapping the operator's choices onto their
  options. Space audit, sound and path decomposition have no GUI module of
  their own.
- **Page marks and attachments wait for Stage 3.** On the GUI side they are
  dialogs (`bates`, `bates_batch`, header and footer, watermark), the
  attachments panel and `app::actions` wiring, all in `pdfcer-gui`. They can
  leave only once `dialogs` and `panels` are cut from `app`.
- **Forms and annotations wait too.** Base's form modules (`form*`, `field*`,
  2,406 lines) reach `canvas`, `dialogs`, `panels` and `entry`. The annotation
  modules (`annot*`) are the editing core that every tool shares.
- **Why the foundation crate exists.** A feature crate cannot depend on base
  while base depends on it. What a feature needs from beneath goes into
  `pdfcer-gui-foundation`; nothing goes there only because it is a leaf.
- **Each new crate is named in five places:** the workspace `members`, base's
  `Cargo.toml` (optional dependency, forwarded feature), the scan roots of the
  source-reading gates (`check-ui-strings`, `check-theme-colors`,
  `check-trace-names`, `check-unit-conversion`, `check-unreachable-refusals`,
  `check-settings-funnel`, and `check-engine-api-drift` if it takes an engine
  crate), `THIRD_PARTY_LICENSES.md`, and the fold-in copy list in
  `PROJECT_PLAN.md`.

- **The size ceiling counts code, and placement is enforced (O482).** `check-crate-size.py` ratchets each crate's production code lines (source outside `#[cfg(test)]` items, comments and blank lines not counted, so trimming comments buys no room). `check-core-placement.py` refuses net production code added to `pdfcer-gui` or `pdfcer-gui-base` outside the wiring list `tools/gates/core-placement-wiring.txt` (command registration and dispatch), so a new capability lands in its own feature crate; the ceiling only lowers when lines leave. One extraction per release is scheduled work, taken in the order above; every agent brief names the destination crate. Measure the standing with `python tools/gates/check-crate-size.py`.

### A scheduling constraint that applies to every stage

A stage that rewrites call sites touches every file that reaches the moved
module — 430 from `app` and 242 from `panels` for `diag` alone, before counting
the other fourteen. That is a wide, shallow, mechanical diff, and a wide
mechanical diff is the worst possible neighbour for feature work in the same
files. Run such a stage in one sitting against a clean tree, or not that day.

A re-export at the crate root avoids this entirely, as Stage 1 did. It is
available to Stages 2 and 3 as well, and the reason it will not stretch as far
there is that those stages split modules that are *called from* the top crate
as well as calling into it — a name re-exported at the root does not resolve a
cycle, it only hides which crate a name came from.

### The open question, which is the operator's

Stage 3 is a refactor of the crate's five largest modules, and the payoff is
developer seconds rather than anything he can see in the program. Whether it
runs before or after the current feature work is his call, and nothing in
Stages 1–2 forecloses either answer.

---

## Dragging a panel between compartments, and tearing one out by dragging it

Capability (d) of `MODES_AND_PANELS.md`'s register, and the half of **O126**
that was answered with commands rather than gestures: *"you understand that
there are options to float, close, and dock those panels … No shortcuts or lazy
half-implementation."* A tab can be activated, closed, floated and docked back;
it cannot be dragged anywhere.

### What is true

Built and driven: multiple columns per side, vertical stacks within a column,
tabs within a stack with a reserved overflow menu, draggable splitters, collapse
to a rail, persistence, named workspaces, and tear-out to a real OS window with
a home address it returns to.

The four gestures:

| | Gesture | What it lands on |
|---|---|---|
| **G1** | Drag a tab along its own strip | a new index in the same stack |
| **G2** | Drag a tab into another stack, between two stacks, past the end of a column, or onto the other side | a different address, possibly one that does not exist yet |
| **G3** | Drag a tab out of the window | a float, homed where the drag began |
| **G4** | Drag a float's header back over the dock | a docked address chosen by the pointer, not by the remembered home |

Three parts carry all four, and none of them is the layout structure:

1. **A queryable geometry.** `plan` is scalar-only — it resolves spans and plans
   tab strips and never sees an `egui::Rect` — so a drop that must ask *which
   compartment is under this point, and where exactly would the panel land*
   cannot be answered from it without parsing `dock::report`'s stringly-named
   `RectReport`. `DockGeometry` is the retained answer, rebuilt each frame and
   therefore one frame old by the time a drop reads it.
2. **A drop grammar** — take a panel from an address; insert it at a target that
   may be a tab index in an existing stack, a new stack splitting a column, a
   new column, or the far side. `DockLayout::move_panel` and `accepts_drop` are
   that grammar as a pure value, and `normalize` prunes what a move empties, so
   no caller has to reason about the column a drag leaves behind.
3. **A pointer the dock is told rather than reads, for G4 alone.** A float is
   drawn in a child viewport, so while its window is carried the pointer that
   matters is over the *application* window and `egui`'s pointer in the dock's
   context is not it. `DockState::set_float_drag` takes the panel, the point in
   the application window's own screen points, and whether this is the release
   frame; `dock::floatdrag` then resolves, draws and settles it with the same
   grammar a tab drag uses. Built, and falsified.

   **The gesture is a drag on the panel's own header strip inside the float
   window, and the point is arithmetic on two `inner_rect`s.** Measured by
   driving the release binary with a temporary probe on both pointer channels,
   pressing inside the float and dragging the real cursor out over the
   application window:

   - **The child viewport keeps reporting the pointer far outside its own
     bounds while the button is held.** The window is 320×480 and the child's
     own context reported `latest` as far as x=592 — 272 points past its right
     edge — with `has_pointer()` and `is_decidedly_dragging()` both true for
     every sample of the drag. The platform captures the pointer to the window
     the press landed in, and `egui` in that viewport sees all of it.
   - **The application's own context does not see the drag at all.** Across the
     same gesture the root reported `down=false` on every sample. So the dock
     cannot sense this pointer for itself, which is exactly why
     `set_float_drag` exists rather than the dock reading `ctx.pointer`.
   - **`ViewportInfo::inner_rect` is the window's content rect in monitor
     space**, in both the root and the child: each matched the platform's own
     client rectangle exactly. `outer_rect` matched the platform's *window*
     rectangle — the same rect plus decoration chrome — so using it on either
     side injects a title bar's worth of constant error.
   - **The conversion is `child_inner.min + local - app_inner.min`, and the
     root calibrated it.** For the last sample of the drag the child reported
     `(558, 335)`; the arithmetic gives `(610, 387)`; and the root's own
     context, for the same physical cursor, reported `latest=610,387`. The two
     sides agree to the point, and the confirming number came from a channel
     the arithmetic does not touch.

   Both rects are `Option` and are `None` wherever a window's position cannot be
   obtained, so a platform that reports neither degrades to the position-blind
   command route. Measured at `ppp = 1.0`; whether the two sides stay in
   agreement when the ui scale is not 1 is the one part of this not yet driven.

   **The window follows the pointer, and what makes that stable is an absolute
   target plus one declined pass.** `floatgrab::carry_to` puts the window where
   the grabbed point lands under the cursor, so once the window is where it
   should be the offset driving it is zero — where a per-frame delta oscillates,
   because the platform re-reports the cursor at a local position exactly as far
   back as the window just moved. That is necessary and not sufficient: the pass
   immediately after a commanded move reads a pointer measured across it and
   reports the residual as the negative of the one just acted on, which would
   send the window back every step for the whole gesture. `floatgrab::Settling`
   is what declines that one pass. `floatgrab`'s header carries both, with the
   `D:/dev/rag/egui/` finding that measured the second.

   The cost is that the window covers the compass it is being aimed with, which
   is an open question in `GUI_ROADMAP.md` rather than a defect in the gesture.

   The OS title bar is not the route. It runs a platform modal move loop in
   which `egui` sees no cursor, and it would need a platform crate to recover
   one; the header strip needs none.

   The float and the dock are drawn from the same `egui::Context` in the same
   frame, so whichever route supplies the point, the drag state itself is one
   field and not an IPC problem.

**R128 is not a prerequisite.** The earlier reading — that cross-dock drag needs
one wide tree spanning left ▸ canvas ▸ right, which puts the canvas in a
resizable pane, which fires the fit-zoom feedback loop — is a verdict about
`egui_tiles`, where drag identity is scoped to a `Tree` and two docks are two
trees. This shell never links it. One `DockState` owns both sides, so a drag
begun on the left is readable on the right, and the canvas does not move.

### What transfers from `QDockWidget`, and what does not

Qt's dock system is the most-copied answer to this problem, and the Qt Advanced
Docking System (ADS) is the community's correction of it. Three of its ideas are
worth taking, and one of its costs disappears here entirely.

**★★★ Take the gap-and-replay preview.** Qt does not draw a guessed rectangle
during a drag. `QDockAreaLayoutInfo::gapIndex` inserts a *placeholder item* into
the real layout, the real layout engine runs, and the rubber band is drawn over
the resulting `gapRect`. The preview is therefore the outcome by construction
and cannot drift from it.

Here that is cheaper still, because the layout is a plain value and the
arithmetic is pure: clone the `DockLayout`, apply the candidate drop, run the
same span resolution the real frame runs, and highlight the rect that comes
back. **Failure mode #2 — *"feedback must encode the outcome, not merely 'valid
target'"* — is then satisfied by construction rather than by care**, and the
whole grammar is testable with no window open, which is what makes the driven
checks a confirmation rather than the only evidence.

**★★ Take ADS's drop compass, not Qt's bare rubber band.** Qt's worst-reported
docking failure is inner-versus-outer ambiguity: the operator cannot tell
whether a release will tab the panel into the hovered group or split the column
around it. ADS answers with an overlay of five explicit zones over the hovered
area — four edges and a centre — plus a second, container-level overlay for the
outer edges. The five zones are the grammar made visible, and hovering one
previews exactly that outcome. Adopt the zones, drawn in this shell's own theme;
they are dock chrome and never reach the page.

**★★ Take ADS's floating drag preview, and do not open a window mid-drag.** ADS
drags a translucent preview and materialises a real window only on release.
That answers G3 and G4 without `ViewportCommand::StartDrag`, which `egui-winit`
gates on `window.has_focus()`, which requires the left button to have gone down
immediately prior, and whose effect is invisible until the next frame. For G4
the same trick runs backwards: the press lands in the float's header, the
preview takes over, and the window is destroyed on a successful dock.

**Take Qt's placeholder for persistence — later, not now.** `QMainWindow`'s
saved state keeps a placeholder item in the tree for a dock widget that is
closed or floating, so restoring puts it back where it was rather than where
there is room. `dock::float`'s `DockHome` is the address form of the same idea,
and its header already argues why an address can go stale and why `dock_back`
rebuilds rather than clamps. A placeholder is strictly better and is a separate
landing; nothing here depends on it.

**Take "fuzz the drop grammar" literally.** It is failure mode #9's design rule,
and Qt earned that rule with crashes in its stacking path. A drop grammar over a
plain value is the easiest thing in this repository to fuzz: generate a layout,
generate a drop, apply, normalize, assert the invariants — every panel appears
exactly once, no empty stack or column survives, shares sum to one, every
`active` indexes a tab that exists.

**What does not transfer is most of `QDockWidget`.** Reparenting widgets between
a dock area and a top-level window, native window handles, event filters, mouse
grabs, and a `QRubberBand` that is itself a window — an immediate-mode shell has
none of it. Moving a panel between compartments here is a mutation of a
serializable value that the next frame draws. That is why the steps below are
counted in days while Qt's implementation is counted in tens of thousands of
lines.

**One Qt default to reject.** Qt tears a dock widget out on any drag of its
title bar, which is failure mode #1 — an OS title bar and an application handle
stacked, where grabbing the wrong one silently does nothing. This shell draws
its own chrome and has no second title bar, so the tab itself is the one
unambiguous grab affordance: a drag that leaves the dock tears out, and there is
no separate handle to miss.

### The order to build it in

Each step ships on its own and leaves the program usable.

| | Step | | Why here |
|---|---|---|---|
| **0** | Retain the dock's geometry — address to rect for every side, column, stack, tab strip and tab, built during the draw it already performs and kept for the next frame, with a position-to-address query at each level. | **Built** | Nothing after it can be written without it, and it is also the honest answer to `dock::report`'s stringly names. |
| **1** | G1: reorder within a strip, with the insertion caret the page rail and the document strip already use, in its full and dimmed pair. | **Built** | The smallest useful gesture, and the recipe is proven twice in this repository. |
| **2** | The drop grammar and its fuzz, headless: take, insert, split, new column, normalize, invariants. | **Built** | A pure value, testable with no window. It comes before the overlay so the overlay has something true to preview. |
| **3** | G2: the pointer-to-`DropTarget` resolution over the retained geometry, then the compass overlay drawing it and the cross-compartment drop previewed by replay. | **Built** | The capability the register calls (d). Step 2 is what a replay preview applies to its clone, so this step has something true to show. |
| **4** | G3: a drag that leaves the dock tears out, homed at its origin. | **Built** | Sits on the float model already built and changes nothing underneath. |
| **5** | G4: drag a float back over the dock and drop it where the pointer says. | **Shell half built** — `dock::floatdrag` offers, previews and settles. Nothing calls `set_float_drag`, so the gesture is not reachable from the running program and the command route is still the only way home. What is owed is the caller: sense a drag on the panel's header strip inside the float body, convert by item 3's measured arithmetic, and feed `set_float_drag`. | Last because it settles with the grammar steps 2 and 3 built, and because it is the one gesture whose pointer the dock cannot sense for itself — so it is the one that needs an extension point. |

**What step 3 is made of.** Three parts, all in.

`dock::compass` answers *which `DropTarget` is under this point* over the
retained geometry, and returns the quadrilateral each of its five zones is hit
as — so the overlay that fills those quads has drawn the hit test rather than a
second description of it.

`dock::preview` answers *what would that do* — the gapRect trick made literal.
It clones the layout, applies the candidate with the same `move_panel` the
release calls, finds the panel in the result, and re-walks the rects. The walk
is the same function `Dock::show` lays its columns and stacks out with, so a
preview cannot describe a geometry the next frame will not produce. The side's
own rect is read from the retained geometry rather than recomputed, because
`egui`'s panel reservation less the banner and the rail settles it and no drop
this grammar can express moves it.

`dock::overlay` paints it: the five quads over the hovered compartment's body at
a resting wash, the armed one stronger, and an outline around the rect the replay
returns — dimmed, not withheld, at a release that would permute nothing, for the
reason the caret is. It runs once from `Dock::show` after both sides have drawn,
because the resolution needs the whole geometry and a `Ctx::geometry` filled in
draw order cannot answer about a compartment drawn later; it paints to a
foreground layer rather than into the hosting `Ui`, which by then is under every
panel body. It stands down whenever `drag::preview` published, which is the
ownership split between the two affordances.

**The one product defect this step exposed.** Every tab strip sits at the same y,
so a drag carried *sideways* onto a different strip stayed inside the reorder's y
band: the origin strip went on owning the gesture, drew a caret hundreds of
points from the pointer, and the overlay stood down for it, so the drop the
operator was reaching for was never offered. `drag::preview` now bounds x by the
strip exactly, with no slack — x is the axis the boundary is resolved from, and
`gap_in` answers for every x on the screen. The guard cannot be phrased as *"am I
over a different compartment"* for the draw-order reason above; both halves are
in `D:/dev/rag/egui/`.

### Traps this will hit, recorded before it is built

- **`drag_started()` fires after the threshold**, by which time the pointer has
  moved. Anything decided at gesture start — which tab was grabbed, which
  address it came from — reads `press_origin()`, never `interact_pointer_pos()`.
- **Drag predicates are button-agnostic.** A right-drag on a tab must not
  reorder it; every call site is `*_by(PointerButton::Primary)`.
- **A tab is a `Button` today and senses clicks only.** Sensing must become
  `click_and_drag`; `Sense::drag()` alone swallows the click that activates the
  tab, which the form tab-order list learned expensively.
- **The caret is resolved during layout and painted after the tabs.** A gap has
  no position until the tabs are placed. egui's own `dnd_drag_source` is the
  wrong tool twice over: it tints whole frames, and it re-runs the widget body
  into a tooltip layer under the cursor, which is the wrong affordance for a
  reorder and a second sense on an id already being interacted with.
- **A harness's coordinates go stale the moment a drop changes a dock width**,
  and a stale coordinate is indistinguishable from a broken conversion. Every
  driven step re-reads the rect it is about to click.
- **A child viewport's rects are relative to its own origin**, so anything G4
  publishes must be tagged and converted, and `show_viewport_immediate` may run
  its callback twice in one frame.
- **A drop indicator is a gesture-only overlay**, so the `ui-rect` trace records
  its appearance as a change and cannot report its disappearance. Assert on the
  appearance, and on the layout the release produced.

## Where the seam is in each file now crowding the size limit

R2's remedy is *find the seam*, never *raise the limit*, and the seam is a
property of the file rather than of the number. The files at risk are the ones
`find crates tools -name '*.rs' | xargs wc -l | sort -rn | head` puts within
about fifty lines of the 1,500 cap — the next ordinary edit to any of them turns
a green gate red mid-task. This section is the seam for each, so that work is a
patch rather than a re-derivation.

⚠ **Check a file's line endings before anchoring a patch script into it.** A
Python patch script that calls `write_text(s, encoding="utf-8")` on Windows
writes CRLF, because text mode defaults to `newline=None` and translates to
`os.linesep`; `read_text` hides it by reading universal newlines, so a round
trip that looks lossless converts the file. Git normalises at `add`, so the
commit is clean and the damage is invisible — until the *next* script whose
anchor ends in a newline matches zero times against a perfectly correct anchor.
Pass `newline="\n"` or use `write_bytes`.

⚠ **`i/lf w/crlf` is not by itself a defect here — ask the attribute first.**
`core.autocrlf` is `true` on this machine and `.gitattributes` opens with
`* text=auto`, so a file that carries no `eol` override is *supposed* to be CRLF
in the working copy. Only the pinned families — `.rs`, `.md`, `.sh`, `.py`,
`.toml`, `.html`, `.svg` and the rest of that list — are wrong when the working
copy is CRLF. `git check-attr eol -- <path>` answers which case a file is in,
and `git ls-files --eol <path>` then says whether it is in the right state.

⚠ **`git status` is not a content oracle; `git diff` is.** Rewriting a file with
byte-identical content still leaves it listed as modified, because the index
caches size and mtime and a rewrite invalidates both — and
`git update-index --refresh` does not settle it. The authoritative comparisons
are `git diff --name-only`, or `git hash-object --path <f> <f>` against
`git ls-files -s <f>`; identical hashes mean identical content whatever status
prints. Staging the file clears the noise, and stages nothing.

Line numbers below are an aid to the eye only. The anchor in every case is the
named item or the quoted banner, because a citation into a moving file goes
wrong silently.

**`panels/mod.rs` → `panels/state.rs`.** The catalog and the dispatch say which
panels exist and how the dock calls one; `PanelsState` is the per-frame scratch
the bodies keep between calls, and its header is entirely an argument about
cache lifetime. `PanelsState`, `ObjectTreeUi` and both impls move. `fn sync` is
private and `Panel::show` calls it, so it widens to `pub(super)`; `pub use
state::{ObjectTreeUi, PanelsState};` is mandatory for the call sites naming
`crate::panels::PanelsState`. `panels/tests.rs` uses `use super::*` and needs
nothing. ⚠ `FEATURES.md` cites this file **by line number** for `Panel::ALL`,
and `RESUME.md` greps it for `pub const ALL` — a cut below `Panel::ALL` leaves
both correct, a cut above it breaks the first silently. A second cut to
`panels/layout.rs` for `scroll_style`, `content_width`, `ELLIPSIS`,
`elide_to_width` and `text_width` is re-export-transparent, because sibling
modules already name them by full path.

**`app/dispatch.rs` → `app/dispatch/workspace.rs`.** Nine arms —
`file.properties`, `markup.comments`, `view.read_mode`, `view.fullscreen`,
`view.reset_layout`, the three `mode.*`, and the two panel guards — have the
shell's arrangement as their operand and none of them pushes an `Action`. That
sentence is `dispatch/panels.rs`'s header, verbatim. `tools.render_diagnostics`
stays: it is a dialog verb in the shape of `file.print`. ⚠ This is the
fail-closed one. The unreachable-command checker under `shell/commands/reach/`
requires a **free** `pub(super) fn dispatch` rather than an inherent method, a
`match` scrutinising a binding literally named `id`, and a guard named `handles`
or `claims` — both of which are already in `EVALUATED_GUARDS`, so registration
is one `if` in `reach/guards.rs`. `handles` must be `pub(crate)` because
`guards.rs` sits outside `app`. Add a fourth `include_str!` in `reach/mod.rs` so
the moved literals stay covered by `no_literal_arm_names_an_unregistered_command`.
Two orderings must survive the lift: `file.properties` and `markup.comments`
stay **above** `Panel::from_command_id` or they silently become toggles, and the
`panels::claims` guard stays **below** it. The reset-layout prose block sits
about eighty lines above the arm it explains; reunite them rather than lifting a
span. A second seam is `dispatch/document.rs` — bring a document in, put one
away.

**`crates/pdfcer-gui-base/src/appaction.rs` — there is no seam, only a sub-enum.** The file is
three `use` lines and one enum of about sixty-five variants, and its own header
already states the growth path. The move that is available is a **correction**:
`actions/text.rs`'s header claims *"the caret commit, the free-text commit, the
restyle and the reflow"* while `TextAction` holds only three of those, so
`CommitTextEdit`, `CommitAddText` and `TextStyle` fold into it and the header
stops being a false statement. It costs about forty call-site rewrites.
`BeginTextAnnot` and `CommitTextAnnot` are an equally defensible second family.

**`tools/ui-verify` — a core plus family crates.** The automated test tool is a
harness core (`tools/ui-verify-core`: the harness, the `Check` contract and the
shared drive helpers, which never name a check) and one crate per family of
checks, with the `ui-verify` binary, its command line and its check names
unchanged. A check module's path is its name, so a family moves whole and keeps
its module paths; a cut that moves a `pub mod` declaration elsewhere renames the
check and is refused. Registration is complete by construction: a test walks
every `tools/ui-verify*` crate and fails on an unregistered check type or an
unwatched crate, and the binary refuses a duplicate check name. Folding the
families into subfolders of one crate is not the design: it leaves one crate
over the size cap and rewrites every `crate::checks::…` reference for nothing.
The stage order and the per-family edges are in the plan, `D:/scratch/uiverify-split/PLAN.md`
(the stage table); the operator row is O488 in `OPERATOR_REQUESTS.md`.
Pushing per-check prose into each check's own header is prose-shaving, which
`check-file-size.sh` exists to refuse; deleting a sentence that has become false
is owed anyway.

⇒ **The last two are the same shape twice.** A flat vocabulary — a module
declaration per check, sixty-five enum variants — has no prose seam, every
candidate cut renames the moved items' paths, and the only honest remedies are
the sub-enum and the subdirectory. The worst outcome for either is a cut chosen
to hit a line count.

---

## O219 / O221 — the view goes blank, and the ceiling moves with how many documents are open

### The two rows, in his words

> *"Also sometimes before this happens the view goes blank and when I zoom in a
> little more I get the error."*

> *"Zooming capability seems to be affected by the number for pdfs I have open,
> even if they are open in a new window. The more I have open, the less zoom I
> get, I think, but I could be wrong and it could be a bit random."*

★★★ **The last clause is the most informative sentence in the report and it
must not be discounted as hedging.** A fixed budget is never random. Live
graphics-memory pressure — which moves with what else is resident, what other
processes hold, and how the driver has fragmented its heap — is *exactly* what
"a bit random" feels like from the chair. The randomness is the evidence, and a
design that produces a deterministic ceiling is a design that has explained his
first sentence and contradicted his second.

### What is true — measured, not assumed

| fact | where it was measured |
|---|---|
| The whole-page tier has an **edge** budget and **no pixel** budget | `rasterstrategy::whole_page_raster_fits` checks `longest * raster_scale <= MAX_PIXMAP_EDGE - 1` and nothing else |
| So it admits `16383² = 268 Mpx` ≈ **1.07 GB** of RGBA | arithmetic on the line above |
| A texture too large on one axis **panics in release** | `egui_glow`'s `Painter::upload_texture_srgb` carries a bare `assert!`; `egui::Context::load_texture` guards size with `debug_assert!` only, so a release build hands it straight through |
| A texture of legal size that cannot be allocated is **silent** | `check_for_gl_error!` wraps its body in `if cfg!(debug_assertions)`, so `GL_OUT_OF_MEMORY` is never read in release. GL does not trap; the texture object stays bound with no storage and draws a blank rectangle at full frame rate, logging nothing |
| Every texture swap **transiently double-allocates** | `paint_and_update_textures` runs `textures_delta.set` → `paint_primitives` → `textures_delta.free` within one frame; only a frame boundary separates the peak from the release |
| The GL edge ceiling **is** reachable safely | `ctx.input(\|i\| i.max_texture_side)` — eframe's glow integration calls `Painter::max_texture_side()` and feeds it into `RawInput`, so no `unsafe` and no `glow` call is needed to read it. Nothing in this repo reads it today |
| A parked document **keeps its rasters**, by an argued decision | `app::documents::activate_slot` |
| The region tier is **scale-invariant** | `strategy::OVERSCAN` is a multiple of the viewport, not of the page — so capping the whole-page tier costs free panning and **loses no zoom** |
| The operator's own adapter reports **13.9 GiB** of dedicated memory | `HardwareInformation.qwMemorySize`, Intel Arc Pro B50. ⚠ WMI's `Win32_VideoController.AdapterRAM` is a `uint32` and saturates — it reports 2 GiB − 4 KiB on this machine, which is an artifact and not a measurement |

### ★★★ Why the obvious fix is the wrong one

The obvious fix is a byte budget: give `whole_page_raster_fits` a `max_bytes`
alongside its edge check and refuse a raster above it. It is half right — the
missing pixel budget **is** a real defect, and an edge limit genuinely is not a
memory budget — but as *the* answer to these two rows it fails three ways:

1. **No constant is right on two machines.** 256 MiB is punitive on a 13.9 GiB
   card and still optimistic on a 2 GiB laptop. Whatever number is chosen is
   wrong somewhere, and being wrong downward silently steals the zoom he
   already has.
2. **It cannot model accumulation, which is the whole of O221.** A per-raster
   cap does not notice that four documents are open. To model that it would
   have to become a pool, and a pool has to know what every resident texture
   costs — at which point it is tracking an allocator it does not own, against
   a total it cannot read.
3. **It contradicts his report.** A constant produces a ceiling that is the
   same every time. He says it is not.

### The design — learn the ceiling from the failure

This shell **already has** the machinery, and it was built for the same shape
of problem. `rasterceiling::RasterCeiling` exists because the `tiny-skia`
wall is content-dependent and unpredictable, so the only honest source of the
number is the refusal itself: one render fails, the shell writes down the
scale, and that page never goes that far again. Its header states the property
that makes one observation enough — the failures are **monotonic in the
scale**.

Graphics-memory exhaustion has that same property within a moment, and
`RasterCeiling` already backs off by `BACKOFF` and already discloses on the
bottom bar through `pdfcer_gui_statusbar::rasterstop`. So the repair is not a new
ceiling; it is **making this failure visible to the ceiling that already
exists.**

★ That also explains, rather than contradicts, the randomness: a learned
ceiling moves when the pressure moves, which is what he is describing.

#### 1. Make the failure observable — a fourth `native-*` crate

`pdfcer-gui` carries `#![forbid(unsafe_code)]`, `forbid` cannot be relaxed from
the inside, and every `glow` entry point is `unsafe`. That is the exact
argument `crates/native-clipboard` and `crates/native-window` were created
under, and it is written into the workspace manifest. This is the third
instance of the same pattern, not a new one.

The crate owns one call behind a safe function: drain `glGetError` in a loop
until it returns `GL_NO_ERROR` and report whether `GL_OUT_OF_MEMORY` was among
what it drained. `eframe::App::ui` already receives `frame: &mut eframe::Frame`
and currently discards it as `_frame`; `Frame::gl()` hands over the context.

⚠ **`glGetError` returns ONE error and clears it.** A single call is a bug:
the flag set may hold several, and reading one hides the rest. Loop.

⚠ **The flag is global to the context.** Reading it clears it for everyone.
In release that is safe — `check_for_gl_error!` is compiled out, so nothing
else is looking — but this is precisely the kind of "successful workaround"
that is a finding about the boundary and gets reported as one.

#### 2. ★★ Attribute the failure before acting on it

This is the part that will be got wrong. An `OUT_OF_MEMORY` drained at the top
of frame *N* was raised somewhere in frame *N−1*, and **any** upload could have
raised it — the font atlas, an icon sheet, a thumbnail. Clamping the page's
zoom for a failed glyph upload would take his zoom away for an unrelated
reason, and it would look exactly like the defect being fixed.

⇒ The ceiling may only be lowered when the previous frame **actually uploaded
a whole-page raster**, and it is lowered for *that* page at *that* scale — both
recorded when the upload was ordered, not reconstructed afterwards. If the
previous frame uploaded no page texture, the error is drained, traced, and
**not** attributed.

#### 3. The edge guard, which needs no policy number at all

Independently of the budget question, read `ctx.input(|i| i.max_texture_side)`
and never order a whole-page raster whose longer edge exceeds it. This is
device-sourced, so it invents nothing, and it closes a genuine unconditional
crash path: on any GPU reporting less than `MAX_PIXMAP_EDGE`, today's code
reaches `upload_texture_srgb`'s bare `assert!` and the process dies.

⚠ **Read it every frame; never cache it.** egui's value is `2048` until the
backend reports the real one, so a value latched too early would clamp the
program to a ceiling no hardware imposed. Read per frame and a spurious early
`2048` corrects itself on the next one.

⚠ On the operator's own machine this guard is expected to be **inert** — an
Arc Pro B50 reports a texture ceiling at or above `MAX_PIXMAP_EDGE`, so the
edge check can never bind there. It is correctness for other machines, and it
must not be reported as the fix for his symptom.

#### 4. What O221 needs beyond disclosure

**A reclaim, and disclosure is not a substitute for it.** `activate_slot`
deliberately keeps a parked document's rasters, which is right for switching
back quickly and wrong when the pressure it creates costs the active document
its zoom. The learned ceiling above will *respond* to that pressure, which
makes the symptom explicable; it does not give the memory back.

⇒ Under pressure — meaning after an attributed `OUT_OF_MEMORY` — parked
documents' whole-page rasters are dropped, and the drop is disclosed
off-canvas. Both halves are required. A row that is explained but not repaired
is not closed.

### What is built, and what building it corrected in this design

Parts 1 and 2 exist as **observability only**: `crates/native-gl` drains the
error flag behind a safe signature, and `pdfcer_gui_canvas::pressure` decides what a
reading can be pinned on. The drain is the first statement of
`impl eframe::App for PdfcerApp`'s `ui`, because `eframe` runs the whole of
`ui` and only *then* paints — so an upload ordered in a frame is performed at
the end of it and its error is first readable at the top of the next. It emits
`gl-pressure` when the flag is dirty and `gl-max-texture-side` on change.
**Nothing lowers a ceiling and nothing drops a raster.** Parts 3 and 4 are not
built.

Three things the design above had wrong, all found by building it:

- **"Any upload could have raised it" understated the problem.** The canvas
  raster and the Pages panel's thumbnails share `raster::texture_from_pixels`
  and the same `RenderKey` type, so a thumbnail is a whole-page raster by every
  property the pixels expose — a real page index, a real scale, no region.
  Attribution keyed on the pixels alone would blame a 40 kB thumbnail, at
  whatever page scrolled into the panel, for a failure raised elsewhere. The
  surface is therefore passed in at the call site, which makes a third caller a
  compile error rather than a silent miscount.
- **★★ Elimination needs a COMPLETE census, and an incomplete one is worse
  than no instrument.** An uncounted upload does not cost one observation — it
  makes a two-upload frame look like a one-upload frame, so the rule stops
  refusing to guess and blames the upload it can still see. There are three
  `ctx.load_texture` sites, not one: the page raster, the print preview and the
  icon sheet. All record. `tools/gates/check-texture-census.py` is what keeps
  that true, because no unit test can see a call site and a hand-written list
  of upload sites is exactly the thing that rots.
- **★★ Part 4's reclaim cannot reach the case the row actually describes.**
  The row says *"even if they are open in a new window."* There is no command
  that opens a document in a second OS window: documents are slots in one
  process, `show_viewport_immediate` is used only by dialogs, and nothing
  launches a second copy of the program — the two `current_exe` readings are
  the path written into the file association, and the directory OCR searches
  for its models. So a second window is a second **process**,
  and the two share one GPU's memory. A reclaim inside one process cannot see
  the other's textures, let alone free them.

  ⇒ The reclaim keeps its place, but its claim shrinks to the single-process
  case. What covers the multi-process case is the clamp — degrade to the last
  scale that drew rather than refuse, whoever consumed the memory — which
  makes the O218 work the primary repair for this symptom and the reclaim a
  narrowing of it. It also means the disclosure must not say *"close some
  documents"* when the memory went to a second instance the program cannot
  see; it can only report what it asked for and what the device refused.

### What must be measured before any of this is defended

Neither row may be reported fixed on reasoning. The measurement is a zoom
**series**, not two endpoints, driven through the real binary:

- walk the zoom ladder on a fixed page and record the scale at which the canvas
  first goes blank — with **one** document open, then three, then six;
- the ceiling moving with the document count is O221's mechanism confirmed;
  the ceiling *not* moving refutes it, and the design above is then answering a
  question he did not ask.

⚠ A blank canvas has exactly one oracle — a captured screenshot. A green trace
line saying a raster was ordered is not evidence that anything was drawn.

### How the ladder is driven — the design, and the seam it needs

**Rung 1 exists.** `the_graphics_pressure_instrument_reports_a_real_device_limit`
launches a release build off the desktop, sends nothing, and reads the two
`pdfcer_gui_canvas::pressure` lines. It asserts the standing `gl-max-texture-side` against
a plausibility floor and **reports** `gl-pressure` without asserting it. That
is the control: one document, fit zoom, no gestures. It costs the operator
nothing to run because it never touches his cursor.

Rungs 3 and 6 need something rung 1 does not: a way to **climb zoom** in a
process that cannot be driven by OS input, because its window is off the
desktop. `pdfcer_gui_base::keyscripted` is that seam and it carries its own
argument; what belongs here is why the ladder may use it and what it leaves
undone.

#### Why a keystroke seam rather than a registered command

**No zoom-step command is registered**, so `PDFCER_DIAG_INVOKE` — which rings
a command id — cannot climb zoom at all. The registered zoom verbs are
`view.zoom_actual`, `view.zoom_fit_height`, `view.zoom_fit_page`,
`view.zoom_fit_width`, `view.zoom_region` and `view.zoom_selection`, every one
of them **absolute**. `RIBBON_IA.md` §6 assigns zoom-in, zoom-out, next-page
and previous-page to the status bar and the keyboard instead, and
`shell::commands::reach::register` records those as their live routes.

⚠ A grep for `"view.zoom_in"` **returns hits**, and every one of them is prose
or a negative test case. Reading only the hit count says the command exists.

Registering one to suit a harness is a **ribbon decision, not a dispatch one**
— it changes what the operator can reach and where the verb lives, which
`RIBBON_IA.md` settles and this role proposes rather than improvises;
`shell::commands::reach::UNREACHED_ARMS` carries what it would take. ★ The
distinction that makes the seam legitimate where registering is not: a seam
substitutes for the *gesture the harness cannot make*, and registering a
command changes *what the product offers*. Only one of those is a claim about
the program.

#### ⚠ The shell gap the seam had to work around, and it is ours not the engine's

The seam paces its chords on `ctx.cumulative_pass_nr()`, twenty frames apart,
because **nothing in the shell reports that the canvas has settled**.
`ViewState` carries `zoom` and `fit` but no "the fit has been solved" flag, and
`crate::diag` counts UI rects per frame without exposing a reader for the
census. A chord delivered before the first layout is overwritten by that
frame's fit solve and is lost in silence.

⇒ The frame count is a **proxy for a readiness signal that does not exist**.
Either a `fit=solved` transition on `ViewState` or a `diag` predicate over the
per-frame rect census would let the seam wait for the thing it means, and both
are shell work rather than an engine request.

#### ⚠ What a rung may not conclude from the seam's own trace

`diag-keys index=k chord=… spelled=yes` means the key was **pushed**, and
nothing more — the seam runs before `app::keyboard::collect` and cannot know
what became of the press. A rung that counts rungs is asserting something both
outcomes satisfy. Read the effect from the application's own
`status … zoom=` / `render-spawn … scale=`, keyed on the rung's `index=`.

`the_scripted_keystroke_seam_climbs_the_zoom_ladder` is that reading, and it
is the seam's standing assertion: eight chords, each rung's effect taken from
the `status` lines bounded by its own `diag-keys index=k` and the next one's.
Its first arm is the pacing one — **no `status` line at all before rung 0**
means the application had not solved its layout when the first chord landed,
which is the defect's real signature and not a lost step in the middle. A rung
must also leave `fit=Page`, because a discrete zoom verb sets an explicit zoom.
A rung built here inherits that reader rather than writing a second one.

#### ★★ What this seam does NOT reach, and it is the row next door

**`Ctrl` + wheel is a different route with a different type.** `canvas::zoom`
reads `ctx.input(|i| i.zoom_delta())` — a **continuous** factor — where
`app::keyboard` raises a **discrete** `Action::ZoomIn`. They converge only at
the action funnel, and the funnel's own doc names five surfaces that can raise
a zoom. ⇒ a synthetic-keystroke seam climbs the discrete ladder and exercises
**one** of them.

That matters here rather than pedantically, because O220 is *"when the error
occurs it prevents me from pressing ctrl and using the zoom wheel to zoom back
out — I have to click the zoom out control on the bottom bar."* His sentence
names both routes and says one is trapped while the other still works. A rung
built on the keystroke seam is therefore driving the route he reports as
**working**, and it can produce a full green ladder while the reported defect
is untouched.

⇒ The ladder must not be read as progress on O220. That row is already driven
on the wheel, with real input, by
`the_raster_wall_stops_the_zoom_instead_of_painting_an_error`'s third part;
what it still lacks is its **precondition** — a canvas standing on a
`render-failed` refusal, on demand. The ladder's contribution to O220 is
exactly that and nothing else: if the document count moves the ceiling, it is
the lever that produces the state, and the wheel check that already exists
then runs from it.

#### What each background document has to have done before the rung means anything

- `place: false` and an off-desktop viewport for every background process.
  `Driver::confirm_uncovered` refuses a click a window owns, and every placed
  window lands at the same `(780, 40)` — so N visible sessions would stack.
- ⚠ **A document that has not rasterized holds no textures.** A rung that opens
  six documents and never lets them draw is measuring one document with five
  idle processes attached, and it will show no ceiling movement for a reason
  that has nothing to do with O221. Each background process must be settled at
  a zoom that demonstrably produced a whole-page raster — asserted from its own
  trace, not assumed from a frame count — before the subject starts climbing.
- The rungs must run **in one sweep on one machine**. What turns `gl-pressure`
  from a reading into evidence is the *difference between rungs*, and free
  graphics memory is not a constant across two runs an hour apart.

⚠ **Walk the zoom, never sample two ends of it.** The count axis is the series
1 / 3 / 6; within each rung the zoom is itself a series, because the scale at
which the canvas first goes blank is a transition and a transition hides
between two samples.

⇒ Until the series exists, **O219 and O221 stay FILED**, nothing measured here
is a cause, and the per-document cache reading remains a hypothesis with a
citation rather than an explanation to give the operator.

### Needs the operator's ruling

- **Is a single blank frame acceptable as the price of learning?** The design
  clamps *after* one failure, exactly as `RasterCeiling` does today. The
  alternative is a conservative pre-emptive budget that costs zoom he currently
  has on every document, whether or not it would ever have failed.
- **Should a parked document's rasters be dropped under pressure**, given the
  cost is a re-render when he switches back to it.

## Row 74 — a current layer that new content goes on

The backlog row *"Choose a layer when adding new content"*. The engine already
takes a layer on every add path at the pin; the shell passes none.

### The engine surface

| Add path in the shell | Engine call that takes the layer |
|---|---|
| Add text (`pdfcer_gui_textedit::actions::addtext`) | `AddTextRequest::on_layer(ObjId)`, honoured by `EditSession::add_text`; refusals `AddTextError::Layer`, `AddTextError::LayerNeedsSession` |
| Picture insert, raster (`pdfcer_gui_objects::actions::picture::raster`) | `NewImage::on_layer(ObjId)` |
| Picture insert, SVG/EMF (`pdfcer_gui_objects::actions::picture::insert`) | `EditSession::add_svg_on_layer` / `add_emf_on_layer`, `Option<ObjId>` |
| Paste objects (`pdfcer_gui_objects::actions::vector`) | `EditSession::paste_objects_on_layer(page, &clip, at, Option<ObjId>)` in place of `paste_objects` |
| Markup and every annotation adder (`markupdest`, `picture` stamp, `textannot`, `handsign`, `soundannot`, `screenannot`, `caretannot`, `attachannot`, `models`) | `MarkupOptions::layer: Option<ObjId>`, read by the adders through `on_layer_if` |
| Markup as page content (`markupdest`) | Unverified whether `add_markup_as_content` reads `MarkupOptions::layer` — read the engine at the pin before claiming it |

An id that is not a registered group is refused by the engine with
`EditError::LayerNotFound`.

### The interaction

The conventional one (Illustrator, a drawing program, AutoCAD's current layer): click a
layer's name in the Layers panel and it becomes the layer new content is drawn
on; click it again to clear it. The current row carries the pencil icon
(`Icon::EditText`) beside its name, with hover text saying what it means. The
name's click is unused today — the name is a frameless button whose drag
`pdfcer_gui_layers::tree` uses to reorder — so the click and the drag do not
compete. Only registered layers (`Layer::in_default_config`) can be made
current: an unregistered group is refused by the engine.

### State

`OpenDoc::draw_layer: Option<ObjId>`, read through an accessor that validates
the id against `read_layers` at the moment of use and returns `None` when the
layer no longer exists. Undo, delete and merge can all remove it under the
selection. A fresh `OpenDoc` is built on open and on the redaction replace, so
the choice resets there without extra code.

### Refusal and disclosure

- An add while the current layer is **hidden** is refused before the engine is
  called, as Illustrator and a drawing program refuse drawing on a hidden layer: new
  content that vanishes on arrival reads as a failed add. The sentence is a new
  unit variant of `LayerRefusal` recorded through `record_layer`, so no new
  `Declined` variant is needed. Draft: *"New content goes on the layer marked
  in Layers, and that layer is hidden. Show it, or click its name to stop
  drawing on it. Nothing was added."*
- A successful add onto a layer appends a receipt to the add's notes naming
  the layer, so the status line says where the content went (the canvas shows
  nothing different, per the rule that applied content renders as saved).
- The `layer-row` trace gains `current=0|1`; each add path's trace gains
  `layer=<id|none>`.

### The driven check

`fixtures/layer-assign.pdf` (layers Walls and Notes). Click Walls' name, add
text, save, and assert the saved content wraps the new text in
`/OC /<Walls' property name> BDC`. Falsify by dropping `.on_layer` from the add
text path. A second leg hides Walls and asserts the refusal sentence and no
`add-text` trace.

## O320 — a link, a file launch or 3D content asks before it is refused

**The rule.** Nothing a document asks to do is refused without a prompt that
offers to allow it. A remembered answer (the operator ticked *Remember…* or
chose a setting on Security) is the operator's own refusal, and the status
line names where to change it. A capability this program does not have at all
(running a document's JavaScript) is said in words; that is absence, not denial.

**Web links (`/URI`).** A click in Read or Review reads the link's target with
`EditSession::link` (the link `Hit` carries the annotation's `ObjId`, which
`page_link_destinations` already supplies). The prompt is Acrobat's Security
Warning: *The document is trying to connect to: <url>. If you trust this site,
choose Allow. If you do not trust this site, choose Block.*, the checkbox
*Remember this action for this site for all PDF documents*, and Allow / Block.
Escape is Block. The remembered answer is per host, kept in `Prefs`
(`web_sites`), beside a mode (`web_links`: Always ask / Allow all / Block all),
Acrobat's Trust Manager ▸ Internet Access choices.

**Files (`/Launch`, `/GoToR`).** `/Launch` prompts with Acrobat's Launch File
wording, *Do not show this message again*, and Open / Do Not Open. A path is
resolved against the document's folder. A PDF opens here; anything else is
handed to the application Windows associates with it. `/GoToR` to a PDF opens
it here and goes to its page, without a prompt, as Acrobat does: opening a PDF
in this viewer runs nothing.

**Handing to Windows.** `rundll32 url.dll,FileProtocolHandler <target>`, never
`cmd /c start`: `cmd` parses `&` and `|` inside an untrusted URL as command
separators. A web target must be `http`, `https`, `mailto` or `ftp`; any other
scheme is named in the prompt and still offered, because refusing it would be a
denial. Under `PDFCER_DIAG_NO_LAUNCH` the hand-off is traced
(`external-open kind= target=`) and not performed, so a driven check never
opens a browser on the operator's desktop.

**3D content.** A switch, *Play 3D content*, on by default because the viewer
renders a model's mesh and runs none of its scripts. When off, a model click
and the Attachments panel's View… open a prompt modelled on Acrobat's document
message bar: *3D content has been disabled. Enable this feature if you trust
this document.*, with *Trust this document one time only* and *Trust this
document always* (kept in `Prefs`, by path). The one choke point is the
`AttachmentAction::ViewModel` arm.

**Where the switches live.** Security ▸ Trust: *Web sites…* (the mode and the
remembered list, each row Allow or Block, removable), *Ask before opening
other files* and *Play 3D content*, drawn pressed from their live value like
`view.smart_select`. The Settings window carries the same under a Trust page.

## O411 / O412 — navigation bindings, presets and the Controls tab

Walking reads its keys and drags through one table, `model3d::bindings`,
instead of fixed keys in `navwalk`.

- **Actions.** Forward, back, strafe left and right, turn left and right,
  rise, sink, look up, down, left and right, centre the look's yaw, level
  the pitch. Each action holds up to two keys.
- **Mouse.** Left drag and right drag each do one of turn the body, turn
  the camera, or nothing. Both buttons held can walk forward. Free look
  turns the body from raw mouse motion with the cursor confined and
  hidden; Esc, leaving the walk, or opening the options releases it.
  Invert-Y and a sensitivity apply to every mouse look.
- **Run.** A modifier (Shift, Ctrl or Alt) rather than a key, because egui
  reports modifiers apart from keys.
- **Swap sides.** Exchanges the turn axis and the strafe axis — for the keys
  and the on-screen sticks alike. A finger's tilt is never moved: the left
  stick's x simply strafes and the right stick's turns. The turn and strafe
  keys feed the stick that now does their job, so the knob a key moves is
  the one doing that work.
- **Presets.** *Default* is the layout before this table existed. *Shooter*
  (Counter-Strike): W/S move, A/D strafe, free mouse look, Space rises, C
  sinks. *Avatar* (World of Warcraft): A/D turn, Q/E strafe, right drag
  turns the body, left drag turns the camera, both buttons walk, the
  behind-view on. Editing any binding names the set *Custom*; a preset can
  be reapplied at any time.
- **Persistence.** One saved key per action slot (`bind_<action>_<n>`, the
  key's index in `bindings::KEYS` plus one, 0 for none; that list only grows
  at its end) and one per mouse option, under the viewer's prefix, so the
  settings page reaches every one. Escape is never bindable: it always gives
  the mouse back and leaves full screen.
- **The Controls tab.** A sixth tab of the viewer's options, not a separate
  window, so it opens where the other walking options are and closes with
  them: preset cards (clicking one reapplies it), the swap switch, the
  action table with key chips (click a chip, press a key to capture it, Esc
  cancels, Delete clears; while a chip waits the walking keys do nothing),
  and the mouse options. Closing the options ends a wait.

## O413 — the viewer's tool row slides in and out

- An arrow glyph holds the corner. Pressed, it hides the options glyph and
  the whole tool row; pressed again, it brings them back. It never hides by
  itself, and the row starts shown (`bar`, saved).
- The row wraps to further rows when the window is too narrow.
- The row gains a camera glyph (save the view as a picture) and a controls
  glyph (show or hide the drone sticks). The single tap on the picture no
  longer toggles the controls and the separate camera button is gone; the
  double tap still goes to the surface.

## O415 — folding the 3D model tree

Each node with children draws a boxed +/− at the end of its guide line;
clicking it folds or unfolds that branch. Guide lines run down from each
parent to its last child with an elbow into every child. Folded nodes are
held by index in the panel and survive a reload of the same model only by
chance — a new model starts unfolded. The row menu offers fold-all and
unfold-all.

## O414 — Properties comes forward for the tool or object in hand

- The left rail gains a Properties row, so the panel is one click from the
  same strip as Pages and Bookmarks in Review and Edit, wherever its tab is.
- Properties comes to the front of its own stack, and its side shows, when
  a tool with options is armed (the text pen, the measuring and dimension
  tools, the region, the highlighter) or when the selection changes to a new
  non-empty one. The Select tool's scale switches do not count: Select is the
  resting tool.
- A pick does not displace the Objects tree when that tree is the tab in
  front of Properties' stack — the tree follows the pick itself (O416).
- Nor does it displace Preflight: a finding's click selects its object, and
  the operator walks the list to the next finding (O458).
- When neither a tool with options nor a selection is left, the tab
  Properties covered comes back to the front, and a side that was hidden is
  hidden again. If the operator changed tab in the meantime, nothing moves.
- It never mounts the panel. A Properties the operator closed stays closed,
  and Read, which has none, gains none.
- `app::forward`; traced as `properties-forward` and `properties-back`.

## O416 — the Objects tree follows a pick on the page

- When the selection on the page changes and the change did not come from
  a click in the tree, the layer headings over the picked objects unfold and
  the list scrolls the front-most picked row to its middle — unless that row
  is already in view, so a pick never jolts a list that already shows it.
- Rows already highlight the selection; this adds only the reach.
- A row click marks the next three frames as the tree's own, since its
  action lands a frame or two later.
- `panels::objects::follow`; traced as `objects-follow`.

## The app's `actions` module: where each group goes

`crates/pdfcer-gui/src/app/actions/` holds 10,995 production lines in 89
files (the crate-size gate's counter, `tools/gates/rustlines.code_line_count`;
tests excluded) before the ce-dimension, OCR-layer, prepress, merge, extract and deskew slices moved. About 1,250 lines stay as
wiring: the `Action` router, the edit funnel, undo and redo, document
lifecycle and view state.

A verb moves behind `pdfcer_gui_funnel::Funnel`, a `Copy` struct of five
required function pointers the app fills once; every `decline::record_*` is one
assignment of a `Declined` value, so a moved verb records through a
`fn(Declined)` pointer. The couplings that are not obstacles all live in
`pdfcer-gui-base` (`OpenDoc`, `text::*`, `diag`, `canvas::target`, prefs,
`Declined`). The ones that are: the app's funnel (`vector_edit`,
`vector_edit_on_page`, `session_to_ask`), `app::unlock::Refusal`, the file
pickers, settings, `rc4`/`save`/`blank`/`clock`, and the non-target canvas and
panel modules.

| Group | Destination crate | Production lines | Status |
|---|---|---|---|
| ce dimensions (`DimensionAction`, 24 variants) | `pdfcer-gui-measure` | 575 | moved |
| OCR layers (`ApplyOcr`, `RemoveOcrLayers`) | `pdfcer-gui-ocrdialog` | 428 | moved (`ocrlayers`; the app keeps the `Refusal` impls) |
| Prepress and preflight fix | `pdfcer-gui-printdialog` (not optimize: it needs `pdfcer_emf::RecordingFlattener` and holds the prepress windows) | 401 | moved (`prepress::apply`, `preflightfix`); the Preflight panel (`pdfcer_gui_printdialog::preflight`) and netprint moved after it |
| Rulers (`crates/pdfcer-gui-canvas/src/rulers`) | `pdfcer-gui-measure` | 372 | moved (`pdfcer_gui_measure::rulers`) |
| Guides (`crates/pdfcer-gui-canvas/src/guides`) | `pdfcer-gui-measure` | 484 | moved (`pdfcer_gui_measure::guides`; the canvas crate keeps a thin `guides` adapter passing the page lookup, page list and ink colours) |
| Fonts panel (`panels/fonts`) | `pdfcer-gui-docprops` | 205 | moved (`pdfcer_gui_docprops::fonts`) |
| New-document window (`dialogs/new_document`) | `pdfcer-gui-pages` (owns the page-size text and box) | 202 | moved |
| Add-link window (`dialogs/link`) | `pdfcer-gui-annots` | 163 | moved (`pdfcer_gui_annots::dialogs::link`) |
| `PageFracs` (four copies) | `pdfcer-gui-foundation` | 9 | one definition, `pdfcer_gui_foundation::pagefracs`; compare, forms tabbing, preflight and tags use it |
| Glyph scanner (`text/glyphs`) | stays | | reads egui's bundled fonts, whose features only the app enables |
| Tags panel (`panels/tags`) | `pdfcer-gui-tags` (new) | 344 | moved (`pdfcer_gui_tags`) |
| Move mixed-kind selection | `pdfcer-gui-moves` (new) | 288 | moved (`pdfcer_gui_moves`) |
| Properties text sections (text, text style, textobject, refusedchar, installedletter, workaround) and `app/textoperand`, `app/fontlook` | `pdfcer-gui-textedit` | | moved (`pdfcer_gui_textedit::{props, operand, fontlook}`; `props::text` takes a `Host { restyle_or_runs }` from the app's `TEXT_HOST`, so restyles stay behind the app funnel) |
| Properties layer section | `pdfcer-gui-layers` | | moved (`pdfcer_gui_layers::properties`; `edit_content` is an argument) |
| Properties tool-highlight section, annot node plan | `pdfcer-gui-annots` | | moved (`toolhighlight`, `nodeplan`) |
| Properties geometry cluster | stays | | needs `panels::align` and `canvas::resizing` |
| Properties tool and region sections (`panels/properties/tool`, `toolregion`) | stays | | they are app canvas types; the properties adapter and the rest of `annotnodes` stay for the same reason |
| Settings window (`dialogs/settings`) | `pdfcer-gui-settings` (new) | 1,352 | moved (`pdfcer_gui_settings`; every reach resolved to base, files or core; the optional 3D page is a crate feature the app forwards) |
| Compare panel (job, rows, region marks) | `pdfcer-gui-compare` (new) | 739 | moved (`pdfcer_gui_compare::{job, rows}`) |
| Document properties panel (Info, Custom, boxes, PDF/X, stamps, Security notes) | `pdfcer-gui-docprops` (new, above base) | 982 | moved (`pdfcer_gui_docprops::{custom, ...}`; `body` pushes `Action`s the app applies) |
| File pickers (open, save, image, form data, text, attachment, sound, media, model, font) | `pdfcer-gui-files` (new) | 827 | moved (`pdfcer_gui_files::{pick_documents, pick_save_path, ...}`) |
| Document hygiene (purge passwords, metadata, structure, font embed and unembed, info entry) | `pdfcer-gui-docprops` | ~500 | moved (`pdfcer_gui_docprops::{purge_passwords, remove_metadata, structure, fontverbs, infoentry}`; each takes the shared funnel or a `Funnel<E>` argument) |
| Page-set verbs: extract, merge | `pdfcer-gui-pages` | ~240 | moved (`actions::extract`, `actions::merge`) |
| Deskew | `pdfcer-gui-ocrdialog` (it writes that crate's run log) | ~195 | moved (`deskew`) |
| Page-set verb: text import (`importtext`) | `pdfcer-gui-pages` | ~120 | moved (`pdfcer_gui_pages::actions::importtext`, `apply_action` takes a `Funnel<PlaceTextError>`; the Import text window is `pdfcer_gui_pages::dialogs::import_text`) |
| Page-set verb: cross-document (`crossdoc`) | `pdfcer-gui-pages` | | moved (`pdfcer_gui_pages::actions::crossdoc`, taking `OpenDocs`, the page `Host` and a `PagePolicy`; the app passes its open documents from `app/actions/pages.rs`); the Running and dropped-PDF windows moved with it |
| Acrobat hand-over, web and file links, trusted sites (`acrobat`, `outward`, the Web link, Launch and Trusted sites windows) | `pdfcer-gui-outward` (new) | | moved (`handover`, `links`, `weblink`, `launch`, `trust_sites`); the app keeps thin host adapters in `app/actions/{outward,acrobat}.rs` so edits stay behind its funnel and undo |
| Password, render-diagnostics and unsaved-changes windows, status-bar render notes, has-unsaved-edits checks | `pdfcer-gui-shelldialogs` (new) | 612 | moved (`password`, `diagnostics`, `unsaved`, `notes`, `dirty`) |
| Window-to-window link (`siblings/wire`) | `pdfcer-gui-siblings` (new) | 325 | moved (`wire`) |
| Card-switches and default-app windows; Insert 3D model and model trust; Redact outside; RC4 edit permission | `pdfcer-gui-settings` (`cardswitches`, `defaultappask`), `-attachments`, `-redact`, `-docprops` (`rc4`) | | moved |
| About, the Open dialogs, close-3D, attachments panel, output preview | stays | | About reads build stamps only the app's build script sets; the rest are wired into app or canvas internals |
| History (`history`, `historymove`) | stays | | the app's undo step |
| Page-set verbs: reorder (`/Annots` order, Tab order, `/Tabs`) | `pdfcer-gui-forms` | 168 | moved (`pdfcer_gui_forms::actions::reorder`; the app keeps `app::actions::reorder`, which binds it to the funnel) |
| Shared edit funnel | `pdfcer-gui-funnel` (new, below every feature crate) | 81 | done |
| Signing (sign, hand sign, evidence, archive timestamp) | `pdfcer-gui-signdialog` (above base; `pdfcer-gui-sign` is below it), `verbs` behind `verbs::Host` | 715 | moved (`verbs::{sign, handsign, evidence, archive}`; the Signatures panel is `pdfcer_gui_signdialog::signatures`; the app keeps the claims and apply arm `app::actions::sign`, which reaches `app.dialogs`, and the `HOST` const) |
| 3D models and attachments | `pdfcer-gui-attachments` (new, above base and funnel; optional `3d` feature forwarded by the app; the models verbs are not 3D-gated, so `pdfcer-gui-3d` would have dropped them from a no-3D build); glTF conversion to `pdfcer_gui_3d::gltf` | 844 | moved (`attachments`, `models`, `model_insert`, `gltf`) |
| Redaction (`redact`, `redactsel`, `redactimg`, the region verb) and the rest of the redaction panel with its appearance section | `pdfcer-gui-redact` | ~330 | moved (`pdfcer_gui_redact::{actions, panel}`; `actions::Host` has three fields the app fills in `app/actions/redaction.rs`, so edits stay behind the funnel and undo) |
| Comments, links, stamps, outward comparison (`annots`, `stamps`, `links`, `comparemark`) | `pdfcer-gui-annots` | ~410 | moved (`pdfcer_gui_annots::{stamps, links, comparemark}` and the stamp-collection window; links and comparemark take a funnel argument; their refusal wording and the links unit tests stay in the app) |
| Remove-metadata window, OCR-models window, output-preview proof section, Import text window | `pdfcer-gui-docprops`, `-ocrdialog` (its model-download feature forwarded by the app), `-printdialog`, `-pages` | | moved |
| Text selection, overlay, shapes | `pdfcer-gui-canvas` | | moved with the canvas (`pdfcer_gui_canvas::{textsel, overlay, shapes}`) |
| Bookmarks (panel, add, edit, reorder, clipboard, destination, actions) | `pdfcer-gui-bookmarks` (new) | 1,052 | moved (`pdfcer_gui_bookmarks::{actions, clip, add, edit, reorder, destination}`) |
| Forms (form pages, reorder, button icon, form fonts) | `pdfcer-gui-forms` | ~360 | moved (`pdfcer_gui_forms::actions::{formpages, reorder, buttonicon, formfonts}`; the app keeps `app::actions::forms`, which reaches `PdfcerApp`) |
| Text edit (commit, reface, replace, add text, block text) | `pdfcer-gui-textedit` | ~860 | moved (`pdfcer_gui_textedit::actions::{replace, textcommit, reface, addtext, blocktext}`; wiring in `app::actions::textedits`); `textstyle` stays because its tests need app fixtures |
| Vector and object verbs (vector and its submodules, group, groupform, delete parts, restack, run split, page content, picture, xobject, stroke style) | `pdfcer-gui-objects` | ~2,700 | moved (`pdfcer_gui_objects::actions`, behind `actions::Host`: three funnels, the erased-footprint preview, the align part filter, the draw layer and the stamp note; wiring in `app::actions::geometry`; the `svg-import` feature is forwarded by the app) |
| Layers (OCG) | `pdfcer-gui-layers` (new): the Layers panel with `layers`, `layerassign` and `layerorder`; `drawlayer` stays | 452 | moved (the panel moved with the verbs, since a verbs-only crate would have no UI; the tree-drop geometry is `pdfcer_gui_treedrop` (64 lines, below both), which layers re-exports as `pdfcer_gui_layers::treedrop`; the app's wiring is `app::actions::layering`) |
| Base wording and modules with one consuming feature crate | each feature crate (`wording`, or the module itself) | | moved: markupswatch, commentnote, measurehover, layersearch, widgetread, redactdestination and the single-consumer `text::*` modules (`pages`, `printdialog`, `export`, `forms`, `redact`, `optimize`, `shelldialogs`, `ocrdialog`, `textedit`, `3d`, `annots`, `objects`, `properties`); stays in base: `text::screenannot`, `soundannot`, `model3d`, `cardstatus`, `bates_batch`, `split_pages`, `import_text` (two consumers with no dependency between them), `text::commands`, shared wording, `settingspages::{preset, text, widgets, keyscatalog}`, `ribbontabs`, `xcut`, `prefs`, `icons`; the settings pages (base keeps `settingspages::{preset, text, widgets, keyscatalog}`), `text::settings`, `text::model3dshot` and the `text::panels` wording have moved to their feature crates (settings, 3d, annots, forms, measure, objects, properties, tags, layers, moves, print, fonts, docprops) |
| Apply, funnel, document, outward, `drawlayer` | stays | | they reach `PdfcerApp` or are the protocol; `drawlayer` is lent to the feature crates as a pointer |
| Wiring | stays | ~1,250 | stays |

The app crate is at 14,950 production lines, under its 40,000 goal. `pdfcer-gui-base` is at 35,372 code lines, under the goal, `pdfcer-gui-canvas` at 17,452, `pdfcer-gui-panels` at 3,331 and `pdfcer-gui-statusbar` at 1,632 (the baseline holds no entry; the workspace has 75 crates; `python tools/gates/check-crate-size.py`). `icons` is the crate `pdfcer-gui-icons`; `rail`, `railmanifest`, `recentfiles`, `menus_wiring` and `text::rail` are in chrome; `formlookband` and `text::formlook` are in forms. Ribbon tabs, the ribbon manifest, command registers, dock persistence and cursor are in `pdfcer-gui-chrome`, the ribbon bands and tool status in `pdfcer-gui-bands`, the clipboard bodies in `pdfcer-gui-clipverbs`, the text and markup format bodies in `pdfcer-gui-formatverbs`, the cross-cutting doc generator in `pdfcer-gui-xcut`, and `measure::{circpick, kind, pick, place, scale}` with `text::tool::{measure_instruction, measure_point_origin}` in `pdfcer-gui-measure`. Its single-feature wording, the settings pages and the panel wording have moved to the feature crates that consume them. The app reaches the moved signature and layer wording through the `crate::signature_text` and `crate::layer_text` re-exports in `crates/pdfcer-gui/src/lib.rs`. `keyscripted` stays in base because moving it would make the app depend on `ui-verify-shell`. `text::commands` is in `pdfcer-gui-textedit`, `commentmodel` in `pdfcer_gui_annots::comments::model`, and `prefs/` with 21 plain modules in `pdfcer-gui-prefs`, a crate below base that depends on foundation, ocr, print and touch and never on base (no forwarders; callers import `pdfcer_gui_prefs`). Left in base: `panelfooter` (3 users) and the shared wording (it needs a crate below base); The ranked remainder is under "Stage 4 end point" below. `text::model3d` and `text::cardstatus` stay because `pdfcer-gui-3d` is an optional dependency of attachments and settings, and Insert 3D model and the graphics-card settings need that wording in builds without it; `python tools/module-graph.py` gives the census.

### Stage 4 end point

Stage 4 continues until the app crate holds only wiring and the base crate only shared protocol and shared wording; every module left in either has a reason below. Sizes are production code lines (`python tools/gates/check-crate-size.py`, `measure`); the projected figures are estimates, not measurements. Coupling was read from `crate::` and `pdfcer_gui_base::` paths, so "clean" means no edge found, to be confirmed by the compiler; trait impls, macros and glob imports are not seen.

| # | Work | Destination | Lines | Needs |
|---|---|---|---|---|
| 1 | app `canvas` and `render` | DONE: `pdfcer-gui-canvas` (flat layout: `src/lib.rs`, with the render cards `card.rs` and `pressure.rs` as modules), above annots, measure, forms, textedit, objects, properties, chrome and outward; callers name `pdfcer_gui_canvas::<module>` and the app holds no alias or glob forwarder | 17,452 | Done. No `Host`: every app item the canvas used was pure or an egui context-memory mailbox and moved down. `MenuHost` is `pdfcer_gui_chrome::menuhost`; the selection-drop mailbox (`selection_released`, `Dropped`, `take_dropped`) is `pdfcer_gui_siblings::selectiondrop`; `dimdisplay::{circular, perimeter}` are in `pdfcer-gui-measure`; `shrinkable_images` is `pdfcer_gui_objects::shrinkable`; `group_primary` is `pdfcer_gui_annots::groupprimary`; `leftout::{uncarried, by_drawing}` are `pdfcer_gui_moves::leftout`; the canvas menu ids are `menuids.rs` and the selection-box mailbox `selectionbox.rs` in the canvas crate. `VectorAction` and `CanvasDecline` are in base `subactions`; `move_items` is in `pdfcer-gui-moves`. The canvas tests that need the app manifest are `crates/pdfcer-gui/src/shell/canvas_tests.rs`. The canvas docs are `docs/modules/pdfcer-gui-canvas`; the render note is `docs/modules/pdfcer-gui-base/render.md` |
| 2 | app `panels` (properties, align, attachments, output_preview) | DONE: `pdfcer-gui-panels`, above canvas | 3,331 | Done. `replaceable` and `OBJECTS_ROW` are in `pdfcer-gui-objects`; the delete, redact, redact-outside and crop region ids are in the canvas; `restyle_or_runs` stays in the app and is passed in as a host |
| 3 | base `icons` | DONE: `pdfcer-gui-icons` above base (consumers: app, 3d, printdialog, layers, chrome); `rail`, `railmanifest`, `recentfiles`, `menus_wiring` and `text::rail` are in `pdfcer-gui-chrome` | 2,235 and 558 | Done |
| 4 | app `status` (status bar) | DONE: `pdfcer-gui-statusbar`, above canvas (feature `test-fixtures`) | 1,632 | Done. The remote-link item reaches it as a `remote_item` closure supplied by the app's frame code; `statusfitting` moved with it |
| 5 | base modules with one feature-crate consumer | DONE at 225 lines (`formlookband` and `text::formlook` to forms), not the surveyed 1,750: feature crates reach base `text::*` through a glob re-export and base-internal `super::` users were missed. Blocked, with the blocker: `text::model3d`, `model3dlook`, `cardstatus` (3d reached via the glob; 3d is optional for settings and attachments); `text::compact_version` (base `text::compact`, `compact_images`); `pageepoch` (opendoc); `multiset` (fieldset, selectionstate); `deskewstep`, `findrequest`, `commentreviewstate` (appaction); `vertexintent` (inkaddress); the export set (writeaction, which appaction uses); the settings set (settingspages, defaultappsetting, assoc); `text::shortcuts` (shortcutsdialog); `text::textannot`, `flattenannot`, `replace` (declined); `text::dimension_groups` (text::panels). Test-only `editlatency`, `hairline` and `rasteroffpage` stay: they test live APIs | | Each blocked module moves only with its blocker |
| 6 | base modules only the app consumes | DONE in part. To `pdfcer-gui-canvas`: `runmenu`, `anchormarks`, `smartselect`, `inkaddress`, `textselbands`, `pickstore`, `pickdepth`, `overlayroles`, `rasterhalo`, `pasteboard`. To `pdfcer-gui-chrome`: `ribbonladder`, `shortcutsdialog`, `reachregister`, `text::{about, phone, toolstatus}`. To `pdfcer-gui-statusbar`: `statusfitting`. To `pdfcer-gui-outward`: `reachout` and `text::reachout` (`pdfcer_gui_outward::reachout`). Closed with a reason, left in base: the clipboard cluster `clipboard`, `clipimage`, `clippaste` (cyclic with base's shared refusal wording, which `declined` embeds through `ModeRefusal`; `clippaste` is also used by pages and textedit), `notepopupmodel` (`pdfcer-gui-annots` sits below canvas and uses it), `panelid` (app, chrome and panels use it), `text::shortcuts` (the settings crate uses it too). No `pdfcer-gui-clipboard` crate is made | | Done or closed |
| 7 | DONE: `shell::manifest` and the View tab are in `pdfcer-gui-chrome` (`pdfcer_gui_chrome::manifest`, `built_in(Parts)`); the ribbon bands `markupband` (split into `mod`, `controls` and `current`), `fontband`, `toolstatus`, `ocrband` and `wordgapband` are in the new `pdfcer-gui-bands` | chrome, bands | 2,834 and 1,126 | `toolstatus` matches on `pdfcer_gui_canvas::tool::CanvasTool` and canvas depends on chrome, so no band can sit in chrome; the bands sit above canvas. The manifest takes the app's menus and the OCR-layer command through `Parts`, and the app composes it in `shell::built_in`. No forwarders: callers name the real crates |
| 8 | DONE: `ospaste` (with `ospaste/pages`), `clipboard` and `snapshotclip` are in the new `pdfcer-gui-clipverbs`; `textformat` and `format` are in the new `pdfcer-gui-formatverbs` | clipverbs, formatverbs | 960 and 725 | No `Host` through `PdfcerApp`: the bodies are free functions that take what they use as arguments (the seam is `status`, `capabilities()`, `font_change`, `markup_change`, `adopt_created()`). `pdfcer-gui-textedit` cannot host them: they call canvas, statusbar and panels, and canvas depends on textedit, so the new crates sit above all three. `format` dispatch is split into per-family functions |

Measured at the end of items 1 to 6: app 18,039, base 35,376, canvas 17,452, panels 3,321, statusbar 1,632 (`measure()` in `tools/gates/check-crate-size.py`).

Measured after items 7 and 8: app 14,950, base 35,372, canvas 17,452, panels 3,331, statusbar 1,632, chrome 2,834, bands 1,126, clipverbs 960, formatverbs 725 (75 crates, `python tools/gates/check-crate-size.py`).

Canvas crate (item 1) was built in six stages, each compiling: the move-downs listed in item 1; de-aliasing the explicit and then the glob forwarders inside canvas (about 280 outside references went through them); relocating the app-manifest tests and pointing fixture users at base; creating the crate and re-pointing every hard-coded gate scan root; records and docs.

Harness debt: `verb-coverage.py` reports 0 `EditSession` verbs whatever it scans, because it reads `pdfcer-core/src/edit.rs` and the verbs live in the engine's session crate; `check-design-pointers.py` scans `tools/*/` and not `crates/`; `security-coverage.py` crashes on the Windows console encoding unless `PYTHONIOENCODING=utf-8` is set; the app tests `no_call_site_builds_its_own_options` and the settings walks cover app, base, print, forms, canvas, panels, statusbar, chrome and outward from a hand list, so other feature crates are outside them. The command `cargo test -p pdfcer-gui-base -p pdfcer-gui-canvas -p pdfcer-gui-chrome -p pdfcer-gui-outward -p pdfcer-gui-statusbar` fails to compile in `pdfcer-gui-objects` `actions/picture.rs`: the `svg-import` feature reaches base by feature unification but the objects crate's own match arms do not cover it, and the whole-workspace run compiles; being fixed. `pdfcer-gui-canvas` has a `test-hooks` feature under which (or `cfg(test)`) `clipshared::read` returns no clipboard; the app enables it from its dev-dependencies, so its paste tests do not read the machine's clipboard. The coverage scanners (`security-coverage.py`, `check-backlog-verdict-drift.py`, settings-funnel, ui-strings, theme-colors, unit-conversion, unreachable-refusals, trace-names, texture-census, engine-api-drift) glob every `pdfcer-gui*` crate. Doc debt: six "Design and rationale" pointers under `crates/` name a missing file (base `regionaction.rs` and `stripcache.rs`, the three `printpresets.rs` files, redact `text/region.rs`; found by a manual scan, since the gate does not read `crates/`).

Items 7 and 8 are built (Ken, 2026-12-30: the two pieces are to be crated). Item 7 moved the ribbon bands to `pdfcer-gui-bands` and `shell::manifest` to `pdfcer-gui-chrome`; item 8 moved the clipboard dispatch bodies to `pdfcer-gui-clipverbs` and the text and markup format bodies to `pdfcer-gui-formatverbs`. The argument for each destination is in the rows above and in the new crates' module docs. The second-level question (does a crate made so far divide again along a logical seam) is open under O482 in `OPERATOR_REQUESTS.md`; the survey is the next section.

#### What stays, and why

The app crate:

- `app::dispatch` (2,106) is command dispatch on `PdfcerApp`: the wiring.
- `app::actions` (2,171): `apply` applies `Action`s to `PdfcerApp`; the rest fills each feature crate's `Host` and the funnel.
- `shell::commands` (1,395) and `shell::menus` (171): command registration and the menu host, named by the `handles` and `claims` arms of dispatch.
- `dialogs` (1,754): the feature crates' hosts, the Open dialogs (wired to prefs, settings and files) and About (build stamps only the app's build script sets).
- The `app` remainder (about 6,800: siblings, surfaces, remote, frame, modes, lifecycle, conditions, save, settle, construct, documents): `impl PdfcerApp`, the frame loop and lifecycle.
- `text` (menus, settings, and the test-only `glyphs`, which needs egui font features only the app enables), `lib`, `main`, `insets`, `softkeys`, `reopen`.

The base crate:

- The shared `text` wording (`text`, 14,035 code lines): several feature crates use it, and the `Declined` enum embeds a refusal type from a dozen wording modules, which pins them below every feature crate.
- The shared protocol: `opendoc`, `appaction`, `declined`, `dialoghost`, `editdisclosure`, `subactions`, `settings`, `viewer`, `entry` (9 to 25 consumers each).
- `editmodel`, `objectsummary`, `tagtree`, `markuppalette`, `formedit` and the `text::{formfield, textannot, flattenannot, replace, dimension_groups}` modules: `appaction`, `declined`, `subactions`, `canvastarget`, `pick`, `objectprovider` and `opendoc` carry their types, so a move is cyclic.
- `objectprovider` (3 consumers, 7 base-internal users); `renderworker`, `pressure`, `raster*`, `renderstrip`, `stripschedule`, `stripcache`, `doccache`, `overprintseed`, which `opendoc` holds; `settingspages` (5 consumers).
- `keyscripted`, on purpose: it serves the app and `ui-verify-shell`.
- `swatch`, `deepanchor`, `viewframe`, `layeroverride` and 13 small `text::*` files, used only inside base by modules that stay.
- `editlatency`, `hairline` and `rasteroffpage` have no production lines.

Other crates: `pdfcer-gui-3d` and `ui-verify-objects` are each one feature or one check family under half the cap; the rest are under 13,500 lines and single-purpose.

#### Second-level survey

A static survey of the working tree (nothing compiled; edges are path references counted by script, a lower bound, so the compiler still has to confirm each seam). It proposes 32 splits making 38 new crates, plus one dependency to delete and two clusters to move into existing crates. No crate is over the cap; the case is ownership and rebuild fan-out, not size. Lines are production code lines (`python tools/gates/check-crate-size.py`, `measure`).

Batch 0, serial, first: the canvas depends on `-attachments` for one name (`AttachmentAction`, which is a base type), so repoint it and drop the dependency; make the four hand-kept crate lists in the gates (`check-engine-api-drift.py`, `check-settings-funnel.py`, `check-trace-names.py`, `check-unreachable-refusals.py`) read the workspace members, since a crate missing from them is silently unchecked; then A7 page scope.

| Rank | Split | Lines moved | Risk, effort |
|---|---|---|---|
| A1 | printdialog: prepress and preflight to `pdfcer-gui-prepress` | 3,214 | low, small |
| A2 | textedit: command wording to `pdfcer-gui-commandtext` | 2,189 | low, small |
| A3 | forms: dialogs and actions to `pdfcer-gui-formdialogs` | 3,873 | low, medium |
| A4 | pages: dialogs and actions to `pdfcer-gui-pagedialogs` | 5,999 | low, medium |
| A5 | objects: verbs to `pdfcer-gui-objectverbs` | 3,114 | low, medium |
| A6 | statusbar: `decline` to `pdfcer-gui-decline` | about 370 | low, small |
| A7 | ocrdialog: `pdfcer-gui-pagescope` and `pdfcer-gui-deskew` | about 224 and 1,063 | low, small |
| A8 | properties: form-field rows to `pdfcer-gui-fieldprops` | 3,608 | low, medium |
| A9 | base clipboard to `pdfcer-gui-clipboard`; canvas clipboard to `pdfcer-gui-objectclip` | 1,820 and 671 | medium, medium |
| A10 | annots: `pdfcer-gui-markuptools` and `pdfcer-gui-comments` | 1,467 and about 2,460 | low to medium, medium |
| A11 | canvas: `pdfcer-gui-tools`, `-pageview`, `-canvasedits` | 991, 1,860, 2,966 | medium, large, serial |
| A12 | canvas and panels: ink preview to `pdfcer-gui-inkview` (needs A1, A11) | 1,447 | medium, medium |
| A13 | textedit: find to `pdfcer-gui-find` | 1,282 | low, small |
| A14 | signdialog and base: Protect to `pdfcer-gui-protect` | about 1,170 | low, small |
| A15 | base: `dialoghost` and `pointerscripted` to `pdfcer-gui-dialoghost` | 992 | low, small |
| A16 | base: render worker, raster, memory pressure to `pdfcer-gui-render` | 2,031 | medium, medium |
| A17 | print: layout, dialog and wording to `pdfcer-gui-printlayout`; the largest rebuild saving (a print wording edit rebuilds 39 packages today) | about 3,650 | medium, medium |
| B1 to B9 | doubtful, crated under Ken's preference: fontembed (802), privacy (823), alignpanel (838), rulers (586), textprops (1,133), trust (651), colourpick (731), acrobat (588), modelfile (236) | each small | each with a stated catch |
| B10 | base wording to `pdfcer-gui-text`, egui-shell `theme` to `egui-theme`: conditional, decided last | 14,035 and 784 | see below |
| C1 to C5 | `ui-verify` families: navigation (7,831), optimize (3,644), export (3,701), clipboard (3,436), prepress (2,649) | 21,261 | 0 edges each |

Batches: 1 is ten parallel lanes (A1, A2 then A13 then B5, A3, A4, A6, A7 deskew, A5, B4 B1 B2, A17, C1 to C5); 2 is A8, A10 markuptools, A14 and B9; 3 is serial in base (A15, A16, A9, B6 to B8, M2); 4 is serial in the canvas (A9 objectclip, M1, A11, then A10 comments, B3, A12); 5 re-measures and then decides B10. One integrator edits `Cargo.toml`, the app's import sites, the gate lists, the baselines and shared documents; gates run between batches. If only some is wanted, the best return per edit is item 0, A1, A2, A3, A4, A6, A7 and A17.

Every new crate also updates: `members`, the app's `Cargo.toml`, the path-pinned gate lists (`code-structure-baseline.txt`, `conventions.list`, `completeness-snapshot.txt`, `engine-api-snapshot.txt`, `core-placement-wiring.txt`, `core-facades-going.txt`, `unreachable-refusals.txt`, `check-scroll-row-wrapping.sh`, `check-orphan-docs.py`), `docs/modules/<crate>/`, `THIRD_PARTY_LICENSES.md`, `PROJECT_PLAN.md`'s fold-in list, and this document's "What stays, and why". Baseline entries change path only; sizes must not rise.

What stays whole, and why:

- **The 3D viewer (15,648 lines), except `assembly` and `gltf` (B9).** About 35 `impl ModelView` blocks across the model files share private fields, and an inherent impl cannot leave the crate that defines the type. Splitting measuring, navigation and GPU drawing needs `ModelView` broken into per-feature state first, which is a rewrite and not a crate move.
- **egui-shell's dock apart from the ribbon (dock, tabstrip and layout, 5,137 of 12,279).** The dock reaches the ribbon side 38 times, including `manifest::{Item, Rail, RailFold}`, `commands::ConditionSet`, `ribbon::{IconPainter, IconRequest}` and `ribbon::band::selected_condition`, because the rail in the dock is drawn from the ribbon's manifest; the app and chrome use both.
- **The app crate (14,950).** 14,526 lines are one cycle through `impl PdfcerApp`: wiring.
- **The base wording split (B10).** The shared wording (14,035 lines, 40% of base) would sit below base, so a wording edit still rebuilds everything, and it names about 271 base items (annotation kinds, object summaries, protect, redact and clipboard refusals, constraint and colour types) that would need a further types crate beneath it. It waits for a re-measure at the end of batch 5, after the other splits have taken their wording with them.
- **Other whole crates**, each with its reason: export (5,126; only the app uses the families), prefs (4,749; one settings record), signdialog less A14 (`sign` and `handsign` share `Host` and base's signing state), settings (one window, one user), layers (panel and verbs reference each other through wording), redact (one feature), ocr (model types and wording interlock), icons (drawing depends on `IconWeight`), chrome less M1 (one job), `ui-verify-core` (42 modules in one cycle), `ui-verify-model3d` (57 of 60 modules join through the shared viewer window). Merges considered and rejected: funnel into base, treedrop, moves, readmode.

The shared funnel is `pdfcer-gui-funnel` (81 code lines, depends on
`pdfcer-gui-base`). It sits below every feature crate because a type they all
share needs a crate they all depend on, and `pdfcer-gui-base` was at its ratchet
(71,750 code lines), so the type has a crate of its own. The five pointers are required, not `Option`, because the
app fills all of them from one generic constructor. Measure, ocrdialog,
printdialog, pages, forms, annots and textedit use it; the old measure and
ocrdialog funnel paths re-export it. Design: `docs/modules/pdfcer-gui-funnel/lib.md`.
