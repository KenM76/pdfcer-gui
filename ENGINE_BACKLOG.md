# ENGINE_BACKLOG.md — every capability the engine says it has and this shell does not, and what we decided about each

**Written 2026-09-04, in answer to a failure rather than a question.**

On 2026-09-03 the operator asked the **engine** session for PNG / JPEG / SVG
export and for copy-paste of vector graphics into Word and a drawing program. The engine
shipped all of it the same day, across four passes, and sent a note — *"here is
what a shell wires"* — with the call for every capability, the clipboard format
order validated against a real Word paste, and a worked example.

**This shell built none of it and had no row for it.** It was found a day later
only because somebody happened to read the request folder for an unrelated
reason. It is now `OPERATOR_REQUESTS.md` O120.

The same morning, two new engine verbs — `set_encryption` and `set_permissions` —
arrived with **no note at all**, and *those were caught immediately*, by
`tools/gates/check-verb-coverage.sh`, because that gate reads the engine's API
and fails when this shell names none of it.

> ⇒ **★★★ A capability announced in prose has no such gate. A capability
> announced in an API does.** That asymmetry is the defect this file and
> `tools/gates/check-engine-backlog.sh` exist to close.

---

## ★★★ The measurement that already existed and was not read

`D:\Dev\pdfcer\docs\FEATURES.md` is a table whose first three columns are
`core | cli | gui`. **A row reading `[x]` under `core` and `[ ]` under `gui` is
the engine stating, in a machine-readable place, that it has something this
shell does not.**

That is not a note in a folder. It is a checkbox, in a file the engine's own
librarian updates on every filing, and it has been sitting there the whole time.
Nothing here read it.

**Measured at 2026-09-04: 259 table rows in that file, of which 90 read
`[x] core` and `[ ] gui`.** ★★★ **Re-measured 2026-09-05: it is now 34** — the
engine ticked 63 of those boxes on 2026-09-04, so this paragraph's own number
was out by a factor of nearly three within a day, which is the standing rule
below demonstrating itself in the sentence that states it. Re-measure before
quoting the number —
`bash tools/gates/check-engine-backlog.sh` prints it on every run, and this
project has a standing rule about counts in prose going stale while the prose
around them stays true.

⇒ **This file gives each of those rows a verdict and a reason in one
sentence**. ★ **Re-measured 2026-09-10, third walk of that day: 161 entries, against 64 live
`[x] core / [ ] gui` rows, with 96 entries matching no current row — a box since
ticked, or opening words since reworded — and every one of those kept, because
the argument is the valuable part.** (Was *"158 entries,
answering 61 live rows plus 97"* earlier the same day, and *"97 entries today,
answering 34 live rows plus 63"* on 2026-09-05 — true when each was written.
★ **And note the shape of these figures rather than their
values: a register entry can outlive the row it answers, and a new row can
arrive with no entry at all, so neither number is derivable from the other and
neither is derivable from how many rows a session added.**) ⇒ **Both
are printed by `bash tools/gates/check-engine-backlog.sh` on every run, and the
five verdict headings by `python tools/walk-engine-backlog.py`.** Neither is a
number to retype. ⇒ A register entry is a verdict and a reason, and nothing
else. It is deliberately the same shape as
`EDITABLE_SURFACES.md`'s misses table, for the same reason: *the argument is the
valuable part*, and a register whose rows carry only a status trains the next
session to re-derive a conclusion somebody already reached.

---

## ★★ What the engine's `gui` column is worth, stated plainly

The single largest finding of this triage is that **the column is badly stale in
one direction**, and it is worth being precise about which:

- **A `[x]` is trustworthy.** The engine's own ticking bar is *"a row is ticked
  only when an operator can reach it in a real `pdfcer-gui` build — not when the
  code exists, not when a test passes"*, and nothing ticks itself.
- **A `[ ]` is a negative existential and is falsifiable by nothing.** The engine
  says so in its own header, about its own file: *"`[x]` is falsifiable by the
  build — delete the function, tests go red. `[ ]` is falsifiable by **nothing**:
  no test, no gate, no compiler notices a capability arriving."*
- **And a `[ ]` about a repository the engine does not build decays fastest of
  all.** That is not a criticism, it is a structural fact both projects have
  written up: a verdict about a repository this project does not build has no
  falsifier here and rots silently regardless of diligence on either side.

**Sixty-five of the ninety rows turned out to be reachable in this shell today** (★ 64 on the day this was written; the encryption-authoring row moved out of `blocked` the same day, on the operator's O119 ruling).
Some by weeks. The engine's evidence for a dozen of them is a single dated sweep
— *"confirmed 2026-08-19"* — taken before the work landed, and an absence
measured once is a claim with a date on it.

⇒ ★★★ **This file therefore runs in both directions.** Its `wanted` rows are
work for us. Its `shipped` rows are a **report back to the engine**, and sending
them is part of discharging this file rather than an optional courtesy: every
stale `[ ]` there is a row that will be quoted at somebody as a gap.

---

## ★★★ The five verdicts, and why there are five rather than three

Three verdicts were asked for. A fourth (`unknown`) was asked for as the honest
escape hatch. **A fifth was unavoidable, and refusing to add it would have meant
knowingly writing a wrong label ninety-six times out of a hundred rows.**

| verdict | means | and specifically |
|---|---|---|
| `wanted` | A real gap somebody should schedule. | The engine has it, an operator would use it, nobody has filed it. |
| `declined` | Deliberately not a GUI surface, with the argument. | The argument is the row. A `declined` with a bare verdict is worse than no row. |
| `blocked` | Wanted, but waiting on something **named**. | An operator ruling, or another surface that must exist first. The blocker is named or it is not a `blocked`. |
| `unknown` | Could not be settled, and saying so beats guessing. | An honest `unknown` is worth more than a guessed `declined`. |
| `shipped` | **The engine's `[ ]` is stale — an operator can reach it today.** | The row names the surface or the call site, and the date where this project's own record carries one. |

★★ **`shipped` is not an invention; it is `EDITABLE_SURFACES.md`'s own
vocabulary.** That register keeps rows for verbs that have *stopped* being
misses, marked SHIPPED, and states why: *"the argument is the valuable part: a
row saying why a verb was left alone for a fortnight is what stops the next
session re-deriving the same conclusion, or worse, reversing it without knowing
one was ever reached."* The same rule applies here, and it is why **no row is
ever deleted from this file** — a row whose `gui` box gets ticked keeps its
argument.

★ **Why not fold `shipped` into `declined`.** Because they say opposite things to
the next reader. `declined` means *do not build this*. `shipped` means *this is
built; go and tell the engine its column is wrong*. Collapsing them would hide
the largest actionable finding here inside the verdict that means "settled,
move on" — which is precisely the silence this project keeps paying for.

---

## ★★ Why nothing is `unknown`, which is itself a claim

**The `unknown` section is empty, and that deserves suspicion rather than
credit.** It was not for want of trying to use it. The evidence available for
every row was: the engine's own prose in the row (which frequently *states* the
verdict, and where it does it is quoted rather than re-derived); this project's
`FEATURES.md`, `EDITABLE_SURFACES.md` and `OPERATOR_REQUESTS.md`, which record
reachability with dates; and a call-site search over `crates/pdfcer-gui/src` for
the verb the row names.

**Two rows came closest to `unknown` and are named here so a reader can
challenge them rather than having to find them:**

1. *"Edit an image, text run or pasted object added in THIS session"* — verdict
   `shipped`, and it is the only `shipped` row whose evidence is a **linked
   revision** rather than a surface. The fix is entirely engine-side and needs no
   control of ours; `Cargo.lock` pins `04f7ec0`, well past `Pass 186.0`. There is
   no driven check of this project that asserts it. **If one verdict in this file
   is to be overturned, overturn that one.**
2. *"List the form XObjects a page paints"* — verdict `wanted`, and the argument
   for `declined` is real: this shell already discloses `invocations=` and
   `pages=` at the moment of an in-form text edit, which is where the number
   matters. It is `wanted` because a standing listing answers the question
   *before* the tool is picked up, and on a thirty-six-sheet SolidWorks set that
   is a different question.

---

## ★★★ What a `shipped` verdict rests on, and what it does not prove

Stated as plainly as `EDITABLE_SURFACES.md` states the same caveat about its own
instrument, because the two are the same caveat:

- **A named call site in `app::actions::*` or `panels::*` means the verb is
  reached through this shell's funnel** — an undo entry, a cache invalidation, a
  disclosure. That is much stronger than a bare grep hit, and every `shipped` row
  below cites one, a dated record in this project's own `FEATURES.md`, or an
  `OPERATOR_REQUESTS.md` row marked DRIVEN.
- **It does not prove an operator can reach it.** A call site behind a condition
  nothing sets is a call site and is dead in the running program. Only
  `tools/ui-verify`, driving the real binary, answers that — and this file was
  compiled without running it.
- ⇒ **So `shipped` here means *"the engine's `[ ]` is not supported by this
  repository's contents"*, which is enough to make the engine's row a claim
  worth re-checking, and is not enough on its own to tick their box.** Where a
  row's evidence is a **driven** check this project has run, the row says so.

---

## The gate, and why this file cannot be allowed to go quiet

`tools/gates/check-engine-backlog.sh` parses the live `FEATURES.md`, collects
every `[x] core / [ ] gui` row, and **fails when one is not accounted for
here**. It is deliberately weak in one direction and strong in the other, in
exactly the way `check-verb-coverage.sh` is:

- **Weak**: it does not judge the verdict. A row saying `declined` because
  somebody could not be bothered passes. This gate cannot read English and must
  not pretend to.
- **Strong**: a capability that appears in the engine's table and is discussed
  **nowhere** fails the build on the first `git pull` in the engine's checkout
  that brings it. Somebody has to look at it and write a sentence — which is the
  entire mechanism, and is exactly what did not happen on 2026-09-03.

The gate's row key is the **opening clause** of a row, not the whole row; its
header states why at length, and the short version is that the engine's prose
churns in the tail and is stable at the head. When the gate reports a row it
cannot find, read its message before adding anything: *a reworded row and a new
row look identical to a key and are opposite acts.*

★ **Re-run the gate before quoting any number in this file.** The engine files
daily.

---

## The tally — how it is kept, in one place

**Run `python tools/walk-engine-backlog.py`.** It counts the rows under each
`## \`verdict\`` heading, compares them against the figure that heading claims,
and prints which one disagrees. `--at HEAD` walks what is committed instead of
the working tree, which is how *rows this session added* are told apart from
*rows that were already uncounted*. `--check` exits non-zero on a disagreement,
which is what a gate would call.

**The rule, in one command:** when you file a row, run
`python tools/walk-engine-backlog.py --write YYYY-MM-DD` **in the same edit**.
It rewrites all five headings from the walk it just did, keeping each heading's
sub-label verbatim, so there is no hand edit left to get wrong. Do **not** move a
figure by adding to the one that was there — a figure obtained by arithmetic from
a figure nobody re-measured is not a measurement, and that is precisely how the
seventh recurrence passed a review.

**Why this is a script and not a paragraph.** These five headings went wrong
seven times between 2026-09-05 and 2026-09-10. The first six were "somebody
filed a row and left the heading alone"; the seventh was a commit that *did*
rewrite all five headings in the same edit and was *still* wrong, because it
moved them arithmetically and one of its inserted rows had replaced an existing
one. Each recurrence was answered with more prose about the recurrence, which
then also had to be kept in sync — and the walk itself had been specified in
this file, in prose, as *"fifteen lines of Python"* nobody could run. ⇒ **A rule
described in prose is a rule that will be approximated.** The answer is
the script, and the history above is all of the history that is worth keeping.

⚠ **Read what the walk does NOT measure.** It counts a row by the section it
sits in, never by the verdict its body states — the same blind spot
`check-engine-backlog.sh` has, which proves each row is *accounted for* and
proves nothing about whether the account is true. A large `wanted` figure is not
a claim that sixty things are unbuilt.

---

## `wanted` — a real gap — **62 of 162** <!-- counted by tools/walk-engine-backlog.py, 2026-09-10; do not retype -->

A real gap. The engine has it, an operator would use it, and nobody has scheduled it. **These are the rows to read if you are choosing what to build next.**

### Document & pages

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| **Sign into a pre-placed empty signature field** — `SignRequest::field_name` / `pdfcer sign --field-name` … | **✅ WIRED AND DRIVEN 2026-09-06 — File > Security > `Sign…`, third placement option.** Pin `d6b998f` (v0.42.0), engine `Pass 10.13`. `crate::sign::read_empty_signature_fields` lists every `/FT /Sig` field with no `/V`; `crate::sign::Placement` is a three-arm enum so `visible` and `field_name` cannot both be sent. ★★★ The refusal wording is the load-bearing part: `crate::text::sign::author_imposed` names the person who prepared the document before it names pdfcer and quotes the engine's message verbatim, because the engine is deliberately stricter than Acrobat — he will meet refusals on documents Acrobat would sign, and the sentence must say the author's own constraint refused it. Held by `an_author_imposed_refusal_names_the_author_and_not_pdfcer`. Driven by `tools/ui-verify` phases E and F, which read the signature back under the author's own field name `SignHere`; falsified by dropping `field_name`, when phase F read `Signature1`. |
| Set a page's size (`/MediaBox`) — writing a value equal … | No operator-facing page-size control exists. `set_media_box` is called in exactly one place — `app::blank`, sizing a **new** blank document — so the verb is linked and the surface is not: a drawing that arrives on the wrong sheet size cannot be put right here. The Pages panel's context menu is where it belongs, beside rotate and extract. |
| **Re-open a self-contradicting file under a chosen load policy** — `LoadOptions`, `LoadOptions::new()`, `Document::load_with_options(path, password, options)` and `Document::from_bytes_with_options(buf, password, options)` (engine `Pass 283.0`) … | **`wanted` — the second half of a capability whose first half shipped here 2026-09-09.** `load_anomalies()` is read live by `app::status::anomalies`, so the operator sees pdfcer decided; there is nowhere to say *use the other one*. ★★ The intervention is a re-load, not an edit — `LoadOptions` says a parse-time decision cannot be edited afterwards because the discarded branch was never built. Needs a third loader arm beside `Document::load` in `app::lifecycle::open_path_inner`, and `lifecycle.rs` sits at exactly 1500 lines, the `check-file-size.sh` ceiling, so a seam must be found first; a decided answer for re-loading a dirty `EditSession`; and a control in Document properties, per R8b rule 4. ⚠ `LoadOptions` is `#[non_exhaustive]` with a deliberately non-derived `Default` — build it via `LoadOptions::new()`, never a struct literal. |
| **Offer the operator the value pdfcer discarded** — `DuplicateKeyPolicy::{KeepLast, KeepFirst, Refuse}`, `LoadOptions::with_duplicate_keys(policy)` … | **`wanted`, and the only one of the four load anomalies with a second reading to offer.** `LoadAnomaly::DuplicateDictKey` carries both values, Document properties prints both, and the missing verb is one line: re-load the same bytes under `LoadOptions::new().with_duplicate_keys(DuplicateKeyPolicy::KeepFirst)`. ★★ The `KeepLast` default is sourced, not assumed: qpdf, pdf.js and pdfium all keep the last occurrence and none refuses the file, and the engine retracted its earlier §7.5.6 argument as *“an analogy dressed as a citation”* — so any control says *pdfcer picked the one other readers pick*, never *the spec says last*. ★★★ `DuplicateKeyPolicy::Refuse` is the enum's own `Default`, the behaviour that refused his 46 KB drawing over one repeated `/PageMode` — never an offered choice here. ⚠ `with_duplicate_keys` sets ONE policy per load, so the offer is *take the first value everywhere*, not a per-key checkbox. |

### Text

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| **Import a plain-text file INTO a PDF as pages** — the other half of "export/import as text" (`EditSession::place_text(text, &PageTemplate, InsertPosition)`, `pdfcer place-text`) … | **wanted, and it closes a loop this shell already half-has.** File ▸ Export ▸ Text ships; the return journey does not, so a drawing register can leave pdfcer as text and cannot come back. ⚠ The clause that stood here — the engine shipped past our pin unannounced — was false; superseded, not deleted. Re-measured 2026-09-06: reply file and engine commit `cd3933c` both 20:26, the `FEATURES.md` row 20:40 — the note came first; the gate agreed fourteen minutes later. ★★ The remaining API drift is `pdfcer_core::text_edit::placetext` (63 items) and `CommandKind::PlaceText`. `PlaceTextReport`'s 23 fields are the rule-4 disclosure; `NoColumn` and `PageTooShort` are chooser problems answerable before the press. ⚠ The one-undo fold is checked, not assumed — past 255 pages every page still places but `coalesced == false`. ⬜ Needs File ▸ Import, a `PageTemplate` chooser (his sheets are A1) and `InsertPosition`. |
| List the form XObjects a page paints, and how many places … | The engine answers *"how many places paint this form?"* only where this shell already asks it — `canvas::textedit::report` prints `invocations=` and `pages=` at the moment of an in-form **text** edit, via `text_edit::invocation_set`. There is no standing listing. ★ That matters more than it sounds on a SolidWorks set, where one title block is a single form drawn on thirty-six sheets: the operator wants to know the blast radius **before** picking up the tool, not in the disclosure afterwards. |
| **`/ToUnicode` partial inversion** — a composite font's character map is inverted per CHARACTER, not per font … | **A real gap, and it is in the pin already — `56dde4d` IS `Pass 256.1`.** The engine now refuses an `edit_text` at the ambiguous character, naming every candidate code (`RInvTrigger::Ambiguous`), not the whole font; only a wholly uninvertible map refuses everything, and `edit-text` reaches it with no new flag. **The gap is the sentence the operator never sees:** nothing in `crates/pdfcer-gui` mentions `RInvTrigger`, `partial_inverse` or `ambiguous_chars` (grepped 2026-09-05), so a refusal that could say *'this one character is not addressable, the rest of the font edits'* still arrives through `EditRefusal::of`'s four coarse buckets. That sentence is the work. `ToUnicodeCMap::partial_inverse` splits a map into `unambiguous` (the editable set), `ambiguous`, `multi_char_codes` and `empty_codes`; `CompositeEncoding::ambiguous_chars` asks the same of an encoding, and is the call an operator-facing sentence would make. ⚠ Named, not implied; not this track's subject. |
| **Edit text across show operators** — a `find` matches across consecutive … | **UNBLOCKED 2026-09-05 — the pin moved and this row's own blocker is discharged.** `Cargo.lock` now reads `56dde4d`, so the capability is in the build this shell compiles; the *'not in the pinned build'* claim is superseded rather than deleted, because a corrected claim whose history is erased cannot be audited. **Was: blocked on the engine pin, and only on that.** This is `Pass 256.0`, the engine's answer to `OPERATOR_REQUESTS.md` **O140** — his *"I try to edit the edit is not accepted"* on a document written ONE GLYPH PER SHOW OPERATOR, which is what `EditRefusal::SplitAcrossPieces` exists to explain. **What it costs now: re-measurement.** `EditReport::operators_spanned` is new and wants disclosing (rule 4), and `Plan::one_operator` stops being the thing that routes `SplitAcrossPieces`, so O140's sentence must be re-derived from the engine's answer rather than deleted on the assumption it is dead. |
| **Ask which face can hold the text about to be TYPED**, not only the text … | **UNBLOCKED 2026-09-05 — `Cargo.lock` now reads `56dde4d`, so the capability is in the build this shell compiles.** Verdict **wanted**. `preview_font_resources_for(page, find, pinned_span, candidate)` is the engine's reply to this project's own request, filed while building **O141**, and it closes the one honest limit the offer carries: `panels::properties::refusedchar` coverage-tests faces against the characters ALREADY in the run, so a row can be a face that then refuses the operator's `€`. Cost: one call swapped in `canvas::textedit::pin::font_preflight` with the refused character as candidate, and `refused_char_untested` DELETED with its test. ★★★ The reply carried more than was asked — `FontPreflight.standard_14` gives a `Std14Entry` per standard-14 face whose `presence` separates `OnPage` from `WouldBeAdded`, which is O47's operator licence decision, and nothing here reads it. The two should land together. |

### Vector objects (drawing-program-style editing)

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| Selectable-object diagnostics: when the model disagrees with the canvas. Four … | **One of the four is surfaced and three are not.** `app::status::notes::findings` reports `oc_sections_hidden` — content on a layer the operator's own file hid — among its nine render findings. `paths_with_undecoded_colour`, `paths_invisible_by_alpha` and `shadings_unmodelled` are nowhere, and they are the three that say *the object list and the picture disagree*, which is the one class of confusion an operator cannot diagnose by looking harder. The surface already exists: the Render-diagnostics dialog. |

### ce dimensions

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| Move, insert or remove a vertex on a placed perimeter/path ce … | **✅ CLOSED 2026-09-05. All three verbs are wired.** `app::actions::dimensions` calls `move_dimension_vertex`, `insert_dimension_vertex` and `remove_dimension_vertex`, raised by `canvas::dimdrag::count_edit` on a Ctrl-drag and a Ctrl+Shift-drag from a corner handle with the Points tool armed. `vertex_edit_preview` is asked on every frame — the engine's own advice, *"grey the menu item from `vertex_edit_preview` rather than catch the error"*, applied to a gesture rather than to a menu — so the preview never promises a shape the release would refuse, and a refusal is a sentence (`Declined::VertexEditRefused`) rather than a silence. ⬜ The DISCOVERABLE form is still missing: the engine describes both verbs as *"what a right-click on a segment/vertex offers"*, and `canvas::menus` has no such items. See `OPERATOR_REQUESTS.md` O132. |

### Annotations & markup

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| **A stamp's label size is a property, not a derivative of the box it was drawn in — and the box follows the text, not the reverse** (`Pass 287.0`, `1bbb7c1`, 2026-09-09): `TextAnnotSpec::Stamp` takes `style: StampStyle` and `StampFit` | ✅ **WIRED 2026-09-10 — all three fits are offered, and re-sizing a placed stamp is built too.** **What closed it:** pin `e7b1195` (v0.51.0) carrying `Pass 291.0` + `292.0` (`c11c1aa`), wired in `4eb7225` — `canvas::stampfit::FITS` offers `GrowToText` / `ShrinkToBox` / `ClipToBox`, and `annots::textannotstyle` turns `LabelShrunk` and `LabelClipped` into an off-canvas sentence. **Was _“only `GrowToText` is offered; the shrinking fits could not be disclosed at pin `d4a4e3b`”_** — superseded, not deleted: true of that pin, and the reason the request was filed. ★★★ The Size chooser (`text-annot.stamp-size`, driven by `stamp_size_reaches_the_engine`) still defaults to the DERIVED size rather than `StampStyle::default()`'s flat 12 pt, which would silently have shrunk every stamp on his drawings. ⚠ `fit` is unrecoverable from a file, so the chooser opens on `stampfit::DEFAULT` and implies no stored value. |
| **A placed stamp's label size can now be read back, and changed by a restyle — not fixed forever at authoring time** (`Pass 292.0`, `c11c1aa`, 2026-09-10): `stamp_label_parameters`, `font_size`/`stamp_fit`, `StampLabelFit`. | ✅ **WIRED AND DRIVEN 2026-09-10 — the ★★★ below is DELIVERED, not pending.** The silent data-destroying defect is fixed in the build this shell ships: `set_text_annot_style` read a `/Stamp`'s `label: None` as *no custom label*, so recolouring `APPROVED FOR CONSTRUCTION` saved it as `DRAFT`. `Cargo.lock` pins `e7b1195`, past `c11c1aa` — the pin bump alone carried it. ⚠ **A sweep of his own files is still owed**: anything restyled on an earlier build may already be saved with the wrong words, and `list-annotations` prints `stamp_label=`. The rest is built: size read via `stamp_label_parameters` (`panels::properties::markup:713`), written via `TextAnnotStyle::font_size`; `ShrinkToBox` / `ClipToBox` are offerable because `StampLabelFit` reports a shrink or clip off-canvas. Driven by `ui-verify`'s `stamp_size_properties`. ⚠ `fit` stays unrecoverable, so the chooser opens on the default. |
| **Change a placed sticky note's icon and colour, and read `/C` / `/Name` on any subtype** — `set_text_annot_style` … | **wanted, and it is the oldest open item on this shell's own list.** `request_a_sticky_notes_icon_and_colour_cannot_be_changed.md` was filed 2026-09-05 and answered 2026-09-06 (`Pass 253.2`, `fe746ec`). Today `canvas::textannot` hardcodes `StickyIcon::default()` and a stamp's `/Name` is fixed at author time, so a note placed with the wrong icon can only be deleted and redrawn. ★ Two surfaces, not one: an icon chooser **at placement** (the spec already carries the field, so this is a dialog change) and a restyle of a **placed** note through the new verb. ⚠ `set_markup_style` refuses `/Text`, `/FreeText` and `/Stamp` by name — that is a *different* verb and the properties panel correctly draws no style rows for them; this new one is what fills that hole, and the "what you can still do to this mark" sentence there will need re-writing the day it lands. Acrobat's set is Comment, Key, Note, Help, New Paragraph, Paragraph, Insert (§12.5.6.4 Table 172); the hive on this machine defaults to **`Comment`** (`ACROBAT_DEFAULTS.md`). |
| **Author a comment reply** — `add_reply(parent, &MarkupNote)` writing `/IRT` + `/RT /R` … | **wanted.** Filed as *"no verb authors a reply"* and shipped the same week (`Pass 253.0`, `fe746ec`). The Comments panel already **reads** replies — `comments-panel … replies=1` is in every trace of a fixture that has one — so this is the write half of a surface that is already listening. ★ The engine authors the reply's own `/Popup` too, which matters because this shell learned on 2026-09-05 that pdfcer had been writing `/Popup` and `/Open` into files for weeks with nothing drawing one. ⬜ Needs a reply affordance in the Comments panel and a decision about threading depth in the canvas pop-up, which is `MODES_AND_PANELS.md`'s question rather than this file's. |
| **Read and write a pop-up's `/Open` state** — `Annotation::open` and `set_annotation_open` … | **wanted, and small.** Filed as `request_popup_open_state_cannot_be_read.md`; shipped as `Pass 253.3` (`0ab3c84`). `canvas::notepopup` decides on its own whether a note's bubble is showing, so a document that says *"this note starts open"* is ignored on load and the operator's own open/closed choice is not written back. Two lines of wiring each way, and the second is the one that makes a marked-up drawing look the same to the next reader as it did to the person who marked it. |
| **Review status — `/State` + `/StateModel`** (`Pass 253.1`, `fe746ec`): read `Annotation::state` … | **wanted — the row that turns Review mode into a review WORKFLOW.** Filed as *"`/State` unmodelled"*, shipped as `Pass 253.1` (`fe746ec`), read verbatim with neither key interpreted. ★★ `shell::manifest::markup` says the tab is not called Review because Review promises compare, resolve and track; this is the first of the three arriving. ⚠ The engine does not interpret the strings, so the vocabulary is this shell's to present and an unknown value must be shown, not normalised. ✅ BOTH BUILT 2026-09-06: `panels::comments::reviewstate` shows one line per reviewer (§12.5.6.3 makes status a per-author `/IRT` chain, not a field) and builds the filter chooser from the document, so an unknown value is filterable in the file's own spelling. ⬜ Not driven. |
| Read and edit a markup shape's vertices — `Annotation::vertices` … | **✅ CLOSED 2026-09-05. Node anchors and a drag, on the engine's own preflight.** `canvas::annotnodes` draws an anchor on every node of a selected `/Polygon`, `/PolyLine` or `/Line` (published as `canvas.markup-node.N`), and a drag reaches `EditSession::reshape_annotation` through `AnnotAction::MoveNode` / `InsertNode` / `RemoveNode`. The gesture grammar is `canvas::dimdrag`'s, imported rather than restated — one canvas, one answer to *what does Ctrl-drag on a node mean*. ★★★ `reshape_annotation_preview` is asked EVERY frame, even a plain move: the ce-dimension twin skips it under a ruling that a corner move cannot be refused mid-drag, and a markup move CAN be (`AnnotationVertexNotPlaceable`). R9 both ways — a `/Square`, `/Circle`, `/Ink` or text markup draws no anchors, and `annotnodes::explain_unreshapable` says so in words. Driven by `a_markup_shapes_nodes_can_be_edited`. ⬜ Still missing: the discoverable form — no right-click items in `canvas::menus`, the residual the ce-dimension row carries. |
| A pasted markup is the mark that was copied — dash, opacity, note and author travel … | **✅ REACHED ON THE PIN BUMP, 2026-09-08, and it made a route of ours OBSOLETE.** `Pass 270.0` gave `ClipAnnotation::Markup` a second field, `MarkupCarry`, holding the border dash, `/CA`, `/Contents` and `/T`, and the engine's paste applies them through `add_markup_with` — the same `MarkupOptions` this shell was supplying. ★★★ The notification arrived as a compile error, and the tempting fix was `Markup(_, _)`: it compiles, and leaves this shell warning the operator about a loss that no longer happens. The markup arm is gone instead and a carried markup is `whole`. ✅ DELETED 2026-09-08 — 804 lines: `Plan::spec_is_more_faithful`, `carried_options`, `translated`, `copy_as_spec`, `Clipped::Markup`, `Action::PasteMarkup` and its apply arm. `Plan::thin` and its disclosure stay, by their own argument, for a future lossy carrier; the history is the module header's first section. |
| Edit a SPECIFIC occurrence of repeated text — `EditRequest::spanning_from(page, span, find, replace)` and the explicit `span_from_pin` flag … | **✅ CONSUMED 2026-09-08, the same day it shipped, in answer to a request this shell filed that morning.** `canvas::textedit::plan` now sets `span_from_pin` on every multi-operator run and **keeps the pin**, where it used to count page-wide occurrences and drop the pin when the count was 1. ★★★ The reply corrected our reasoning, not just our code: `find_anchor` tries a single-operator match across the whole page before the spanning search runs, so a single-operator twin anywhere on the sheet beats a spanning occurrence above it — dropping the pin could make the clicked run **unreachable**, not merely ambiguous. ⇒ Deleted with the count: `page_occurrences` and `EditRefusal::AmbiguousOnThePage`. The decline recorder now reads the `EditError` variant, so a stale pin classifies as `TextMovedAway` — click again — rather than `SplitAcrossPieces`. ⬜ Not driven; the unit tests call the real `EditSession`. |
| Editing a comment's plain text no longer leaves a stale, contradicting `/RC` copy behind (`Pass 273.0`, `890d5df`) — `set_markup_note` drops a stale `/RC` (and a `/FreeText`'s paired `/DS`) rather than regenerate it, and reports the drop in `MarkupNoteChange::rich_text_dropped` | **✅ CONSUMED — before the row existed.** `app::actions::annots::set_markup_note` reads `change.rich_text_dropped` and turns it into an off-canvas sentence through `text::markup::rich_text_dropped`, ordered after the text box's own disclosure by an argument written at the call site. The engine's `gui [ ]` here is a `[ ]` about a repository it does not build (this file's header, third bullet); the report back to the engine is this row. Pinned at `fccd6cd`, 2026-09-09. |
| Edit a freehand `/Ink` stroke — per point and per whole stroke (`Pass 278.0`, `c8a6697`) — `reshape_ink` / `reshape_ink_preview` and six verbs at two grains | **✅ CONSUMED 2026-09-09, the day it shipped, in answer to `request_an_ink_stroke_has_readable_vertices_and_no_way_to_edit_them.md` (O158).** `canvas::annotnodes` yields anchors for every point of every stroke, addressed `(stroke, point)` rather than flat, with no preview segment bridging two strokes; drag/insert/remove route through `reshape_ink` via the same `vector_edit` wrapper polygons use. ★ The engine corrected one of our three objections — pdfcer draws ink as a POLYLINE, so the straight-segment preview is exact — and `InkForecast::appearance_was_pdfces == false` is disclosed off-canvas before the first drag, since a foreign smoothed stroke is visibly straightened by a re-bake. ⚠ **Not yet driven.** Anchors on a 400-point stroke are drawn undecimated, a known follow-up. Pin `5b8ec61`. | <!-- old-name-exempt: `appearance_was_pdfces` is the ENGINE's own field name, quoted verbatim -->
| Ask which characters a text run will accept, BEFORE the first keystroke — `EditSession::run_repertoire(page_index, find, pinned_span)` (`Pass 280.0`, `26ef381`), accepted-set equal by construction to what `edit_text` will not refuse | ⬜ **`wanted` — shipped 2026-09-09 at 08:15; the pin at `5b8ec61` does not carry it yet.** The in-place editor calls it ONCE when the caret pins a run, keeps the answer for the life of the edit, and refuses an out-of-set keystroke at the key — status line, off-canvas — so the operator keeps the word instead of losing it at commit (O150/O159: his subsetted SolidWorks fonts accept 6–59 of 95 characters). The engine's reply is explicit that per-keystroke `preview_font_resources_for` is NOT the intended use; this verb is. Wire: `canvas::textedit` on pin → `run_repertoire` → a `Repertoire` kept on editor state → the key handler consults `accepted`. The driven check is the equivalence — a rejected character refuses, an accepted one does not. Next build after a `cargo update`. |
| Typing a literal newline into a text-box annotation makes a new line, not a `?` (`Pass 275.0`, `b924c01`) — the line break is taken out as structure before `encode_winansi` sees it, both branches | **✅ CONSUMED by the pin, 2026-09-09, and nothing on this side to delete.** Filed by this shell as `request_encode_winansi_turns_a_newline_into_a_question_mark_before_wrap_lines_can_split_on_it.md` (`OPERATOR_REQUESTS.md` O154); the reply corrected our diagnosis — the single-line branch was broken too, four cases not three. No shell workaround was ever built, so the fix arrives whole with `fccd6cd`. ⚠ **Driven confirmation is owed and not yet done:** the `text_annot` family's check types a real Enter through the real dialog (it used to type two keys under a note saying *what is typed does not matter*), and it has not run against a build carrying this pin. Until it has, the engine's *"not yet independently confirmed in `pdfcer-gui`"* is the true sentence. |
| A font-coverage refusal names a working remedy instead of ending on "choose a font that covers it" (`Pass 274.0`, `3340247`) — the standard-14 faces `format_text --set-font` would accept for the same character, filtered by `std14_faces_reachable` (`Pass 279.0`), carried in `Refusal::message` | ⬜ **`wanted`, and it is a disclosure row: the engine now says which face works and this shell throws the sentence away.** `app::actions::textstyle::refusal_of` maps `FormatError::CoverageFailure(_)` to a `&'static str` catalogue sentence and drops the `Refusal` whose `message` names the remedy. What it takes: a `String`-carrying companion on `Declined`, and the engine's face list appended after our own sentence rather than replacing it — ours says what happened, theirs says what to click. The other half, `preview_font_resources_for`, answers the same question before the keystroke and is equally unconsumed. Filed 2026-09-09, pin `fccd6cd`. |
| `std14_faces_covering` — the standard-14 faces whose own built-in encoding covers a character, computed code by code rather than assumed | **declined for this shell, and the reason is that we already take the STRICTER route.** It backs the engine's improved refusal message, which is the right fix for the CLI and for every consumer without a properties panel. ⇒ `panels::properties::face::choices` reads `FontPreflight::standard_14` instead, and the difference is not cosmetic: each entry there has been run through `set_font`'s own gate, embedded-subset floor included, against the candidate text the operator is actually typing (`preview_font_resources_for`). ★★ A per-character answer and a per-EDIT answer can differ — he types `q` into `BRACE`, so the face has to cover `BRACEq`, not `q` — and offering a face that covers the character but not the run is a button that fails when pressed. Noted rather than ignored: if the two ever disagree in his favour, the per-character list is where to look. Raised as `note_our_two_font_coverage_numbers_disagree_and_the_difference_is_the_finding.md`. |
| Four more `/Ff` field flags and the mapping name — `FieldEdit::with_no_spell_check`, `with_no_scroll`, `with_commit_on_sel_change`, `with_file_select`, `with_mapping_name` / `clearing_mapping_name` | **wanted, and they belong in a group that already exists.** `panels::properties::fieldedit` already carries the default value, the quadding, `/NoExport` and the appearance, on the same builder — one row and one round-trip test each rather than a new surface. ★★ Not all four are equal: `no_scroll` and `no_spell_check` are text-field options set on purpose; `commit_on_sel_change` is a choice-field option whose effect is invisible until a form is filled; `file_select` turns a text field into a file picker and changes what the widget IS, which needs a sentence rather than a checkbox. ⬜ **Blocked on nothing** — deferred only because the properties panel is mid-flight; one sweep is cheaper than four visits. `mapping_name` (`/TM`) is the odd one: an export name for a form-data round trip, invisible on the page, wanting a text box beside the field name with a sentence saying what it is for. |
| `CLIP_VERSION_PRE_MARKUP_CARRY`, `encode_carry`, `decode_carry` — the clip format's own markup-carry machinery | **declined, deliberately: these are the FORMAT, and the shell must never touch them.** ★★★ They are the serialisation of the `MarkupCarry` this shell consumed on 2026-09-08 (row above). `encode_carry`/`decode_carry` are how the clip's bytes are written and read, and `CLIP_VERSION_PRE_MARKUP_CARRY` exists so the operator can run two builds side by side out of two folders and copy in one to paste in the other — the engine picks the **lowest version that fully represents the clip's annotations**, so a blanket bump would break every paste between his two builds in exchange for protecting a case that does not arise. ⇒ **This shell calls `to_bytes`/`from_bytes` and nothing else**, which is exactly right: a shell that encoded its own carry would be a second implementation of a format with one owner, and the version negotiation would then have two places to be wrong. Named here only so the drift gate records that they were read and understood rather than unnoticed. |
| Honour `LockedContents` (Table 165 bit 10, value 512) — an annotation whose contents are locked refuses a note edit, and nothing else … | **✅ ALREADY REACHED, by a route built before the capability existed.** `Pass 270.2` makes `set_markup_note` / `clear_markup_note` raise `EditError::AnnotationContentsLocked`, both called through `actions::funnel::vector_edit`, whose `Err` arm is the decline channel (`app::status::decline`, O116) — so the operator gets the engine's own sentence, which names the flag and the way out (`LockedContents` permits property changes; `set_annotation_flags` can clear it), the frame their edit is refused. ★★★ **Nothing was written for this row and that is the finding, not a gap** — the shell learned a new refusal the day it bumped the pin and no code changed; a per-call-site `match` on `EditError` would have left this silent on eleven routes. ⬜ Not built, not claimed: no control SETS bit 10. The flag is clearable at the CLI, but this shell has no annotation-flags surface: an operator can meet a lock, not make one. `unknown` rather than `wanted`. |
| An annotation's blend mode is the file's — `/BM` survives restyle, reshape and resize … | **✅ ALREADY REACHED, entirely inside the engine, and this row is here so the next reader does not go looking for shell work that does not exist.** `Pass 264.1`'s `preserve_blend_mode` is a fix to what `restyle_annotation` / `reshape_annotation` / `resize_annotation` write; this shell calls all three (`canvas::annotnodes`, `app::actions::annots`) and passes no blend mode, which is precisely the input that used to lose one. ⇒ **The shell's correct contribution was to change nothing**, and the pin bump delivered it. ★★ Worth one sentence of vigilance rather than none: if a future properties control ever offers a blend mode, it must send `None` for *unchanged* and never re-assert what it last read, or it reintroduces the defect from the shell side — a mark set to Darken in Acrobat coming back Normal, silently, compositing differently. ⬜ **No control reads or writes `/BM` today**, and the operator has not asked for one; a drawing-office markup workflow does not usually reach for blend modes. `unknown`. |
| **Read and author Acrobat-compatible custom stamp collections** — a collection **is** an ordinary PDF, one page per stamp (`Pass 288.0`, `554897e`): `pdfcer_core::stamp_file`, `EditSession::set_named_pages`, CLI `stamp-list` / `stamp-pack` | **✅ All three halves built and driven 2026-09-10 — read, author AND place.** ★★★ The ask contained a false premise and saying so was the work: there is no import or export to match, because a collection is an ordinary PDF — handing somebody the file *is* the export, `file.open` *is* the import. `panels::docprops::stamps` discloses one (detected by name tree, never title); `dialogs::stamp_collection` and `stamps::write` behind `file.stamp_collection` author one, `stamps::folder` finding Acrobat's own stamps folder at runtime. Rows index by name-tree position, never by page (§7.9.6 sorts lexicographically). ☑ **Placement is no longer merely unblocked — it is BUILT**, by `place_page_artwork` (`Pass 293.0`), wired and driven here in `d05417b`; see the row below, and repeat neither the *blocked* sentence nor the *unblocked but unbuilt* one. |
| **Place a custom stamp's artwork onto a page, as vector — `place_page_artwork` / `pdfcer place-stamp`** (`Pass 293.0`, `56c5e55`, 2026-09-10) | **✅ BUILT AND DRIVEN 2026-09-10, `d05417b` — O172.** `app::actions::customstamp:205` calls it, `stamps::library` is the gallery, and `ui-verify`'s `custom_stamp` drives it: PASS. ★ Three findings binding. (1) **Stretch is §12.5.5, not a pdfcer limit** — `/BBox` maps onto `/Rect` on independent axes, so an off-aspect box distorts by definition; `disclosures` shows `distorted` with the percentages. (2) A **dynamic** stamp shows design-time text (`source_widgets_ignored`), knowable from `StampEntry::dynamic` before the call. (3) No `/Name` is written — an open gap, not a defect. ⚠⚠ Two corrections. (a) ★★ **His own “Savy” stamp has a BLACK BACKGROUND in its SOURCE FILE** — one `/DCTDecode` RGB image, no `/SMask`, reproduced pixel-identically — *“looks wrong”* is his file, not either program; transparency needs a JPEG with alpha. (b) ★ **Acrobat READER places an existing stamp** (it cannot author new *categories* — all the “Pro is not installed” note meant), so (3) is settleable here: one stamp placed in Reader and saved reads the answer. |
| **A `/Text` sticky note or `/Stamp` naming a standard icon is painted from pdfcer's own artwork** instead of left blank when the annotation carries no `/AP` (`Pass 289.0`, 2026-09-10); new counter `annots_icon_painted` | **✅ REACHED 2026-09-10 BY A PIN BUMP, and the counter it shipped with is the load-bearing part.** The artwork needed no shell code — the fix is inside `pdfcer-render`'s shared annotation-paint loop, which this canvas already calls, so the correct contribution was to change nothing; `cargo update` to `b1f4bbc` discharged the stale `d4a4e3b` pin. ★★★ `annotations_icon_painted` is a subset of `annotations_without_ap`, so `without_ap − icon_painted` is at last *how many annotations the operator is shown nothing for* — a stamp with no `/AP` rendered as clean paper, with no symptom. Built as a tenth entry in `app::status::notes::findings`, suppressed when `annotations_out_of_scope` is non-zero. ⚠ `R43`'s refusal to synthesise appearances is unchanged for `/Square`, `/Circle`, `/Line`, `/Ink` and `/Caret`; `/FileAttachment` and `/Sound` belong in the request channel. |

### Redaction & security

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| Detect an unencrypted wrapper (§7.6.7) and warn that the visible … | **Nothing here detects the §7.6.7 wrapper.** An unencrypted wrapper is a cover sheet standing in front of a document this reader cannot open, and pdfcer would render the cover, in full, silently — an operator looking at a plausible page has no way to know they are not looking at the drawing. It belongs in **O108's Security tab**, beside the encryption state, and it is the cheapest row on that tab. |
| Tell me what this document would run in Acrobat/Reader … | **Nothing here reads the action census.** *"What would this document run if I opened it in Acrobat, and does it reach outside itself?"* is the question an operator asks of a drawing that arrived by email, and the engine answers it across every place an action can live — page open triggers, navigation nodes, annotation triggers, chains — without executing anything. It is the second row of **O108's Security tab** and arguably the one with the most value per line. |
| Load a signing identity from a PKCS#12 file (`.pfx`/`.p12`) … | **✅ Wired 2026-09-06 — File ▸ Security ▸ `Sign…`.** `crate::sign::Identity::open` calls `Pkcs12Signer::from_der` with the typed passphrase, and the window shows what came out of the container **before** anything else on the form is drawn: subject, key kind, chain length, and whether the file's own integrity MAC verified. ★★★ The `unknown` verdict is discharged, and the finding is that the missing input was never the operator's — which store, visible or invisible, `/Reason`, `/Location` are collected in the UI at signing time with sensible defaults, per his standing directive of 2026-09-04 (*"Always add new features. never ask. just do."*). The passphrase is held to a stricter rule than the document passwords beside it: it becomes a `crate::secret::Secret` the instant it leaves the field and **no line anywhere carries its length**, nor the certificate's path — a length is a search-space reduction that outlives the session, a path a durable pointer at where somebody keeps a private key. |
| Build a CAdES `SignedData` (PAdES B-B) … | **✅ Consumed as the middle of the pipeline, 2026-09-06.** Nothing here calls `cms_build` directly and nothing should: `EditSession::sign` orchestrates it, and a shell that assembled its own `SignedData` would be a second implementation of the part the engine self-verifies. What this shell consumes is its **output as reported** — `SignReport::sub_filter`, `algorithm`, `certificates`, `cms_bytes` against `reserved_bytes`, and `pades_level` — and `ReservationTooSmall` is the one refusal whose own advice this shell cannot follow (there is no reserve control, deliberately), so it is shown **and corrected** rather than shown alone as an instruction that leads nowhere. |
| Sign a document (APPROVAL signature, PAdES B-B) … | **✅ Wired and driven 2026-09-06.** `crate::app::actions::sign` is the one arm that calls it, running the funnel's protocol by hand — worker cancelled, `Arc::get_mut`, sign, atomic write — and **not** through `vector_edit`, because two of that funnel's four steps would be wrong here: the session keeps the zero-filled placeholder rather than the signature, so there is nothing for the canvas to catch up with and bumping the epoch would re-raster a CAD sheet to draw an identical picture. ★★ The engine's *"a GUI reloads"* instruction is honoured by **offering** rather than performing — *Open the signed document* opens the written file as a second tab, and the window says plainly that the document on screen is not the signed one; an operator left to find that at the next `Ctrl+S` would append a revision onto a stale base. Nothing is undone: the engine calls that *"harmless and pointless"*. Scoped to **approval** signatures on a **new** field, and says so. |
| `pdfcer_core::sign` — the whole signing subsystem, 101 public items | **✅ Accounted for 2026-09-06 — the module is in the binary and three of its surfaces are consumed.** This row's argument was right and its warning came true in the sharpest possible form: *a subsystem is exactly the thing that gets shipped, noted in a reply nobody reads, and forgotten* — and this one was worse, because it was not merely unconsumed, it was **not compiled**. The manifest stripped it. ⇒ `tools/gates/check-forwarded-features.sh` now reads the engine's own default feature list and fails when a capability is missing from this build, which is the layer `check-verb-coverage` structurally cannot see: a verb inside a stripped feature does not exist to be called. |
| **Certifying (author) signature** — `SignRequest::certify: Option<MdpPermission>` … | **✅ WIRED 2026-09-06 — a radio pair INSIDE the Sign window, not a second command.** Pin `d6b998f`, `Pass 10.12`. ★★★ **The decision worth recording is that this is not `file.certify` on the ribbon:** the two acts share every field on the form and differ in one value, so a second command would put the disclosures in a second file and would make the operator know the word *certify* before he could find out what it means. Each Table 254 level is drawn with its plain meaning rather than its number (`text::sign::mdp_level`); nothing defaults silently — an ordinary approval signature is the default, certifying a deliberate second click — and `SignReport::certification` is read back into the post-sign summary. Both engine refusals are states of the document, so `Standing::may_certify` answers them when the window opens and the option is absent with a sentence ending *'you can still add an ordinary signature'*. |
| **Make a run bold (or italic) without choosing between two verbs** — `FormatRequest::set_style` … | **`wanted`, and out of this track's scope — filed rather than judged.** `Pass 179.0` gives one verb a per-axis ladder — a real face already on the page, else the standard-14 sibling of the run's own family, else synthesis — with which rung fired disclosed on `FormatReport::style_ladder`. The Format tab already reaches Bold and Italic via `set_font`, so the capability is not absent; the **ladder's disclosure** is, and rule 4 makes it owed — three different answers to one press that look identical on screen. `O47` is the precedent: standard-14 embedding shipped on, silently deciding a licence. ⚠ Filed 2026-09-06 by the signing track, not its owner. ★★ API named so `check-engine-api-drift` is discharged by a reading, not an exemption: `fontdata::std14_styled`; `text_edit::format::StyleLadder` (`requested`, `rung`, `bound`, `synthesised`, `passed_over`); `StyleRung::{AlreadyStyled, RealFaceOnPage, StandardFourteenSibling, Synthetic}`; `FormatError::SynthesisRefusedByPosture`. |
| **Signing hardening** — the two verifiers PROVEN to discriminate … | **✅ WIRED for what this build PINS.** ★★★ The clause that matters is the composed visible appearance: `Pass 10.14` (`187fa09`) draws the signer's CN, the date, the reason and the location into the box in Helvetica, shrink-to-fit 10 → 4 pt, with a too-small box refused by name before anything is staged (`AppearanceOverflow`) and the lines reported on `SignReport.appearance_lines`. ⚠ WAS: not in this build — SUPERSEDED 2026-09-08, `187fa09` IS in the pin (`d206206`), re-measured with `git merge-base --is-ancestor`. `crate::text::sign::placement_note`'s "empty frame" sentence was corrected 2026-09-06; the pin was deliberately not bumped this session, the brief forbids `cargo update`. The engine's own row still says `gui [ ]` and that is false — wired, driven and read back by a fresh process 2026-09-06. **Not measured by anybody:** Acrobat Reader's rendering of the box. **Not built:** a graphic or logo in the appearance. |
| `pdfcer_core::edit::CommandKind::AddSignatureField` | **✅ Reachable 2026-09-06, and still read nowhere — correctly.** It is the undo entry `EditSession::sign` pushes, and it becomes reachable the day a signing surface exists, which it now does. This shell reads `CommandKind` nowhere and has no reason to: the undo stack is the engine's, and a shell that classified entries by kind would be a second opinion about what an operator's `Ctrl+Z` does. |
| **A pasted markup is the mark that was copied — dash, opacity, note and author travel** (`Pass 270.0`) | ⬜ **`wanted`, and it is a fidelity row rather than a feature row.** `ClipAnnotation::Markup` carried a `MarkupSpec`, which describes the **shape** — so a copied markup lost its dash pattern, its opacity, its note and its author on paste. ⇒ This shell already ships copy and paste for markups (`clipboard`, O131 — *"you could copy a comment in Review and had nowhere to put it"*), so the operator can already perform the gesture that loses them. ★★ That makes this **the sharper kind of gap**: not a control he cannot reach, but one he can, whose result is quietly less than what he copied. Rule 4 territory — pasting a 50%-opacity dashed cloud and getting a solid opaque one is an inference he cannot see until he compares them side by side. ⚠ Unmeasured here: whether this shell's paste path already round-trips any of the four by another route. **Measure before building** — the last two rows in this file that assumed a gap were both wrong in the same direction. |
| **Write a field's four advisory flags and its export mapping name (`/TM`)** — `Pass 269.0` | ⬜ **Split verdict, and the split is the useful part of this row.** ★★ `DoNotScroll` is `wanted` and the only one of the five an operator would ask for by name, because its effect is visible and destructive: text past the end of the box is clipped, not scrolled, so a field that looks fine on screen can print short. It belongs beside `/DV` and `/Q`, and pairs with `applied_autosize_bound`'s `Floor` case (consumed 2026-09-08) — auto-size warns the text will overflow, `DoNotScroll` decides whether that overflow is unscrollable or gone. `DoNotSpellCheck` is `wanted`, trivial and last. ⚠ `FileSelect` is `declined`: setting it changes what the field IS, a submit hazard the engine discloses rather than refuses, and this shell has no surface that submits — it becomes `wanted` the day `file.export_form_data` can say what such a field would send. `/TM` is `unknown`: its effect is invisible inside pdfcer, and whether the export should show mapping names is an operator question nobody has asked. |
| **Write a field's `/DA` font, size and colour** — `FieldEdit::with_appearance`, `FieldAppearance`, `FieldFont::Standard` / `FieldFont::Resource`, `EditError::FieldFontNotInResources` | ⬜ **`wanted`, third of the same family** — after `/DV` and `/Q` (both consumed 2026-09-08), the remaining half of *what a field's text looks like*. ★★★ It narrows rather than breaks the argument `canvas::forms` §3 rests on: §3 refuses a facsimile because a substituted font cannot promise the document font's advances, and a size does not say the same thing in any font — but a size the operator just chose, in a face pdfcer authored from `FieldFont::standard`, is the document's own value in pdfcer's own face. ⚠ Do not read §3 as stale on this row's strength; it was misread that way once already, on 2026-09-08. `FieldAppearance::resource` versus `::standard` is the page-font vs authored-face split `panels::properties::face` already models, so reuse `Std14Presence::OnPage` vs `WouldBeAdded` — `EditError::FieldFontNotInResources` is why: a chooser offering a face the page lacks offers a press that fails. |
| **Write a field's quadding, default value and NoExport flag** — `FieldEdit::with_quadding`, `with_default_value`, `with_no_export` | ◑ **`/DV` and `/Q` CONSUMED 2026-09-08; the other two have verdicts.** A *Default value* box (text fields only) commits on `lost_focus`; empty commits `clearing_default_value`, not an empty string — *a default of nothing* and *no default* are different assertions. ⇒ It mattered: this shell ships Reset and `/ResetForm` while pdfcer could not write a `/DV`, so on a pdfcer-authored form Reset emptied every field — §12.7.5.3 with nothing to restore, not a Reset defect. ✅ `with_quadding` is a driven **Alignment** chooser of three named choices. ★★★ That makes `EditError::QuaddingInvalid` unreachable from this pane **by construction** — the engine refuses anything outside `0..=2` by name, right for an API, wrong for a spinner; a test matches `Quadding` exhaustively, no wildcard. ⚠ `clearing_quadding` **declined for now**: `/Q 0` and no `/Q` both read as *Left*, a distinction nothing in pdfcer shows. ⬜ `with_no_export` is `unknown`: nothing here submits. |
| **Write an annotation's whole `/F` flag word** — `set_annotation_flags` (`Pass 262.1`) | ⬜ **`next`, and the SEQUENCING is the verdict rather than the wiring.** The verb already has a row below under its API name; this one is the pointer, because two entries for one capability is how the weaker one becomes the only one anybody reads. This shell has been able to **read** `AnnotFlags::locked_contents` since 2026-09-05 and deliberately does not, with an open row naming the consequence — *"that editor today offers to rewrite a note the file says may not be rewritten."* ⇒ **Honour `LockedContents` on the way IN first; only then offer the writer that clears it.** Shipping the unlock button first lets an operator clear a lock without ever being told there was one. The engine's note that a `Locked` annotation's own flags can still be changed, including clearing `Locked`, is what makes the second half safe once the first exists. ⚠ It refuses a `/Widget` by name, so the Forms surfaces must not grow a Lock control from this verb. |
| **Choose a check-box/radio-button glyph style at creation** — `CheckStyle`, `NewCheckBox::style` (`Pass 263.0`) | ⬜ **`wanted`, small, and blocked on nothing.** Six glyph styles (`Check`/`Cross`/`Star`/`Circle`/`Square`/`Diamond`) selectable when a check box or radio button is authored, drawn as vector artwork rather than a `Tf`'d ZapfDingbats glyph — so the appearance does not depend on a font resolution at display time. `canvas::formfield::draft::Draft` already carries the per-kind fields, so this is one more of those plus one combo in `dialogs`; `RIBBON_IA.md` needs no amendment. Call `CheckStyle::parse` rather than matching strings. ⚠ **Creation only** — the engine offers no restyle of an existing box, so a Properties row would decline when pressed (R9); a request to change an existing tick is an engine request. Defaults to `Check`. ★★ The `/MK` `/CA` round trip (`CheckStyle::mk_caption_char` / `::from_mk_caption_char`) means the style is readable back off an existing box, so a Properties row could honestly SHOW one it cannot change — worth building only once somebody asks. |
| `pdfcer_core::edit::EditSession::set_annotation_flags` | ⬜ **`next` — arrived 2026-09-07 in `fad0d2d`, and the sequencing is the whole verdict.** Writes `/F`, one undoable `CommandKind::SetAnnotationFlags`, reporting `AnnotationFlagsChange { before, after, subtype }`. **This shell already has the reading half and an open correctness row against it**: `AnnotFlags::locked_contents` (below) — *"that editor today offers to rewrite a note the file says may not be rewritten."* ⇒ Honour the flag on the way **in** first; only then offer the writer that clears it. Shipping the writer first lets an operator unlock a comment without ever being told it was locked, which is *fix the symptom, keep the surprise*. Full argument at `EDITABLE_SURFACES.md`'s row. |
| `pdfcer_core::edit::AnnotationFlagsChange` (with `::before`, `::after`, `::subtype`) | ⬜ **`next`, with `set_annotation_flags` and inseparable from it.** ★ `before` **and** `after` rather than only the result, which is what makes an honest receipt possible: *"Print was already off; this cleared Locked"* is a different sentence from *"this turned two things off"*, and a surface holding only `after` must guess which. `subtype` is there because a flag means different things on a `/Widget` than on a `/Text`. Wire all three or the disclosure is a guess. |
| `pdfcer_core::edit::CommandKind::SetAnnotationFlags` | **`declined` — the undo entry, and nothing here reads `CommandKind`.** Same standing as `ReshapeAnnotation` below: its value is that the gesture is one `Ctrl+Z`, which this shell gets by the verb existing, not by naming the variant. |
| `pdfcer_core::edit::WidgetEdit::with_border_color` and `pdfcer_core::forms::MkColor::to_array` | ⚠ **`next` — this row exists because two source comments in this shell say the opposite and were true when written.** `canvas/forms.rs` and `canvas/forms/boxes.rs` call `/MK` `/BG` unreachable; **both are now false** — `Widget::background` shipped 2026-09-04, `border_color` and `with_border_color` on 2026-09-07 in `fad0d2d`. ⚠⚠⚠ **The consequence was wrongly stated; corrected 2026-09-08.** This row once called the theme-coloured in-canvas field editor operator-visible damage; it is a deliberate design position argued in `canvas::forms` §3 — the editor is *not* a facsimile, because a substituted font cannot promise the document font's advances — repainting it in the field's colours would re-open `DEFECTS.md` **D2**. ⇒ **The editor is not the consumer; the row stays `wanted` for the Properties panel**, showing a field's colours as readable properties — `MkColor::to_array` reads, `with_border_color` authors. ⚠ `MkColor::Cmyk` is kept raw: a swatch names the ink, not an invented colour. |
| `pdfcer_core::annot::AnnotFlags::locked_contents` | **`declined` today, and the reason is a distinction worth keeping straight.** §12.5.3 Table 165 bit 10 (value **512**) guards a comment's **text**; bit 8 `Locked` (128) guards its **position and size**. This shell honours `Locked` in three places — `annotdrag::eligible`, `annotnodes::geometry` and `pressing::grabbable` — because all three move or reshape. ⇒ **It becomes `wanted` the day the Comments panel's note editor gets a gate**, which is a real gap and is named here rather than left to be rediscovered: that editor today offers to rewrite a note the file says may not be rewritten. The engine's own reshape note calls confusing the two flags *"a spec-contradicting bug in one direction or the other"*, which is exactly what reusing `Locked` for the text gate would be. |
| `pdfcer_core::edit::VertexEditKind::as_str` | **`shipped` — consumed 2026-09-05.** `app::actions::annots::reshape`'s trace prints `edit={}` through it rather than `{:?}`, so the shell's line spells a reshape `move`/`insert`/`remove` exactly as `pdfcer annotation-vertex` does. The `Debug` spelling would have been `Moved`/`Inserted`/`Removed` — two vocabularies for one fact, across a boundary a driven check reads. |
| `pdfcer_core::edit::CommandKind::ReshapeAnnotation` | **`declined` — the undo entry, and nothing here reads `CommandKind`.** It is what makes one node gesture one `Ctrl+Z` (`drag-moves` D4), which `canvas::annotnodes` depends on and asserts by raising exactly one action per release. The dependency is on the engine's *behaviour*, not on the variant, and a shell that matched on `CommandKind` to confirm it would be reimplementing the undo stack's own bookkeeping. |

### Fonts & rendering

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| Reusable parsed page handle (display list) — record a page … | **No display list anywhere in this crate.** Every frame re-interprets the page, so a pan at fixed zoom pays full interpretation over and over: the engine measures 636 ms → 1.06 ms on a repeat render and 462 µs per pan frame at depth. ★ This is the largest single **felt** improvement available to a CAD sheet, and the engine has already paid for it — the key is `(page, epoch, scale)`, and this shell already tracks all three. |
| Opt-in sub-pixel culling — `render-page --fast-subpixel` … | **A toggle, and the engine says so plainly**: *"`gui` is a gap, not a shape mismatch — a toggle is a sensible thing to build and no GUI code path exposes one."* Measured 1 468 ms → 108 ms (13.6×) on a 342-form page with zero pixels different at page fit, and genuinely lossy near the threshold — so it is off by default and counted separately from the exact cull. ★ It is **not** a `Settings` key (it is `RenderOptions::subpixel_culling`), which is why the settings-completeness test cannot see it and why it needs a row here. |
| Colour spaces and PDF functions — all four function types … | **None of the twelve counters is read here.** `app::status::notes::findings` carries nine entries and every one is a *drawing* finding; unresolved colour spaces, ICC fallback and tint-transform failure are colour findings, and on a print-ready CAD file they are the difference between a colour that is wrong and a colour that is different. The Render-diagnostics dialog is the surface and it already exists; this is adding rows to a list. |
| Probe the ink at a pixel — report the four CMYK colorant tints … | **An ink eyedropper, and nothing here consumes `InkProbe`.** It is the only instrument that splits a colour error into the half that happened while compositing and the half that happened while converting to sRGB — a saved PNG cannot answer either. ★ Narrow, and worth the row anyway: this shell already surfaces the *settings* that change subtractive compositing, so it offers the controls without offering the measurement that says whether they helped. |
| Overprint (`/OP`, `/op`, `/OPM`) tracked and disclosed — Table 58's … | **The one shortfall that cannot be seen by looking.** The engine says it in its own row: a non-zero `overprint_refused` means *"the operator is seeing knocked-out backdrops where a press would show ink"* — a wrong picture that looks like a right one. None of the six counters reaches `app::status::notes::findings`. ★ The row also carries the engine's warning that an exhaustive list of them is *"a claim with an expiry date"* (it read "four" until 2026-09-01), so whatever surfaces them should enumerate rather than hard-code. |

### Export

★ **All four Export rows were being built on a concurrent track as this file was
written (2026-09-04)** — `dialogs::export_image`, `app::actions::imageexport` and
`text::export_image` are new and untracked in the working tree. They stay
`wanted` rather than becoming `shipped` on that evidence, because O120's own
Status line sets the bar and it is the engine's bar: *"they get ticked when the
GUI half is driven, not when it compiles."*

★★ **Updated later the same day, after O120's second pass.** Three of the four
rows are now written and one is not, and the split is worth stating plainly
because it is easy to read as "three quarters done":

* **PNG / JPEG / SVG / EMF are written.** Four radios, one window, one writer.
* **Copy-out is not written at all**, and that is a decision rather than a
  remainder. Its row below carries the whole argument; the short form is that
  the two dependencies it needs are in the lockfile and not in this crate's
  manifest, that the metafile placement needs `unsafe` in a crate that
  `forbid`s it, and that a copy-out missing its two vector entries makes Word's
  paste a flat picture — which an operator cannot tell from a broken feature.

⇒ **None of the four moves to `shipped`.** The three written ones are still
undriven — the Export-image window has not been opened in a running binary —
and the fourth does not exist. `D:\Dev\pdfcer\docs\FEATURES.md` is read-only
from here and no box in it is ticked by this pass.

| Row (`FEATURES.md`, wanted) | Why |
|---|---|
| **"Line weights off" hairline display mode** — `RenderOptions::stroke_display` … | ✅ **BUILT 2026-09-05 — `view.line_weights`, View ▸ Display.** **O137**, asked for by name; its predecessor `view.thin_lines` was inert and was rightly unregistered on 2026-08-17 (R8) — no `RenderOptions` field existed. The engine then shipped one (`Pass 254.0`, `8f9fb3e`), so the command returned on a **new token (235)** — 210-214 stay retired, because a token is a saved keybinding. ★★★ **The convention is AutoCAD's, not Acrobat's**: off caps every stroke at one device pixel, thick → thin, not *enhance thin lines*. Measured: `line_weights_off_puts_less_ink_on_a_real_drawing` asserts strictly less ink (17.7 %), its twin pins scale 1.0 identical — this is a ceiling. Print, preview and export keep real widths by mechanism: the field is set in `render::worker::render_on_worker` alone, and a `syn` test fails the build on a second assignment. Fills untouched. ⬜ Driven check `line_weights` written, not run. ⬜ Wanted: `Diagnostics::strokes_hairlined` upgrades the disclosure from a claim to a measurement. |


---

## `blocked` — waiting on something named — **8 of 162** <!-- counted by tools/walk-engine-backlog.py, 2026-09-10; do not retype -->

Wanted, and waiting on something named. Every row here says **what** it is waiting on — an operator ruling, or another surface that has to exist first. A `blocked` row with no named blocker is a `wanted` row wearing a better coat, and this project has found seven stale blockers already.

### Document & pages

| Row (`FEATURES.md`, blocked) | Why |
|---|---|
| Split a document — `EveryN` only; no bookmark- or size-based … | The engine's own row states the block and states it correctly: *"blocked on a decision (no boundary chooser, output directory or name template — no honest default exists for a UI that hasn't asked)"*. `EveryN` is the only criterion the engine offers, and a Split button that silently chose every-1-page and a directory would be R9's placeholder rule broken at the scale of a command. **Needs an operator ruling on the chooser**, not engineering. |

### Text

| Row (`FEATURES.md`, blocked) | Why |
|---|---|
| **Session verbs plan against the SESSION graph, not the base revision** — every text-edit planner takes `&DocumentView<'_>` and every `EditSession` verb passes `self.view()` … | **WAS: BLOCKED ON THE ENGINE PIN — SUPERSEDED 2026-09-08, `Pass 257.0` IS in the pin.** A `/Font` that `format_text` authored this session is typeable by the next `edit_text` at once, and handing a planner the base revision is now a compile error upstream — the staleness `f9ded5a` measured here, where `format_text` then `edit_text` in one `EditSession` was refused while the same pair across a save and reopen succeeded. ★★★ How that was established is the part worth keeping: `f9ded5a` **no longer exists** — the engine rebased — so `git merge-base --is-ancestor` answers *not an ancestor*, indistinguishable from *not shipped* and a false negative wearing a measurement's clothes. It was confirmed instead by grepping the pinned engine for the two refusal strings the Pass removed; both are gone. ⇒ **Verify a capability by its own surface, not by a hash.** The save-and-reopen workaround was deleted 2026-09-08. |

### Annotations & markup — ★★★ CLOSED 2026-09-09. All three rows shipped on 2026-09-06 and this file said "blocked" for three days

★★★ **Read the correction before the history, because the history is the
part that is now wrong.** These three rows were keyed on **absences this shell
measured while building against the engine on 2026-09-06** — not, like every
other row in this file, on a capability the engine's own `FEATURES.md`
advertises. That distinction still holds and is still worth keeping: a gap this
shell *finds* is invisible to `check-engine-backlog.sh`, because that gate reads
the engine's table and an absence is not in it. ⇒ **A gap this shell finds has
no gate; it has only this file.**

⚠⚠⚠ **And that is exactly how this block came to be wrong.** The engine
answered all four asks the **same day** they were filed — the reply is
`archive/2026-09-06-freetext-words-reply.md`, copied under all four request
names — and every one of them was picked up, wired and shipped by this shell.
**This file went on saying "BLOCKED" for three days anyway.** No gate could
catch it, by the argument in the paragraph above: there is nothing on the
engine's side for a gate to compare these rows against.

⚠ **The bitterest part, and the reason it is recorded rather than quietly
edited away:** the block carried its own warning — *"All four were filed the
same day and none has a reply. Re-grep the channel for a `reply_*` or `done_*`
file before repeating any of them as open."* The warning was correct, it named
the exact test that would have caught this, and **it was never run.** A note
telling a future reader to check something is not a check. ⇒ **When a row's
only guard is a sentence asking someone to re-verify it, that row needs a
scheduled re-verification, not a better sentence.** The standing habit that
replaces it: triage the reply channel every session — see the same finding in
`RESUME.md` and in this project's memory under *"triage the reply channel — the
engine fixes faster than we notice"*.

⚠ **A fourth row is missing and its absence is also a defect.** The heading and
this intro both said **four**; the table held **three**. The fourth —
`request_markupstyle_cannot_express_a_dashed_border.md` — was closed and its
row deleted without the surrounding prose being updated, so the count was wrong
in two places for as long as the rows were wrong in three.

**All four, verified at the pin (`pdfcer-core` v0.49.0, `369d4de`) on
2026-09-09 — engine side AND shell side, because "the engine shipped it" is
half an answer:**

| Ask (filed 2026-09-06) | Shipped as | Consumed by this shell at |
|---|---|---|
| **`set_markup_style` accepts a `width` for a text markup and silently discards it** | `EditError::StylePropertyNotApplicable { id, subtype, property }` — a **refusal**, not a `DroppedProperty`, because the two are different sentences: `dropped` means *the FILE lost something*, this means *the CALL asked for something impossible*. Plus `MarkupStyleSupport::for_subtype`, so a shell never has to see the error. | `app/markupband.rs:245` imports it, `:792` builds it per `/Subtype`; the width, dash and endings controls are driven from it (`markupband/tests.rs:361/371/377` assert each control follows its own support flag). The old workaround — this shell hiding the width on its *own* knowledge that a highlight has no border — is gone, replaced by asking. |
| **`MarkupStyle::endings` is a bare `Option`, so `/LE` can be set and never removed** | `endings: Option<StyleEdit<(LineEnding, LineEnding)>>` — `edit.rs:4939`. The field now matches the other four, so `Clear` removes the key rather than writing `/LE [/None /None]`. | `MarkupEdit::Endings(StyleEdit::Set(..))` — `app/markupband/tests.rs:159`. The special case in both markup surfaces is gone. |
| **A `/FreeText`'s painted words cannot be rewritten** | `Pass 258.1`: the note now **re-bakes `/AP` `/N`** from the new words, and `MarkupNoteChange::appearance_rebaked` (`edit.rs:18584`) reports whether it did. `false` stays correct for a sticky or a stamp (their `/Contents` is never painted) **and** for a `/FreeText` whose existing appearance is one pdfcer would not have drawn — a hand- or Acrobat-authored stream with a shadow, a gradient or an image, deliberately left alone rather than replaced by pdfcer's plainer rendering. | `app/actions/annots.rs:804/844/894/921` read `change.appearance_rebaked`; `text/textannot.rs:403` gates the disclosure on `paints_its_note(subtype) && !appearance_rebaked`. ★ **So the operator-facing sentence was already correct** — it only fires on the narrow case that survives, and it says *why* ("this box was drawn by another program"). The staleness was **prose only**, never a wrong sentence shown to Ken. |
| **`MarkupStyle` cannot express a dashed border** | All three asks, not the one that was asked for: preservation, authoring and removal. | `app/actions/apply.rs:636` `dash: pen.dash_option()`. ★ Deliberately **not** offered on a note, a text box or a stamp — `app/actions/textannot.rs:180-186` sets `dash: None` and says why: a dashed box around a comment reads as *provisional*, which R8b forbids content from doing. The dashed control belongs to the shapes. |

★ **What is still owed on these four:** driven verification. All four are wired
and unit-tested; none has a `ui-verify` check that drives the control and reads
the result off the running binary. That is the R1 gap, and it is the reason
`FEATURES.md` marks the `/FreeText` row **BUILT AND UNDRIVEN** rather than done.

### Reading, navigation & printing

| Row (`FEATURES.md`, blocked) | Why |
|---|---|
| Author a named destination and point an outline item at it — `add_named_destination` … | The engine's row states the block and it is this project's own argument coming back: *"Shipped and deliberately NOT wired in `pdfcer-gui` — that shell has drag-to-reorder pages, and a destination resolved-and-baked at author time would look identical to a correct one until the next reorder moved the page it points at. Held until there is a surface where the destination-kind choice means something (the `insert_pages` bookmark-carry work)."* **Blocked on that surface**, not on the verb; `add_named_destination` is called nowhere here and should stay that way until then. |

★ **The Export row that used to sit here — *"Encrypt a document (AES-256, `/R` 6
only), set …"* — moved to `shipped` on 2026-09-04**, when the operator answered
the ruling it was blocked on with *"yes add encryption and permissions"*. It is
the first row in this file to move OUT of `blocked`, and the movement is what
the section's own opening sentence asks for: a blocked row names what it waits
on, so when the named thing arrives the row goes somewhere. Its reasoning is not
deleted — it is carried into the `shipped` entry, which is this file's standing
rule.

---

## `unknown` — no opinion formed yet — **0 of 162** <!-- counted by tools/walk-engine-backlog.py, 2026-09-10; do not retype -->

Could not be settled from the documents and the source, and saying so is worth more than a guess. **This section is empty**, and that is a claim: see *★★ Why nothing is `unknown`* in the header before you trust it.


---

## `declined` — deliberately no surface — **7 of 162** <!-- counted by tools/walk-engine-backlog.py, 2026-09-10; do not retype -->

Deliberately not a surface here, with the argument. A `declined` row is the one that costs most when it is wrong — it tells the next reader the question has been settled — so each one carries the reasoning rather than a verdict.

### Document & pages

| Row (`FEATURES.md`, declined) | Why |
|---|---|
| Inspect and dump a document's own internal COS object … | Quoting the engine's row: *"No `pdfcer-gui` surface exists or is planned."* A COS object browser is a format-engineer's instrument, not a drawing tool — the audience for a reverse-reference map over `/ObjStm` membership is somebody already at a command line, and `pdfcer inspect` is that command line. ★ Declining this is not declining *diagnostics*: the Render-diagnostics dialog exists and is where an operator-facing finding goes. |
| Export a document's structure to an editable form and compile a hand … | Same argument as the row above, and the engine says the same thing in the same words: *"No `pdfcer-gui` surface exists or is planned."* Exporting a document's structure to an editable form and compiling a hand edit back is a **text-editor** workflow; a GUI that offered it would be offering a worse text editor. |
| **A strict open** — `LoadOptions::strict()`, `UnreadableObjectPolicy::{TreatAsUndefined, Refuse}` and `unreadable_objects` … | **`declined` as a load mode — this project's decision 145, *fail-clean never meant refuse*.** The engine names `strict()`'s audience — a conformance checker, a fuzz harness, a gate — not this shell's job on a file the operator opens. A strict switch here would be a control whose only effect is that his CAD drawings stop opening — the pre-`Pass 283.0` behaviour offered back as a feature. `UnreadableObjectPolicy::TreatAsUndefined`, the default already in force, is §7.3.10's own answer — an undefined reference *“shall not be considered an error by a conforming reader”*. ★ Named rather than exempted: `LoadAnomaly::ObjectUnreadable` is disclosed off-canvas today, so the consequence is already visible; what is declined is the *control*, not the capability. ★★ What would overturn this: a *report* rather than a mode — a throwaway second `strict()` load whose only output is the refusal sentence. A different feature, filed as one, not smuggled onto the Open dialog. |
| **A choice about recovered stream extents and missing `endobj`** — the `stream_lengths` and `terminators` fields of `LoadOptions` … | **`declined`, on the engine's own finding that there is nothing to choose between.** The alternative to the scanned extent recorded by `LoadAnomaly::StreamLengthRecovered` is **no object at all**, and `LoadAnomaly::MissingEndobjRecovered` is the same shape — an unambiguous end, and no second reading to choose between. Setting either field to its `Strict` value therefore offers no alternative reading; it converts a document that opens into one that does not — the row above's argument, and the same decision-145 answer. ★★ The operator-facing half is the disclosure, and the disclosure is **built** (2026-09-09): both are censused into the status-bar clause and itemised in Document properties by `app::status::anomalies`, so *pdfcer had to work out where object 58 0's stream ended* reaches him without a mark being drawn on the page. ⚠ `StreamLengthPolicy` and `TerminatorPolicy` pre-date the pin; only the `LoadOptions` fields are new surface. |

### Annotations & markup

| Row (`FEATURES.md`, declined) | Why |
|---|---|
| Note text on markup at author time — `/Contents`, `/T` and `/M` … | **Declined on the engine's own argument, which this shell reached independently and wrote down first.** Their row: *"a geometric markup has no text-entry moment (it is authored on mouse-release from geometry alone), so the route a reviewer UI actually needs is the sibling row directly below"*. Ours: *"a dialog on every shape a reviewer draws is the interaction nobody ships"*. Author-time note text is the wrong verb for this shell; `set_markup_note` on a finished shape is the right one, and it ships. |

### Fonts & rendering

| Row (`FEATURES.md`, declined) | Why |
|---|---|
| Form XObject viewport culling — a `Do` whose `/BBox`, mapped … | The cull is **lossless by construction** — §8.10.1 makes `/BBox` a clip, so a culled form cannot mark a pixel and the raster is byte-identical. `app::status::notes::findings` reports only findings that change *what the operator can see*, and it excludes `tolerated` and `compat_skipped` on exactly that argument. `forms_culled` belongs with those two, not with the nine. ★ It becomes wanted the day a **performance** readout exists; it is not wanted on a correctness one. |
| Decode `/BrotliDecode` streams (`Pass 123.0`, `4163ad9`) — read … | A decode filter has no control and should not have one. `/BrotliDecode` is read-only, reached through every path that opens a stream, and the operator's experience of it is that a file opens. ★ The only surfaceable fact would be a refusal — an inline image, or the nonstandard `/Br` abbreviation — and that already arrives as a load error rather than as a setting. |


---

## `shipped` — the engine's `[ ]` is stale — **85 of 162** <!-- counted by tools/walk-engine-backlog.py, 2026-09-10; do not retype -->

**The engine's row is stale: an operator can reach this today.** Sixty-five of ninety (★ 64 → 65 on 2026-09-04, when the encryption-authoring row moved out of `blocked` on the operator's O119 ruling), which is the single largest finding of this triage. Each row names the surface or the call site, and where this project's own record dates the work, the date. These rows are kept, never deleted — `EDITABLE_SURFACES.md`'s own rule, and the argument is the valuable part.

### Document & pages

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| **A page missing `/Resources` — on itself and every ancestor, or resolving to a dangling reference — opens as an empty resource dictionary instead of refusing the whole page tree** (`Pass 290.0`, `556878e`, 2026-09-10) | **✅ WIRED 2026-09-10.** A spacer page with no `/Resources` on itself or any ancestor is what Acrobat writes into his signature-stamp document, and before `Pass 290.0` one such page cost every page in the file; moving the pin to `15a1272` fixed that with no shell code. The shell's work is the DISCLOSURE, owed under rule 4: an empty resource dictionary is a substitution the operator cannot see, and inherited-font text may be missing rather than absent. Three sites, all off-canvas — `Page::resources_defaulted` → `app::status::notes::findings`, pushed FIRST: §7.8.3 inheritance makes a defaulted set the plausible cause of the missing-font lines beneath it; `TextDiagnostics::pages_resources_defaulted` → `app::actions::export::honesty_notes`, now four counters; and nothing on the canvas, deliberately. `/MediaBox` gets no equivalent default; its absence stays fatal. |
| Merge several files into one — three verbs share … | **Reachable — File ▸ Merge, `app::actions::pages::merge_into`.** It loads the source outside the edit closure, calls `merge_document` through `vector_edit` and reports `pages/fields/renamed/bookmarks` on the diagnostic channel. The engine's *"`pages.merge_into` falls through to `command-unimplemented`"* has been false since that wiring landed; the row is stale, not a gap. |
| **Which file does a bookmark open?** — a `/Launch` action now reports the file it names … | **✅ WIRED 2026-09-06, the same afternoon it shipped, and it arrived UNASKED.** The engine resolved a file specification for `/GoToR` and threw it away for `/Launch` — its own reply calls that *"an omission rather than a position"*. The operator case is one this audience has: a table-of-contents PDF whose entries open the other drawings in a folder. `crate::canvas::links::follow`'s `NonNavigation` arm destructures `file` and routes to `text::links::non_navigation_file`, which names the file and repeats the refusal in the same sentence — R13, recognised and disclosed, never executed. ★ That pairing is the design: naming a file is exactly where a reader expects a click to open it, so a disclosure that grew more informative and quietly dropped its refusal would be the worse half. ⚠ `/Launch` stays non-navigation and is deliberately not a `Remote`. ⬜ The `list-outline` half is unbuilt — no table-of-contents export yet to spend the engine's filename fix and `--json` on. |
| **A merge that re-points cross-file bookmarks — `AssembleOptions::source_files`, `pageops::merge`'s third argument, `AssembleReport::outline_items_relinked`** | **✅ WIRED 2026-09-06, and the interesting part is how nearly it was not.** A bookmark opening another of the files being merged used to be dropped; given the sources' file names it is repointed at that file's pages inside the combined document. ★★★ **The engine shipped this as a breaking change with `&[]` preserving the old behaviour — and `&[]` is exactly what a mechanical fix to the new three-argument signature would have passed:** the compiler goes quiet, the tests stay green, and the capability is silently declined by whoever was clearing build errors. ⇒ A compile error is an invitation to read the reply, not to satisfy the compiler. `app::actions::merge` passes the full file name, not the stem that `titles` takes beside it — captions want no extension, a file specification carries one. ⬜ `outline_items_relinked` is not yet on the merge report's disclosure line; named rather than implied. |
| Cut, copy and paste whole PAGES, within a document or between … | **Reachable — `app::dispatch::pageclip` calls `copy_pages`** and pastes through the same funnel, so a page clip is one `EditSession` command and one `Ctrl+Z`. The clip is a real openable PDF by the engine's own design, which is what lets it leave this process. |
| **Open a PDF that contradicts itself, and say what pdfcer decided** — a duplicate dictionary key, an unusable `/Length`, a missing `endobj` … (`Pass 283.0`/`283.1`) | **Reachable — status bar and Document properties, 2026-09-09; the engine's `[ ]` is stale for the disclosure half, still right for the override half.** `Document::load_anomalies()` feeds `app::status::anomalies`, the single derivation both surfaces share so they cannot disagree: the status bar gets a census (`status-group:load-anomalies`), Document properties one row per anomaly naming the object, the key, and what was kept. ★★ No epoch key, deliberately: a load anomaly is true for the document's life, so keying it on `OpenDoc::edit_epoch` would un-tell him on his first nudge; `recovered_disclosure` is the precedent. ⚠ `load_anomalies()` and `recovery()` are disjoint and both can be silent. Not reachable: the override — he sees pdfcer kept `/UseOutlines` and cannot ask for `/UseOC`. Filed as two `wanted` rows (`LoadOptions` re-load, `DuplicateKeyPolicy`); unbuilt — `app/lifecycle.rs` is at the 1500-line ceiling. |

### Text

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Text on a rotated baseline — a CAD title block's `Tm = [0 1 -1 0 e f]` … | **Consumed — `canvas::textsel` reads `line.direction`.** This is the field the engine's row says *"`pdfcer-gui` filed the request and has not yet consumed"*; it is read in the line model and in the selection geometry, which is what makes a swept selection follow a CAD title block's rotated baseline instead of boxing it page-axis. The row is stale. |
| Choose what pdfcer does when bold or italic needs … | **Reachable — Settings, honoured at `app::actions::textstyle`**, which reads `doc.settings.style_policy` and passes it into `FormatOptions`. The engine's row explains its `[ ]` as *"the three-option control shipped in `crates/pdfce-gui`'s settings window … `D:\dev\pdfcer-gui` has not been notified"* — it was notified, and the settings-completeness test would have failed the build if the key had no control. Stale. <!-- old-name-exempt: quoting the engine's own row, which names the deleted `crates/pdfce-gui` by its real historical path --> |
| Copy-on-write a shared form XObject onto one page … | **Reachable — `app::actions::xobject` calls `unshare_form`**, offered as *"Give this page its own copy"* with seven worded refusals (`EDITABLE_SURFACES.md`, the twelve-gap table). It is the option the engine's decision `112` names for an edit that would otherwise change every invocation. |
| Reflow within a block, including justified alignment. Not reachable … | **Reachable — Edit ▸ Reflow paragraph, and a right-click inside the text you are editing, 2026-08-28**, on the operator's own ask. `app::actions::textstyle` calls `reflow_block`. The engine quotes this project's *"three gates … Untouched"* line, which was true when written and stopped being true the day the command shipped; the save-and-reopen gate survives as a **worded refusal with a remedy**, which is a shipped behaviour rather than an absence. |
| Add new page text — point insert and wrapped multi-line … | **Reachable — Edit ▸ Add text**, click to place one line or **drag a rectangle** for a wrapped multi-line box (2026-08-21), committed with `Ctrl+Enter`; `app::actions::apply` calls `add_text`. The engine's *"no font, size or colour surface yet"* predates the Format work: new text is authored with a font, a size and a colour. Stale. |
| OCR as an edit to the open document, not a separate file — `EditSession::add_ocr_layer` … | **Reachable — `app::actions::apply` calls `add_ocr_layer`**, so recognition is an undoable edit to the open document. The engine's *"`gui` still routes through the free-function one-shot (`<stem>-recognised.pdf`, never in place)"* describes the route as it was; both routes exist now and the in-place one goes through the funnel. |

#### ★★★ Text export to a FILE — 2026-09-04, and it is a row this gate structurally cannot see

**Not a table row above, and the tally is deliberately unchanged**, because
this is not one of the ninety. `FEATURES.md`'s *"Extract and copy text — search
index, `ToUnicode`, reading order, page/document clipboard copy"* is
`[x] core / [x] gui`, so `check-engine-backlog.sh` never collects it, so nothing
in this file was ever going to mention it. Recorded here anyway, because the
**shape** is worth more than the row:

> A capability whose `gui` column is already `[x]` can still be **half
> reachable**, and no gate in this project can tell.

That row's `gui` tick was earned by `file.copy_page_text` and
`file.copy_document_text` — the **clipboard** half, shipped 2026-08-14 and wired
2026-08-20. The engine's own words in the row are *"page/document clipboard
copy"*, and they are accurate. What did not exist until 2026-09-04 was writing
that text to a **file**, which is the half an operator asks for when they want
to search a drawing set, diff two revisions, or paste a specification's words
into a specification.

* **The surface**: `file.export_text`, File ▸ Export, beside Export DXF /
  Export image / Export form data. Page scope through
  `imageexport::resolve_pages` → `dialogs::print::tabs::parse_page_range`;
  U+000C or a visible page marker; UTF-8, optional BOM, optional CRLF.
  `app::actions::export::text` + `app::actions::exporttext`.
* **The invariant**: at its defaults it writes byte-for-byte the string
  `file.copy_document_text` already puts on the clipboard. One answer to *"what
  is the text of this document"*, not two.
* **The refusal**: a document with no readable text refuses **before the save
  picker**, and names `File ▸ Recognise text`. A scanned drawing extracts
  successfully and returns nothing, and a zero-byte `.txt` looks exactly like a
  successful export.

★★ ⚠ **CORRECTED 2026-09-09. The paragraph that stood here said the import
half "does not exist in the engine at all" and that "no control was drawn for
it". Both were true when written and neither is true now.** The engine shipped
**`EditSession::place_text`**, which does the whole job in one call — pagination
included, so the `add_text`-overflows-off-the-sheet reasoning below no longer
applies — and this shell has had the control since: `Action::ImportText`,
reached from `dialogs::import_text`'s Import button, implemented in
`app::actions::importtext`, and driven by
`import_text::ATextFileBecomesPages` (`tools/ui-verify/src/checks/roster.rs:170`).

★ **What the module actually spends its lines on is the disclosure**, which is
the part worth carrying forward into any future reading of this row:
`PlaceTextReport` has 23 fields, six of which are judgements the import made
about the operator's own file — a paragraph split across a page break, a tab
collapsed to a space, control bytes dropped, unmappable characters dropped,
a U+000C he may not know he typed becoming a page break, a word too wide to
wrap. Every one is an inference he **cannot see by looking at the result**: a
paragraph split across a sheet looks like a paragraph he wrote that way. Rule
4's surviving half, six times over. The undo promise is **read** from
`coalesced` rather than assumed, because an import over 255 non-blank pages
still places every page and simply fails to group them.

⚠ **The stale history, kept because the shape of the mistake matters more than
the mistake.** This row was filed as
`request_there_is_no_route_from_a_text_file_back_into_a_pdf.md` and pointed at
`open/`. That file is **not in `open/`** — the only surviving trace of it is a
line in the channel's `INDEX.md`. So the row's own citation had rotted as well
as its verdict, and neither was noticed for the same reason as the annotation
block above: **a self-filed gap has no gate.** ⇒ Triage the reply channel every
session; a row that says "filed as X" is a claim that X exists, and it expires.

### Vector objects (drawing-program-style editing)

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Edit a Bézier handle, with grab/hover/live preview. … | **Reachable — `app::actions::vector` calls `move_handle`**, and the stage table records Phase 1 complete *"but for the clipboard (selection, move, resize by grip and by typed number, multi-node move, Bézier handles)"*. The engine's evidence was `grep -i bezier` over the canvas on 2026-08-19, which is four days before the work; **an absence measured once is a claim with a date on it**, and this one expired. |
| Select several nodes and move them as one surgery, one … | **Reachable — `app::actions::vector` calls `move_nodes`** with a slice, so several nodes move as one surgery and one undo entry. Same stale measurement as the Bézier row above, from the same 2026-08-19 sweep. |
| Edit geometry INSIDE a form XObject — `move_node_in_form` … | **Reachable — `app::actions::vector` calls `move_node_in_form`** and its siblings, which is the whole point of the deep hit test below: click a line inside a title block and drag *that line*. The engine's disclosure data (`FormSurgeryOutcome { invocations, pages }`) is what the shell reports back, deliberately as two numbers rather than one. |
| Edit an image, text run or pasted object added in THIS session … | **Reachable by linking the fix, which is the whole of it.** `Pass 186.0` made every content-editing verb resolve a page through the session overlay; `Cargo.lock` pins `04f7ec0`, well past it, and this shell's call sites are unchanged by design. ★ This is the one row in the *shipped* column whose evidence is a **revision** rather than a surface — there is no new control to point at, and no driven check of this project asserts it. If a reader wants to overturn one verdict in this file, overturn this one. |
| Ask whether a page's model has changed — `EditSession::page_content_generation(page_index) -> u64` … | **Consumed — `app::cache` calls `page_content_generation`** to decide whether a cached decomposition still describes the page. This is the verb the engine's row says was *"asked for by name by `pdfcer-gui`"*; it is the answer to that ask, and it is in use. |

### ce dimensions

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Author a perimeter/path-length ce dimension — one number … | **Reachable — the Perimeter measure tool**; `canvas::dimdrag` handles `DimensionKind::Perimeter` and `app::actions::dimensions` calls `place_dimension`. Phase 7 shipped Linear, Two-line and Radius/diameter with snapping and dimension groups. |
| Rotate a placed ce dimension about any pivot — `rotate_dimension(id, pivot, degrees)` … | **Reachable — the ninth grip on the selection box, routed by kind** to `rotate_dimension` (`EDITABLE_SURFACES.md`). The engine's *"notified 2026-08-28"* is the notification; consuming it happened. |
| Override a ce dimension's printed text, or clear the override … | **Reachable — `app::actions::dimensions` calls `set_dimension_label`.** This is `2X <DIM> TYP` on a drawing: the caption is overridden and still tracks the geometry through a later re-scale, and clearing it restores the measurement with no re-measurement. The engine's *"not yet notified as of 2026-08-30"* is out of date. |

### Annotations & markup

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Revision clouds — a scalloped `/BE << /S /C /I n >>` border … | **Reachable — `markup.cloud`, its own glyph, `/BE /I 1.0`** (the operator's request #6). One of the eight markup kinds Phase 6 shipped. |
| **Border line style — preserve, author and clear a dashed markup border** (`Pass 258.0`) … | **Reachable — Markup ▸ Style, Format ▸ Markup, Properties panel, 2026-09-06.** Filed as `request_markupstyle_cannot_express_a_dashed_border.md`; preservation was the ask, the reply shipped all three. ★★★ The defect was wider than reported — `resize_annotation`, `reshape_annotation` and authoring each bake an appearance and each solidified a dash, so a dash died on a resize handle, not only on the colour swatch. **The lesson is about reporting:** a defect reported at one route is fixed at one route, unless the report says what that route is an instance of. Wired as `canvas::markup::linestyle` — four choices, three surfaces, **no phase control**, Table 166's `/D` carrying none. ⚠ `read_border_dash` is `pub(crate)` and `spec_from_dict` carries no dash, so this shell reads `/BS` itself, DISPLAY only; bound in `NO_SURFACE.md` §1d. ⚠ `build_appearance_opts` and `AppearanceOptions::quad_order` are **declined permanently**: the verbs build the options bag themselves, keeping ONE appearance path. |
| Author a markup at an opacity, in one command and one undo entry … | **Reachable — Markup ▸ Style ▸ Opacity, 2026-08-28**, authored through `add_markup_with` so a translucent highlight costs **one** undo entry rather than author-then-restyle. The engine's *"the request originated there, the API now exists, consuming it is their work"* was discharged the day after it was written. |
| Write, correct or clear a note on an annotation that already exists — `EditSession::set_markup_note(annot_id, &MarkupNote)` … | **Reachable — the Comments panel writes, 2026-08-28**: Add note, Edit note, Remove note on every row, through `set_markup_note` / `clear_markup_note` at `app::actions::annots`. Correcting somebody else's typo deliberately leaves `/T` alone, so a fixed comment is not re-attributed to nobody. |
| Reorder a page's `/Annots` array — `reorder_annotations(page, &[ObjId])` … | **Reachable — O99, driven 2026-09-02: the tab-order list drags, with the caret.** `app::actions::reorder` calls `reorder_annotations`. The engine's *"its Tab-order panel is deliberately kept read-only until the drag is wired"* describes the state before that day; the drag is wired. |
| Resolve a link annotation's destination — `Annotation::destination` (one-shot … | **Consumed — `app::cache` calls `annot::page_link_destinations`**, so the links table resolves where each link goes. This is the *"dead-looking table of contents"* the engine's row names, and the reply it shipped the same day. |
| Move anything carrying a `/Rect` — markup, the four text markups … | **Reachable — dragging a markup moves it, driven 2026-08-28** (`dragging_a_markup_moves_it`, asserting travel in both axes). `app::actions::annots` calls `move_annotation`. Before that the gesture was *eaten* by a fork whose branches could both answer *not mine*, which is why the row was right for ten days and is wrong now. |
| Resize anything carrying a `/Rect` — `resize_annotation(annot_id, anchor, sx, sy, &ResizeOptions)` … | **Reachable — `app::actions::annots` calls `resize_annotation`** with the engine's anchor-and-factors shape, so a placed markup resizes by grip. The engine's *"notified 2026-08-28, consuming it is their work"* was consumed. |
| Rotate anything carrying a `/Rect` — `rotate_annotation(annot_id, anchor, degrees)` … | **Reachable — the ninth grip on the selection box**, calling `rotate_annotation` (`EDITABLE_SURFACES.md`). Widgets and ce dimensions route to their own verbs from the same grip, which is what the engine's *"refused by name"* pair is for. |
| Restyle a placed markup annotation — colour, interior fill, line … | **Reachable — the Properties panel's restyle section, 2026-08-19**: colour, line width and opacity on a selected annotation, through `set_markup_style`. The engine's evidence is *"zero call sites there, confirmed 2026-08-19"* — the same day, and the call site is `app::actions::annots`, whose header records being that verb's first caller. |

### Forms (AcroForm)

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Import and export form data — FDF, XFDF and two-column … | **Reachable — `app::actions::forms` calls `import_form_data` and `app::actions::export` calls `export_form_data`**, so FDF, XFDF and CSV all move. The engine quotes this project's own file listing them as ⬜, which it did before the Forms work. |
| Create a field — text, check box, radio, choice, push … | **Reachable — five commands on Edit ▸ Forms, 2026-08-26, on the operator's ask**: text field, check box, radio button, drop-down, push button; click to place or drag for an exact box, and the field exists once Add is pressed. The engine's *"it cannot create a field yet"* was true for nine days of a blocker that turned out not to exist. |
| Give a push button a declared action (`/A`) — `set_button_action` … | **Reachable — placing a button asks what pressing it does, seven ways, 2026-09-01**, driven by `a_placed_button_can_be_given_something_to_do`. This is the row `tools/gates/check-verb-coverage.sh` exists because of: the engine shipped `set_button_action` on 2026-08-30 with a note saying *"your surface is now saying something untrue"* and it sat unread for two days. |
| Read a push button's declared action — `EditSession::button_action(fqn)` … | **Reachable — `panels::forms::button` calls `doc.session.button_action(&fqn)`**, which is exactly the condition the engine's row sets: *"`pdfcer-gui` ticks `gui` when its panel ships"*. The panel ships, and the four states are what let it offer **replace** on an `Unmodelled` action and nothing on a `Foreign` one. |
| Delete a field, a single widget, or a grouping node and its subtree — selected … | **Reachable — `app::actions::forms::delete` calls `delete_field`, and `forms::groups` calls `delete_field_group`** behind Forms ▸ Field groups, previewed before the press (`EDITABLE_SURFACES.md`). The engine's *"the Forms panel is fill-only by design"* describes 2026-08-19. |
| Rename a field, reporting how many descendants the rename reached … | **Reachable — `app::actions::forms` calls `rename_field`**, and the outcome's `action_targets_retargeted` is what tells the operator how many buttons the rename repaired. Stale for the same reason as Delete above. |
| Move and resize a widget — a pure translation carries the artwork untouched … | **Reachable — `app::actions::forms` calls `move_widget` and `edit_widget`**, so a widget both moves and takes a new extent, with the engine's `Pass 187.0` redraw behind it. This is the row where a resize that did **not** redraw would ship magnified artwork, so the tick is worth having. |
| Rotate a widget — `rotate_widget(fqn, index, degrees)` / `rotate-widget` … | **Reachable — `app::actions::forms::widget` calls `rotate_widget`.** The engine quotes this project's own line *"a form field gets no circle at all"*, from 2026-08-28; the circle is offered now, and it routes by kind to the verb `/MK /R` needs rather than to `rotate_annotation`, which refuses a widget by name. |
| Change a field's properties after placing it, without delete-and-re-place … | **Reachable — `app::actions::forms` calls `edit_widget`, and the Properties panel carries the field-scope controls.** The engine's own split — field scope hits every widget, widget scope hits one — is the split the panel draws, because a required flag and a border colour are not the same kind of edit. |
| Copy, CUT and paste a form field — `cut_field` returns … | **Reachable — `canvas::fieldclip` calls `copy_field`, `app::actions::forms::paste` pastes**, with the operator's two chords (`Ctrl+V` a new field, `Ctrl+Shift+V` another widget of the same one). `cut_field` is deliberately **not** called: the panel's Cut is copy + `DeleteWidget`, because the operator pointed at a **box** and `cut_field` removes the whole field — argued at length in `EDITABLE_SURFACES.md`. |
| Recognise and disclose script-driven fields, and natively recompute a whitelisted … | **Reachable — the Forms panel's Recompute**, `panels::forms::edit`. No script is executed on either side; the whitelisted built-in subset is recomputed natively, and an ambiguous stored date is refused rather than guessed. |
| Read a widget's border and visibility — `forms::Widget::border` … | **Consumed — `panels::properties::widgetedit` reads `widget.annot_flags`** and words the unmappable case rather than collapsing it onto the nearest of the four visibilities. This is the reply the engine sent at 2026-08-27 23:13 and says is *"not yet consumed"*; the two properties controls it unblocks are drawn. |

### Fonts & rendering

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Rasterize an arbitrary page region, so magnification is bounded by viewport … | **Reachable — `render::worker` calls `render_page_region` for the canvas**, and `render::offpage` calls it for content outside the crop box. The engine's *"no GUI code path calls it at all"* is the single most consequential stale claim in this file: region rendering is what holds the cost of a zoom flat instead of quadratic, and it is what this shell's canvas is built on. |
| `/Separation`/`/DeviceN`/`Lab`/`CalGray`/`CalRGB` colour spaces on image … | **Reachable — it is what the canvas draws.** The shell rasterises through `render_page_with_view` / `render_page_region`, so an `/Indexed` duotone or a `/Separation` image XObject paints correctly on screen with no code of ours involved. The engine's *"GUI surface deliberately paused by the operator"* is a note about a **control** surface and about a project (`crates/pdfce-gui`) that has since been deleted. <!-- old-name-exempt: quoting the engine's own row, which names the deleted `crates/pdfce-gui` by its real historical path --> |
| Paint shading via the `sh` operator — axial and radial (types … | **Reachable — it is what the canvas draws.** Axial and radial `sh` shadings paint on screen through the same renderer the CLI uses. Same stale *"paused by the operator"* note as the row above. |
| Paint shading patterns (`PatternType 2`, named via `scn`) … | **Reachable — it is what the canvas draws.** A `PatternType 2` shading pattern selected by `scn` paints on screen, anchored to the pattern's own base CTM. Same stale note. |
| Paint mesh shadings — types 4 (free-form Gouraud … | **Reachable twice over — the canvas paints mesh shadings, and `mesh_patch_padding` has a control** in Settings ▸ Colour (`dialogs::settings::colour`). The engine's row names that setting as its own permanent-ambiguity switch and marks `gui` `[ ]`; the switch is drawn. |
| Subtractive (colorant) compositing buffer — a page whose group declares … | **Reachable — it is what the canvas draws.** A page whose group declares a subtractive space composites in four colorant planes on this shell's canvas exactly as it does at the CLI, because it is the same renderer. The 8.7 kB of argument in that row is all about the arithmetic, none of it about a control. |
| Choose how much memory pdfcer may spend blending … | **Reachable — Settings ▸ Colour carries `max_cmyk_buffer_bytes`** (`dialogs::settings::colour`). The engine's *"this column tracks `D:\dev\pdfcer-gui`, which asked for the API and has not wired it yet"* is stale: it was wired with the rest of the Colour group, and the settings-completeness test would have failed the build otherwise. |
| Page-group blend-space source, when `/CS` is undeclared … | **Reachable — Settings ▸ Colour carries `page_blend_space_source`** (`dialogs::settings::colour`), the three-value setting that decides whether an undeclared page group borrows a CMYK `/OutputIntent`. Surfaced with the rest of the Colour group; the engine's `[ ]` is stale. |
| Blend modes — the eleven separable modes (Multiply, Screen, Overlay … | **Reachable — it is what the canvas draws.** The eleven separable blend modes composite on screen in the group's own blending space. Same stale *"paused by the operator"* note as its siblings. |
| Non-separable blend modes — Hue, Saturation, Color, Luminosity … | **Reachable — it is what the canvas draws.** Hue, Saturation, Color and Luminosity are computed by pdfcer itself rather than handed to the rasteriser, on this canvas as at the CLI. |
| Transparency GROUP compositing — pdfcer owns the arithmetic (`pdfcer-render/src/compositor.rs`) … | **Reachable — it is what the canvas draws.** Transparency-group compositing, knockout groups and backdrop removal all happen in the raster this shell uploads. |
| Overprint SIMULATION — ISO 32000-1 §11.7.4.3 … | **Reachable — it is what the canvas draws.** Overprint simulation is on the screen; what is **not** on the screen is the counter that says when it was refused, and that is the row below, where it belongs. |
| Choose whether a grey fill knocks a spot backdrop out … | **Reachable — Settings ▸ Colour carries `overprint_zero_tint_scope`** (`dialogs::settings::colour`), *Grey over a spot colour in print-ready files*, surfaced under O100 beside its sibling. The engine's *"`D:\dev\pdfcer-gui` … has not been offered the setting"* is stale by a filing. |
| Soft masks from `ExtGState /SMask` — `/Alpha` and `/Luminosity` mask groups … | **Reachable — it is what the canvas draws.** `/Alpha` and `/Luminosity` soft masks are built and applied in the raster this shell uploads. |
| Type 3 font rendering — vector glyph procedures (`d0`/`d1` … | **Reachable — it is what the canvas draws.** Type 3 vector and bitmap glyph procedures render on screen. ★ Type 3 **search and copy** is a different row in *Text* with its own `/ToUnicode` gate, and rendering does not imply either. |
| Remove an embedded font's program, refusing by name (reason … | **Reachable — `app::actions::fonts` carries both document-level font verbs**, embedding and removing, and the Fonts panel's `removability` verdict is the control's own gate. The engine's *"a report, not an editor"* was measured 2026-08-19 and the editor arrived after it. |
| Embed a font that's referenced but missing — attach a program … | **Reachable — `app::actions::fonts::embed` calls `embed_fonts` through the funnel**, with `dialogs::embed` carrying the donor mapping. ★ Worth noting because the engine is explicit that it will **not** check the honesty of a donor match: `SuppliedFont::matched` is *"the inference rule 4 governs"*, so this shell owns that claim and its own module header says so. |
| Per-standard render presets (`Pass 128.1`) — a settings … | **Consumed — O100, 2026-09-02.** The presets are read through `entries()` and each set entry's `why` is printed, because `disclosures()` emitted a `why` only for keys a preset leaves alone. That work went back to the engine as a note, and it is the reason a preset's reasoning now leaves the crate at all. |

### Reading, navigation & printing

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Rename a bookmark, or delete one and its subtree — `set_outline_title(item_id, title)` … | **Reachable — `app::actions::bookmarks` calls `set_outline_title` and `delete_outline_item`** (`EDITABLE_SURFACES.md`: *"Bookmarks rename and remove"*). The subtree goes with the parent, as Acrobat does. |
| Reorder and re-parent a bookmark — `move_outline_item(item_id, OutlinePlacement)` … | **Reachable — `app::actions::bookmarks` calls `move_outline_item`.** These were the two verbs `EDITABLE_SURFACES.md` said to *"pick up the moment the engine commits them"* — they were uncommitted worktree at the time of that audit, they are in the lock now, and the panel drags. |
| Expand or collapse a bookmark, independent of moving it — `set_outline_open(item_id, open)` … | **Reachable — `app::actions::bookmarks` calls `set_outline_open`**, kept a separate act from the move for the engine's stated reason: a caller who wanted only one of the two could not undo just that half. The engine's *"No `pdfcer-gui` build reaches this yet"* is stale. |
| Cut, copy and paste a whole BOOKMARK SUBTREE, including between … | **Reachable — `panels::bookmarks::clip` calls `copy_outline_item` and `app::actions::bookmarks` calls `paste_outline_item`**, so a bookmark subtree moves between two open documents — which the engine's row notes **Acrobat cannot do at all**. |
| List, extract, attach and detach embedded attachments — detach removes … | **Reachable — Edit ▸ Insert ▸ Attachments, with extraction** (`EDITABLE_SURFACES.md`); `app::actions::attachments` calls `attach_file` / `detach_file` and words the attacker-controlled-name hazard rather than deriving a path from it. |
| Cut, copy and paste an EMBEDDED FILE — `copy_attachment` / `cut_attachment` … | **Reachable — SHIPPED 2026-09-01**: Copy and Cut on every document-level row, Paste at the top of the panel, drawn only when the clipboard holds one. `cut_attachment` is deliberately not called — the panel's Cut is `copy_attachment` then a `Detach` through the funnel, which is one undo entry and lets the copy fail before the delete is raised. |

### Shell & UX

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Build provenance stamp — `pdfcer --version` states the UTC build … | **Reachable — O101, driven 2026-09-02: the build time in the top bar.** The engine's row is honest about not having checked (*"gui not verified this filing … so this stays `[ ]` rather than being rounded up"*), which is the right posture and is also why the row is wrong. |

### Export

| Row (`FEATURES.md`, shipped) | Why |
|---|---|
| Encrypt a document (AES-256, `/R` 6 only), set … | **Reachable — File ▸ Security ▸ `Encrypt…` and `Permissions…`, wired 2026-09-04 (`OPERATOR_REQUESTS.md` O119).** `crate::protect` is the model, `crate::dialogs::protect` the window, and all three verbs are called from `protect::prepare`: `set_encryption` on the open session, `set_permissions` and `remove_encryption` on a throwaway session re-opened with the owner password. ★★★ The throwaway is not caution — both mutating verbs call `clear_encryption()` on the base, which would disarm `save_incremental`'s `EncryptedSaveUnsupported` guard and let the next ordinary `Ctrl+S` append plaintext objects to AES ciphertext, silently. It is also the authentication: `NotOwner` comes back from the load, not a second code path. ★ O119's three disclosures are all on screen and none waits for a press; the save mirrors `dialogs::redact` part for part. ⚠ Moved from `blocked` on the ruling, not on a driven run — headless tests green, the `ui-verify` checks written and not run. |
| Move, resize and rotate a content-stream object (path, text … | **Reachable — move, resize and rotate ANY object, 2026-08-20**, closing a request the operator made three times; `app::actions::vector` calls `transform_objects`, which wraps each object's operator run in `q <cm> … Q` and so is kind-agnostic by mechanism rather than by match arm. Driven by `resize_scales_a_shape` and `geometry_fields_resize_a_shape`. |
| Reach inside a form XObject for hit-testing — click and marquee … | **Reachable — clicking an object inside a form XObject selects THAT object, 2026-08-27**, and it closed the operator's largest single report: *"when I click on one of the objects all I get is the page selected"*. `hit_test_point_deep` is the pick and the marquee has the same reach, so the two gestures that both mean *select this* cannot disagree. |
| Import an installed Acrobat/Reader trust store … | **WIRED 2026-09-05 — `crate::trust`, and "importing" is a live READ rather than a copy.** Settings ▸ Digital signatures ▸ *Show what is in it* reads the operator's own `addressbook.acrodata` through `pdfcer_core::trust_store::load_from_path`, reporting the anchor count by `/Source` with the file's modification time; `crate::trust::candidate_paths` mirrors `pdfcer-cli`'s four-track list exactly. ★★★ Nothing is copied, and that is the design: pdfcer keeps no anchor file, takes no snapshot and caches no DER — every evaluation reads his file as it is at that moment, because a snapshot has no way to say how old it is that anybody will read. ★★ Measured on his own machine: the store was last written **2024-05-27**, sixteen months stale — exactly what a *1,780 anchors ✓* badge would hide, and why `text::trust::store_line` has no sibling yielding the count without the date. ⚠ **NOT DRIVEN** — `ui-verify`'s `signature_trust_is_reported_as_its_own_fact` was written and not run; driving it on his machine is the thing most worth doing next. |
| Tell which layer (optional-content group) a selected page object is on … | **CONSUMED 2026-09-05, answering our own `request_which_layer_is_this_object_on.md`.** `Pass 250.0` put `oc: Option<ObjId>` on path, text and image objects (`VectorObject::oc()`); `panels::layers::highlight` folds it over the selection, and the status bar names it on the selection line, because a panel-only capability is one he must already know about. ⚠ `selecting_an_object_names_its_layer` is registered and NOT run. ★★★ Two divergences, neither worked around. D1: `FormLeaf::oc()` delegates to the wrapped object, so a page-level `BDC /OC` around the form's `Do` is lost and everything in a form on a layer reports `None`, which the contract defines as on NO layer: a wrong positive. Repaired at depth 1 by composing the engine's two results; deeper it is unrepairable and reported as `Unresolved::NestedForm`, not guessed. D2: `collect_form_leaves` discards `nested.diagnostics`, so `oc_unresolved` is blind to form interiors. ⇒ Ask: thread `img.oc` into each leaf and merge the nested `oc_unresolved`. |
| Apply a redaction as a SAVE-COMMITTED edit, not an immediate file write … | **RETRACTED 2026-09-05 — `shipped` while NOTHING CONSUMES IT.** `EditSession::apply_redactions` has **no call site in this shell**: `Pass 250.2` replaced the collapsing route entirely, `apply_into_session` was deleted, and `redact::sealed`'s pinned census recorded the count going down. The only surviving `apply_redactions(` call is the **free function**, a different thing. ⚠ `tools/verb-coverage.py` cannot catch this — it counts a verb covered when the NAME appears anywhere, and the name still appears as a free function and in doc comments. ⇒ *A hit is weak evidence; only a call site is evidence.* **The ruling kept from the original cell** (wired 2026-09-04, `Pass 250.1`, `225db51`): the engine does not refuse an incremental save after an apply, it removes the hazard, collapsing the session onto the redacted bytes as a clean new base. The cost: the verb finalizes, clearing the whole undo log, so the dialog states the step count and `app::save::has_unsaved_edits` gained a third term. |
| Undo-preserving DEFERRED redaction — a redaction STAGED at Save that leaves the live session and its FULL undo/redo history untouched … | **WIRED 2026-09-05 — `Pass 250.2`, `41095eb` — and it REPLACED `Pass 250.1`'s collapsing route rather than joining it.** Removal is armed at the confirm control and carried out at the save, and the undo log survives (`redact::save_applying_pending`). **Why one route and not two:** two apply routes with different undo semantics, on the one operation that cannot be undone, is a choice the operator would have to understand to make it safely — so `apply_into_session` is deleted, and `removal_happens_at_save` replaces the undo warning. ★★★ **Cancel exists: while armed both ordinary save modes are refused by name, so an operator who changed his mind could not save at all.** ⚠ **NOT claimed:** the rewritten `ui-verify` check was not run; and `EditSession::set_encryption` does not consult the pending flag, so `crate::protect::prepare` can write an encrypted file holding the un-redacted content — unfixed, written up in `EDITABLE_SURFACES.md`. |
| Evaluate a signature's trust against those anchors … | **WIRED 2026-09-05 — `panels::signatures` calls `signature::verify_all_with_trust` and reports THREE facts, never one.** `crate::trust::examine` resolves the anchor pool; the panel prints `Intact:`, `Covers:` and `Signer:` as three labelled lines per signature, in order of increasing uncertainty. No badge, no tick, no colour meaning fine, and no arithmetic combining two facts into a third. ★★★ `NotChecked` renders as itself, and the shell supplies what the engine cannot — WHICH of four reasons applies: opted out, no store, wrong path and corrupt path all look identical to an engine handed no anchors, so `trust::Anchors` has four variants and `the_reason_trust_was_not_checked_is_specific_to_the_state` refuses the one-sentence version. ★★ The `Trusted` sentence names what it did not check — revocation always, validity dates absent a signing-time clock. ⚠ NOT DRIVEN, and nothing here verifies a signature ever reads `trusted`: that needs a real AATL/EUTL chain — an expiring certificate in the repo and the operator's own store. |
| Persistent **"use Acrobat trust store (at own risk)" setting** … | **Wired 2026-09-05 — Settings ▸ Digital signatures, off by default, with the store's path and MTIME disclosed.** The argument, now discharged: importing a store is one act, keeping it as the anchor set across sessions is another, and it is a preference with a privacy shape — it reads a file belonging to another vendor's product, and an anchor set that silently went stale is worse than one never imported. The permission is the ENGINE's `Settings::acrobat_trust_store` (`Off` / `AtOwnRisk`), so one answer governs `pdfcer verify-signatures` too; the location is a SHELL preference (`Prefs::acrobat_trust_store_path`), because the engine models none — *"locating the file is the shell's job."* ★★★ This row turned `dialogs::settings::tests::every_setting_the_store_carries_has_a_control_in_this_window` red, and the red was correct: an earlier session registered the setting and never gave it a control, so the only way to change it was hand-editing `settings.txt`. The fix was a control, not an edit to the test. ⚠ NOT DRIVEN. |
| Trust path validation — the DETERMINISTIC, no-network parts of RFC 5280 … | **`shipped` from this shell's side, and it arrived with NO NOTE at all — caught by this gate on the engine bump to v0.38.0.** `Pass 10.5` added validity dates, CA/`keyUsage` constraints and RSA-PSS certificate signatures, surfacing `PathChecks`. ★★★ **The shell's whole obligation is DISCLOSURE, discharged in the verdict sentence rather than a footnote:** `text::trust::trusted` states in one sentence which anchor was reached, its `/Source` provenance, that every link was checked by signature and every issuer entitled to issue, whether the dates were checked or explicitly were not because there was no signing time, and that revocation was NOT checked — because `pdfcer-core` never touches the network. A revoked certificate chains exactly as well as one that was not. `PathChecks` itself is not read here; that would be a second derivation of one fact. ⚠ **Revocation stays deferred** (`Pass 10.6`); if it lands it is a NEW disclosure — the sentence gains a clause rather than losing one. |
| Copy, cut and paste a selection, within a document or across documents/sessions/processes … | **SHIPPED 2026-09-05, both halves, and the audit it produced is the row's most important content.** `canvas::clipboard::copy` makes ONE `copy_selection(page, &objects, &annots)` call, and `paste_objects` plants both halves from one action. ★★★ But a mixed marquee cannot be REACHED, and the reason is the selection model, not the clipboard: `canvas::selection::SelectionState` makes content and annotations mutually exclusive by construction — one canvas, one selection. ★★ Two engine facts: a mixed paste is two undo entries (`paste_objects` commits content, then calls `paste_clip_annotations`), and a mixed cut likewise, because this shell deliberately does not call `cut_selection` (`edit.rs:11324`) — the delete goes through the funnel so it lands one command like every other edit. Moved to `shipped` on re-measurement: the verdict section had not moved though this cell already said SHIPPED, since `check-engine-backlog.sh` keys on the opening clause and does not judge the verdict. |
| Copy and paste almost any annotation, with its appearance intact — sticky … | **SHIPPED 2026-09-05 — and it exposed a divergence in `pdfcer-core` that the row's own promise does not hold for.** Sticky notes, stamps, text boxes, links and attachments copy and paste with their baked `/AP` (`copy_selection` + `paste_objects`). ★★★ **THE FINDING, and it is an ASK:** `clip_annotation` prefers the modelled spec, and `paste_clip_annotations` plants a `ClipAnnotation::Markup` with `add_markup`, not `add_markup_with` — so for every subtype pdfcer MODELS (squares, circles, lines, ink, polygons, the cloud, text markup) the "lossless" clipboard drops `/CA`, `/T`, `/M` and `/Contents`, the exact loss `Pass 170.0` was written to end. This shell keeps its spec-plus-`MarkupOptions` route for that one shape, forked on the carrier read off the clip (`canvas::annotclip::Plan`), never on a subtype list here. ⇒ **The ask: plant the `Markup` carrier with `add_markup_with`**, or fall back to `clip_raw_annotation`; `the_engine_models_a_square_and_carries_a_sticky_note_whole` goes red the day it lands. |
| Verify a signature's integrity and coverage — `signature::verify_all` … | **CORRECTED 2026-09-05 — this cell was wrong, and so was the engine's `[ ]`.** It read *"`verify_all` is called nowhere, so it cannot say whether the covered bytes were altered."* `crate::trust::examine` calls `signature::verify_all_with_trust`, `panels::signatures` consumes it, and the panel prints the *Intact:* line; the engine's three facts never collapse into a bool and trust is honestly `NotChecked`. ★★ The trust-evaluation row two screens below said so on the same day and this one was never re-read — one file disagreeing with itself about one afternoon. ★★★ **MOVED FROM `wanted` TO `shipped` 2026-09-05, on re-measurement.** The verdict SECTION had not moved even where this cell's own first word said SHIPPED: `check-engine-backlog.sh` keys on a row's opening clause and *"does not judge the verdict"*, so a row filed under the wrong heading passes silently forever. |
| Export page(s) to PNG or JPEG, with real transparency (PNG … | **BUILT — corrected 2026-09-05.** `file.export_image` is registered, dispatched and on File ▸ Export; `app::actions::export` calls `encode_png` and `encode_jpeg`, including the transparent path. ⚠ The gap is closed, but the argument is kept: he asked the engine for PNG/JPEG/SVG export on 2026-09-03, the engine shipped it that day and sent a note, and this shell built none of it and had no row. `export::encode_png(&pixmap, Some(dpi))` with `PageBackdrop::Transparent` is the whole call. The `pHYs` DPI is not a detail — without it Word places a 300 dpi page four times too large, which is the difference between supporting export and the pasted thing being the right size. A transparent JPEG must be refused by name, never silently flattened. Moved from `wanted` to `shipped` 2026-09-05 on re-measurement: `check-engine-backlog.sh` keys on the opening clause and does not judge the verdict, so a row filed under the wrong heading passes silently forever. |
| Export page(s) to SVG 1.1 (vector), from the renderer's … | **BUILT — corrected 2026-09-05:** `app::actions::export` calls it, from the same registered `file.export_image` window as PNG and JPEG. **O120.** `svg::export_svg_view(...)` → `SvgExport { svg, outcome }`, from the renderer's own display-list recording, so it carries images, clips, transparency and blend modes rather than the editing model. Axial and focal-radial shadings go out as native gradients; what cannot be expressed exactly comes back in `ExportTally` and goes **off-canvas**, after the export, per rule 4. ★★★ **MOVED FROM `wanted` TO `shipped` 2026-09-05, on re-measurement.** The verdict SECTION had not moved even where this cell’s own first word already said SHIPPED — `check-engine-backlog.sh` keys on a row’s opening clause and, by its own header, *"does not judge the verdict"*, so a row filed under the wrong heading passes silently forever. |
| Export page(s) to EMF (Windows Enhanced Metafile) — a hand-rolled … | **BUILT — corrected 2026-09-05.** ★★★ Its stated reason for staying `wanted` was a bar this file does not otherwise use — *"the window has not been driven in a running binary"* — while four other rows here are `shipped` and say ⚠ NOT DRIVEN in the same breath. This file's `shipped` means the engine's `[ ]` is not supported by this repository's contents: a question about source, not about a driven run, and undriven-ness belongs in `FEATURES.md`. `emf::export_emf_view(...)` is called by `app::actions::export::emf_bytes`; `ImageFormat::Emf` is the fourth radio in the Export-image window, with `EmfOptions::background: None` for the transparent case. The disclosure names all five reasons a part became a bitmap plus the LibreOffice 24 nonzero-fill warning. ⚠ `EmfOutcome` is `#[non_exhaustive]` with no `Default`, so the shell copies it into `EmfCounts` to keep the counters-to-sentences mapping testable — a new engine counter must be added there in the same commit. |
| Copy page content to the OS clipboard as editable vector (Word/PowerPoint/Excel/a drawing program/LibreOffice) … | **BUILT — corrected 2026-09-05, the most stale row in either project's file.** ★★★ Both blockers it named are gone, one exactly as the row predicted: the placement half *"belongs in a `crates/native-clipboard`"*, and that crate now exists, is a workspace member, carries the `unsafe` in its own manifest, and is consumed at `clipboard::place` behind the registered `edit.copy_as_vector`. ⇒ **A row that correctly designs its own fix is the most dangerous kind to leave open**, because the fix arriving looks exactly like the proposal and nothing re-reads it. The format order is measured, not chosen — SVG, EMF, PNG, `CF_DIBV5`, one transaction; place only the raster formats and Word degrades the paste to a flat picture that looks correct and cannot be ungrouped. ⚠ Also moved from `wanted` to `shipped` on that re-measurement: `check-engine-backlog.sh` keys on a row's opening clause and *"does not judge the verdict"*, so a row filed under the wrong heading passes silently forever. |
| Read an annotation's rotation, set it absolutely, and get the appearance's placement quadrilateral … | **BUILT AND DRIVEN 2026-09-07 — the day the engine shipped it, because this shell asked.** `Pass 155.2` answers `request_an_annotations_rotation_angle_cannot_be_read.md`. ★★★ All three halves are consumed: `appearance_placement` draws the outline and all nine grips, `appearance_rotation_degrees` seeds the Properties Angle field, and `set_annotation_rotation` commits absolutely — the shape a typed field needs, which the delta verb could not give. The engine took our addendum over our own request, deleting four copies of its logic from this shell. ★ `RectDerivation::PreviousRect` still genuinely grows on every turn — nowhere to record an orientation — and `text::rotating::rect_still_grows` fires on that rule alone. ⚠ Still owed: baking an appearance for such a mark. | `canvas/annotquad.rs`, `canvas/handles.rs`, `canvas/selection/mod.rs`, `panels/properties/geometry/annot.rs`, `app/actions/annots.rs` (`set_rotation`), `text/rotating.rs`, check `rotating_a_markup_turns_it` |
