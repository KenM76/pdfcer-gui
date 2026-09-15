# HANDOFF — the long-form record

> # ★★★ START AT `RESUME.md`, NOT HERE.
>
> `RESUME.md` carries the measured state, what to do next, and what not to do.
> It is one screen and it is current.
>
> **This file is the institutional record**: the standing rules, the phase
> order, the six obligations of registering a command, and every finding this
> project has accumulated. It is authoritative and it is long, and its §1
> status table has been superseded four times — which is exactly why the
> resume point moved out of it.
>
> Read this one when `RESUME.md` points you at a section, or when you need the
> reasoning behind a rule rather than the rule.

## 1. Where things stand, in one screen

> ### ★★ 2026-08-18, at `ed58337` — read `RESUME.md` for the live numbers
>
> The tables below are a **layered record**, each dated, each superseded. Do
> not read down them looking for current state; `RESUME.md`'s one table is the
> current state and it is re-measured, not edited.
>
> What this section is still for is the *history* of a number, which turns out
> to matter: on 2026-08-18 `catalog.rs`'s icon-coverage heading was found
> claiming *86 of 101 named, 15 refused* against a registry of 94 — the
> **fifth** drift of that pair, and the test added after the fourth had not
> caught it, because it pins the split against its own literals and the
> sentence was never one of them. That heading now carries no numbers.
>
> Landed this day: the print dialog's **paper list, driver Properties… button
> and restored tray control**, and `file.new_from_template`'s **page-size
> chooser**. ★ **Neither has been driven** — `ui-verify` needs the operator's
> desktop and the two checks are written and unrun. Under §2 that means both
> are *implemented and unverified*, and `RESUME.md` says so in those words.


| | |
|---|---|
| **Shell HEAD** | `3e27b79` — clean tree |
| **Engine HEAD** | `D:\Dev\pdfcer` at `b943ea1` |
| **Tests** | 1,184 passing, 0 failing |
| **Gates** | 8 of 8, 0 skipped |
| **Commands** | 90 registered · 88 declared-and-deferred |
| **Latest build** | `D:\builds\pdfcergui-20260813-2248-b943ea1-a748414\` |
| **Requests owed by pdfcer** | **none.** Four filed and answered on 2026-08-14 — revision clouds, markup note text, markup opacity, tab-order authoring. Three are **accepted and scheduled, none started**; they block *items within* Phase 6, not Phase 6 itself. From the fourth, **`widget_rects(page_index)` shipped immediately** (engine `e8e9881`) and canvas form filling uses it. Tab-order *writing* stays blocked on their F4 — see §8. |

> **★ The table above is from 2026-08-13 and is superseded three times over.**
> A 2026-08-14 session landed the Read-mode gate and Phase 7; a
> 2026-08-15 session landed Phase 5's one-run text editor. Measured at
> the end of the latter: **1,744 tests passing, 0 failing · 10 of 10
> gates, 0 skipped · 101 commands registered · 31 groups · 31
> scaffolded.** `FEATURES.md`'s own header carries the same figures.
> Re-measure rather than quoting either table if any time has passed;
> the numbers above are the ones a test pins, and prose drifting from
> them is a defect this project has now had four times.
>
> **Measured 2026-08-17 at `8931f0b`: 1,818 tests passing, 0 failing ·
> 12 of 12 gates, 0 skipped.** Note the gate count is **12**, not the 8
> the table says and not the 10 the paragraph above says — it has grown
> twice since either was written, which is the same drift again. Run
> `bash tools/gates/run-all.sh` and read the summary rather than
> believing any of the three numbers on this screen.

### ★★★ 2026-08-17 evening — the machine was freed, and everything was driven

The morning's four commits landed with the operator using the PC, so nothing
was verified in pixels. That queue is now **worked through**, and driving it
found more than it confirmed. Measured at `a709afc`:

| | |
|---|---|
| **`ui-verify`** | **22 passed · 0 failed · 3 skipped** (was 19/1/4) |
| **Tests** | 1,823 passing, 0 failing |
| **Gates** | 12 of 12, 0 skipped |
| **Engine** | `D:\Dev\pdfcer` local `main`, via `git = "file://…", branch = "main"` |

**Three harness defects, each producing a confident wrong answer, and each
worth more than the check that found it.**

1. **`delete_key` was reporting the Read-mode gate as a selection defect.** It
   clicked page content and asserted a selection appeared, having never set the
   mode — and the shell's **default mode is Read**, where that click is
   correctly refused. What gave it away was not reading code: **six doc-points
   spread across a dense CAD sheet all reported `hit 0 object(s)`.** A hit test
   that misses everywhere is not a hit test, it is a gate. Two checks in this
   suite were asserting **opposite** things about the same gesture and only one
   established the mode.

2. **Chords never worked, for the whole life of the project, and the recorded
   diagnosis was too broad.** §8 said *"synthetic keyboard input does not reach
   the target window"*. It does — the same API delivers a plain Delete. Only
   **modified** chords failed, because `keybd_event` posts asynchronously and an
   egui app drains the queue once per frame: modifier-down and key-down in the
   same microsecond give it no frame in which the modifier is held and the key
   is not, so `Ctrl+2` arrives as a bare `2`. **Three 12 ms sleeps.**
   `find_opens_and_finds`, which had never passed here, now does.

3. **The `ui-rect` trace is a CHANGE LOG and could not say a control had
   stopped being drawn.** It emits only when a rect *moves*, so a control
   swallowed by the ribbon overflow left its last rect standing forever. That
   made the new UI-scale check report **18 controls as laid out outside the
   window**; all 18 were fine and the screenshot showed a clean ribbon with a
   *5 more* button. Fixed at the source: the application now emits
   `ui-rect-gone name=…` at frame end and forgets the retired rect. **Every
   region-based check in the suite is sounder for it.**

**And one I caused by arguing myself into it**, which is the one to read
twice. The UI-scale check writes `preferences.txt` and I left it holding 1.8
"on purpose", reasoning that tidying up would hide inherited state. Next full
run: **3 passed, 1 failed, 21 skipped.** Twenty-one checks could not begin,
because they are written against an 1100 pt window and met a 611 pt one. The
distinction I had missed is **who owns the state**: `layout.ron` and
`recent.txt` are written by the *application* as a consequence of being driven
and erasing them would hide what driving it does; `preferences.txt` here is an
**input the harness injects**, and an injected input is one it owes the suite
a return to neutral on. Restored via a `Drop` guard, because that function has
eleven returns.

**What the driving confirmed about the application**, as opposed to the
harness: UI scale is correct and shipping-quality — client area 1100→611 pt at
1.8× exactly, all measured chrome at ×1.80 of the window, all 68 declared
regions inside it, and the 180 % screenshot fully legible. One real app defect
fell out: a scaled profile **flashed at 1.0 for the first frame**, now fixed by
applying the scale in `lib.rs` before the first frame and tracing
`ui-scale-initial`.

**Known limit, not yet a defect worth fixing:** at 1.8× on the shipped
1100×800 window the two default dock panels take 550 of 611 pt and the canvas
is squeezed to a sliver at 10 % zoom. Correct behaviour from every component —
the docks are sized in points and points got bigger — but the *composition* is
poor, and there is no minimum-canvas guard. On a maximised window it does not
arise. Worth a `MODES_AND_PANELS.md` decision before anyone calls it a bug.

**Still not driven:** the opening-view trio and the freehand-at-0.25 pt stroke.
Both have their assertion shapes ready (`opening-view` and
`markup-commit raw=/kept=` are live trace lines) and neither has a check yet.

### ★★ 2026-08-17 — the operator's report, and what it turned up

> *"I tried a lot of the features that have been added only to find there is no
> surface for changing or editing the settings for them. please add the ones
> that are missing for all of the features currently supported in the gui. also
> port the settings dialog from the pdfcer gui. also the print dialogue didn't
> work."*

Three commits. Every one of them found something worse than the thing reported,
and all three failures are the **same shape** — wiring that no test in the
workspace could see:

| # | reported | found |
|---|---|---|
| `6d790db` | print didn't work | `pdfcer-print` was linked into every shipped binary and the adapter's four calls still returned `NotLinked`. **A green test held it there**: `every_hole_refuses_rather_than_guessing` asserted all four refused, which was correct while unlinked and became a lock the moment it was not — doing the right thing would have turned the suite red |
| `87b4f3d` | no settings surface | `file.settings` inert for the whole project — and, measured against the old shell, **nine of its thirteen settings were persisted, shown, edited and never read by anything**, discarded at every call site that built its own option struct. `app::settings` is now the one funnel and a `syn` check enforces it. D10's second half closed, proved in pixels |
| `4035b64` | can't change a markup's colour | Markup ▸ Style declared `Item::custom("colour_swatch")` since S2 and **no renderer ever matched the kind**, so the group shipped as a caption over an empty band. The manifest test asserted the item was *declared* and passed correctly |

**The generalisation is worth carrying**: there are now three distinct ways for
a control to ship inert, and each defeats a different guard.

1. **A command with no dispatch arm.** Caught by `shell::commands::reach`.
2. **A linked crate with a refusing adapter.** Caught by nothing — the
   adapter's own tests asserted the refusal.
3. **A declared `Item::Custom` with no renderer.** Caught by nothing, and it is
   the quietest: a `Custom` item carries no command id, so it is invisible to
   every check built on `command_references()`, and the manifest test that
   *does* see it is asserting the manifest, which was right.

Only one oracle sees all three: driving the binary and reading what it declared.

**D11 was also broken again, three days after being written, by someone who had
read it** — the settings window's headings used `.strong()` and rendered pale
grey on pale grey. `tools/gates/check-strong-text.sh` now enforces it, found a
third latent instance in `egui-shell` on its first run, and had to learn to
measure its window in *code* lines rather than source lines so a well-commented
fix would not fail a gate a terse one passes.

### ★ The three follow-ups, resolved — two built, one measured and blocked

| | outcome |
|---|---|
| **Measure ▸ Set scale** | ✅ `980971f`. The model was salvaged whole in Phase 7 and only a window was missing. **Manage groups stays deferred and its reason was rewritten**: it waited on "the same absent dialog", the dialog landed, and the entry stays — because rename and delete are *not in the shipped `EditSession` surface* and a management window missing half its verbs is worse than none |
| **The seven `view.*` settings** | ✅ `29cdc31`. **Two built, five deleted.** Four named capabilities that do not exist; the fifth, `app_initiative`, existed to switch off a behaviour pdfcer does not have. All seven unregistered on R8, the empty Render group deleted, 32 groups → 31 |
| **The Format contextual tab** | ⛔ `3784cca`. **Blocked, not unbuilt** — see below |

**The Format tab is the finding worth carrying.** §5.8 specifies twenty-four
property editors across six selection types and the tab can carry **one**,
`Delete`, which it already has. Two independent blockers:

1. **`EditSession` has no verb that modifies an annotation.** `add_markup`,
   `add_text_annotation`, `delete_annotation` and two deletion predicates is the
   whole surface. Delete-and-re-add is not a workaround — it loses the
   annotation's identity and with it its `/NM`, its z-order in `/Annots`, and
   any reply thread hung off it as `/IRT`. The **one** exception is the ce
   dimension row: dimensions have a style model and nothing else does.
2. **The canvas selection cannot address an annotation.** `Selection` is
   `page + object + subpath + node`, a paint-order index into page *content* —
   which is what makes it immune to zoom, and also means a markup or a dimension
   is not selectable at all.

The second is ours. The first is filed, along with a request for an
`annotation_at(page, point)` sibling of the `widget_rects` query that unblocked
canvas form filling — the exact precedent, and it worked.

### Four requests open to pdfcer, all filed 2026-08-17

`open/` was empty before this session. It now holds four, three of them from
one operator question about print:

| request | finding |
|---|---|
| `devicesettings_pick_tray_is_never_read` | the field is declared, documented, plumbed through `spool`'s signature, and **read nowhere**. The GUI shipped a checkbox for it; the checkbox is removed |
| `orientation_auto_is_per_job_not_per_page` | documented as per-page in a heading that says so, implemented per-job — `build_devmode` is called once with `first_page_pt` |
| `no_paper_size_selection_in_the_print_path` | no paper list, no way to request one, no route to the driver's properties dialog. The dialog now **discloses** which paper the job is planned against and that pdfcer cannot change it |
| `no_verb_modifies_an_existing_annotation` | the Format-tab blocker above |

### …and three more on 2026-08-17, so `open/` holds SEVEN

All three came out of working through `NO_SURFACE.md`'s rows, and **all three
are the same shape**: a GUI surface that looked unbuilt turned out to be an
engine capability that is absent, or present-and-unreachable.

| request | finding |
|---|---|
| `redaction_fill_is_unreachable_from_the_search_path` | `/IC` is written, read and painted — but `EditSession::author_text_matches` hard-codes `fill: None` (`edit.rs:11719`), so no caller can set it on a mark from *Find and mark*. A swatch would be honoured on whole-page marks and silently dropped on searched ones |
| `redaction_overlay_text_is_authored_and_never_drawn` | `/OverlayText` is **written into the PDF and never read**. `gather_page` does not look at it, `build_overlay` draws filled boxes only, and the annotation carrying the string is deleted at apply. Type *REDACTED*, get plain black boxes, no report row. **The sharpest form of it is the disclosure, not the paint**: `ARCHITECTURE.md` says the deferral is *"disclosed at mark time"* and there is no mechanism in the API that discloses it at mark time or ever — so a shell reading only the API cannot know to say anything |
| `no_verb_sets_a_pages_media_box` | nothing in `pdfcer-core` writes a `/MediaBox`, so `file.new` can only ever be A4 without ten template assets — and still no custom size. Priority **low**, stated as such |

#### ★★ Two pdfcer-gui sessions were running at once, and both filed the same request

The overlay-text finding was reached **independently by two sessions four
minutes apart** on 2026-08-17, and filed twice. The duplicate
(`request_overlay_text_is_recorded_and_then_dropped.md`) has been **withdrawn**
and its one unique contribution folded into the surviving file, which was both
earlier and better — it identified that the real gap is the missing
**disclosure** rather than the missing paint, which the duplicate did not.

Three things to carry:

1. **The channel's `open/` is shared mutable state and nothing locks it.** The
   README's *"one topic per file"* rule is written against a file carrying
   several asks; this was the mirror failure, several files carrying one ask,
   and it costs the same in triage — the reader answers one and the other
   lingers looking unanswered. **List `open/` again immediately before writing
   into it**, not only at session start.
2. **The other session found things this one missed**, and the difference was
   not effort: it read `carrier_detect_disclose` and `ARCHITECTURE.md` as well
   as the code path, and found a `/IC` **non-RGB** defect that is a third
   distinct problem in the same struct. Converging on the same file is
   evidence the finding is real; the *differences* between two independent
   write-ups are where the value is.
3. **Withdraw your own duplicate rather than the other's**, and say in the
   surviving file that you did. A deletion nobody records reads, to the next
   session, as a request that was never filed.

**★ The pattern across all three, worth carrying into the next sweep.** An
engine field that exists, is documented, and is even **written into the file**
is not evidence that anything reads it. Two of these three reach the PDF today.
Distinguishing *supported* from *accepted and discarded* takes following the
value to its **consumer** — which is §10's *"registration is not
implementation"* one layer down, and it is why a `NO_SURFACE.md` row is never
automatically a build-the-surface task.

### ★ The print set, put through the channel 2026-08-18 and being worked in parallel

The operator reported the print gaps a **third** time — *"pretty much every
program I have ever seen lets you press a properties button beside the selected
printer"* — and instructed that the requests be worked by the pdfcer session in
parallel rather than queued.

**The root cause is one design choice, and finding it took three passes.**
`pdfcer-print`'s `build_devmode` (`lib.rs:2188`) **synthesises a DEVMODE from
zero** — `DEVMODEW { dmSize, ..Default::default() }` — sets the two fields
pdfcer knows about, and hands that to `CreateDC`. It never asks the driver for
one. That single fact explains all three asks at once:

* **no sheet size**, because there is no DEVMODE to put a `dmPaperSize` *in*;
* **no properties dialog**, because `DocumentProperties` *returns* a fully
  populated driver DEVMODE and `spool` builds its own and accepts none — so
  whatever the operator configured is discarded;
* **no per-page paper**, for the same reason plus the two siblings.

The ask is therefore ONE change: start from the driver's DEVMODE and let a
caller supply one. The request was restructured to lead with that, the two
earlier symptom-level framings are kept as an appendix (they show why the first
two answers were wrong), and the three print requests are cross-linked with a
standing note in the channel README.

**★ The boundary question is worth carrying**, because it was genuinely
arguable and the answer generalises. `pdfcer-gui` links `pdfcer-print` and has a
window handle, so it *could* call `DocumentProperties` itself. It must not: the
dialog's **output** is a DEVMODE, and a DEVMODE is meaningless to anything but
`spool`. A GUI that opened the dialog and could not hand the result anywhere
would be rebuilding the `pick_tray` defect **deliberately** — an operator
configuring settings that are then thrown away. And `pdfcer` prints too, so
paper selection living only in the GUI is the same boundary error mirrored.

The test that decided it: **not "is this a UI call?" but "where does its output
have to go?"** A UI call whose result only one crate can consume belongs beside
that crate.

Nothing is built on this side and nothing should be. The GUI half is one
dropdown and one **Properties...** button beside the printer combo, and under
R9 neither can honestly exist until there is something behind them.

### `NO_SURFACE.md` — the inventory, kept

Everything below is condensed from it. The full list, with `file:line` for every
row, is in **`NO_SURFACE.md`** at the repo root: every tunable in the crate an
operator would plausibly want to change and cannot, plus the 22 registered
commands with no dispatch arm and the recorded reason for each.

It exists because an inventory that lives only in a session is one somebody
re-derives, and this one took a long sweep to produce. It also carries its own
correction: its headline finding — *"Markup ▸ Style renders an empty captioned
band"* — was fixed while the sweep was running, and the row is kept struck
through rather than deleted, because the **shape** of that failure recurs.

### What is still missing, from the inventory sweep

**★ This list was worked through on 2026-08-17 and four of its five rows turned
out to be something other than what they said.** The corrected list is below;
the original is kept in each row because *the shape of the mis-reading is the
reusable part*, and it recurs.

| the sweep said | what it actually was |
|---|---|
| **Redaction** — fill, overlay text, quadding are three `None`s, *"the engine takes all three"* | ⛔ **Blocked, both of them, and not visible from the type.** `fill` is honoured only when the GUI builds the spec — `EditSession::author_text_matches` hard-codes `fill: None` at `edit.rs:11719`, so every mark from *Find and mark* ignores it. `overlay_text` is **written into the PDF and never read**: `gather_page` does not look at `/OverlayText` and the annotation carrying it is deleted at apply. Two requests filed; **no control shipped**, because a half-honoured setting on the one irreversible operation is worse than none |
| **Markup** — arrowhead length and angle | ⛔ **A category error.** They are screen-space **cursor** constants and `band.rs` says so: *"this is not a promise about that size, it is a statement about direction."* The annotation's own `/LE` head is the engine's. A control would read back a value and change nothing about the authored arrow. `RIBBON_IA.md`'s Format ▸ Arrowheads means the `/LE` style, which is a different thing entirely |
| **Markup** — ink simplification tolerance | ✅ **Not a missing setting — a live defect, fixed.** It was a `const` derived from the pen's *default* width, and the pen became a control on 2026-08-17. At 0.25 pt the fixed tolerance was **4× the stroke's half-width**, so the simplification could author a curve the operator did not draw. Now `Pen::simplify_tolerance_pts`, asserted at both ends of the range |
| **Snap and drafting** — *"zoom min/max, default fit mode …"* | ⬜ **Partly closed.** Default fit mode and the rulers/grid/guides default visibility shipped as `app::prefs::opening` on 2026-08-17. Snap tolerance (10 px), selection tolerance (6 px), zoom min/max and the alphas are still open and still preference-shaped |
| **No UI-scale or base-font-size control anywhere** | ✅ **Built 2026-08-17** — `Settings ▸ Appearance`, a multiplier on the OS setting, live-previewed like the theme. It was not a hard-coded constant: `ctx.set_zoom_factor` was never called at all. **`egui` ships a built-in `Ctrl` `+`/`-`/`0` handler for it, and this shell switches that off** (`app::configure_context`) because those chords mean *page* zoom — so the one path that would have surfaced the gap was closed for a good reason, and closing it removed a capability nobody had decided to have |
| **New document** — always A4, on a machine whose drawings are A1 and A3 | ⛔ **Blocked on the engine, and this is the one that looked most like an ordinary GUI task.** **Nothing in `pdfcer-core` writes a `/MediaBox`** — verified three ways; `EditSession`'s page verbs are rotate, delete and reorder. So the only shell-side implementation is one checked-in template per size, which is **ten** once landscape is counted and still cannot answer a custom size. Filed as `request_no_verb_sets_a_pages_media_box.md` (priority **low** — nobody drafts a sheet in pdfcer) and **neither implementation built**, because ten assets that still fail the custom case is a half-capability that looks like progress and forecloses the real fix |

**★ A framework default you switch off may have been carrying a capability you
never decided to have.** That is the UI-scale row's lesson and it generalises:
the audit that finds these looks for *constants*, and this one was an absence.
Worth a sweep of everything `configure_context` and the theme layer disable.

**★ The generalisation, which is the point of keeping this table.** A row in
`NO_SURFACE.md` says *a value is hard-coded*. It does **not** say the value
should become a control, and it does not say the value is correct. Of the four
worked through, one had to stay hard-coded, one was a bug rather than a gap,
one was blocked in the engine in a way the type signature actively conceals,
and only part of one was the ordinary "build the surface" task it looked like.
**The only way to tell is to read what consumes the value** — the same move
that separates a registered command from an implemented one.

---

**Everything the operator asked for is shipped.** Phase 3 and Phase 4 are
complete, along with Print, Forms-fill, Icons, Open/Recent/Close and Find.
Every loose end the build agents reported has been closed.

**The operator gave the order on 2026-08-14**, and it is:

> **Phase 6 (markup) → Phase 7 (measure) → the three small unblocked items
> → OCR → Phase 5 (text editing).**

### ★ Where that order has got to, as of 2026-08-14 (second session)

| | |
|---|---|
| **Read mode is genuinely read-only** | Asked for mid-session and built. Capability is derived from the **mode's tab list in the manifest**, never from the string `"read"`, so the ribbon and the canvas read one sentence. Closes **`DEFECTS.md` D6**. Proven by `ui-verify` driving the real window, not by tests. |
| **Phase 7 — measure** | **The salvage landed 2026-08-14 and three tools place dimensions**: Linear (three clicks — what, to what, where), Two-line, and **Radius / diameter**. `measure_tool.rs` came across whole into `canvas/measure/{pick,scale,state}.rs`, the 12.M1 snap primitives into `canvas/snap.rs`, 45 tests carried, **no engine API had moved**. ★ **The radius/diameter blocker is closed, by operator decision.** This row used to say the gesture had no natural end and the only place to say "done" was an accept box decision 024 retired — true, and the operator's answer on 2026-08-14 was to give it **two** endings that are not boxes: a **double-click** on the canvas and a registered **`measure.finish`** command, both routed through one commit path in `canvas/measure/circular.rs` so they cannot author different dimensions. Finish is gated on a new condition, `measure.finishable` (the tool armed *and* a non-degenerate fit), because a Finish that is always enabled is a control that does nothing on almost every press. The snap query is also wired now. What remains: **Set scale** still has no dialog to ask the length in; Area and Count still need engine changes; Angular is core-complete with no tool. See `SALVAGE.md`'s Phase 7 entry for the three deliberate departures from the source and the axis collision it surfaced. |
| **The three small unblocked items** | Two are done — the **edit-disclosure surface** and the **chord/mode gate**. Panel toggles are the third and the operator has chosen the semantics. |
| **Four operator decisions taken** | 2026-08-14: chords gate on tab membership; radius/diameter gets **both** a Finish command and a double-click; an open panel's control **closes** it; and `⚠` was to be fixed by **adding font coverage**. |
| **★ …and the fourth decision was answered by a measurement instead** | The operator chose to bundle a font for `⚠`. **No font was needed: `⚠` was never missing and renders correctly.** The broken thing was the *gate's predicate* — `epaint`'s `Fonts::has_glyph` asks "is this drawn by a face other than the one supplying the substitution mark?", so it answers `false` for every codepoint whose first supporting face is that one. The unanswerable demonstration is that **`has_glyph(Monospace, 'A')` is `false`**. So `DEFECTS.md` D12's measured lists were an artefact of the instrument, and four of its thirteen "shipped tofu" sentences were fine all along. **No dependency, no font data, zero added bytes.** The lesson is the general one: *a measurement is only as good as the predicate behind it*, and D12 is rewritten with the wrong claim kept visible. The gate was then widened to every `text/` module and **found two real tofu boxes on its first run** — both now fixed; see D12. |

**Two taxonomy questions were open and are the operator's**, both of the same
shape as the `edit.form_fill` → `view.panel_forms` move that is already in
this file. ★ **The first is now closed — answered and shipped on 2026-08-14 —
and is kept here struck through rather than deleted**, because the pattern is
the useful part: a chord refused in a mode where the operator plainly needs it
is evidence that the *command's tab* is wrong, not that the gate needs an
exception. That is twice this has happened and twice the fix has been a tab
move.

1. ~~**`edit.copy_page_text` sits on the Edit tab**~~ — **CLOSED by the
   operator on 2026-08-14: the destination is File ▸ Export.** The question
   was that `Ctrl+Shift+C` was refused in Read while Acrobat Reader copies
   text, which is the standard Read is measured against. Copying is not
   authoring, so both verbs left the authoring tab: `edit.copy_page_text` →
   **`file.copy_page_text`**, `edit.copy_document_text` →
   **`file.copy_document_text`**, tokens 122 and 123, the chord following the
   command in the manifest keymap. Export rather than a new Clipboard band,
   because an export is content written out to somewhere that is not this
   document and the destination — clipboard rather than path — is what the
   label says. **Edit ▸ Clipboard was deleted rather than shipped empty**, so
   the group count is **31**, not 32; that number is quoted in six places and
   all six moved together. One test now stands under the restored property,
   `both_text_copy_commands_are_offered_by_every_mode`, because nothing else
   would notice a revert. (At the time that test was written neither command
   had a dispatch arm; **both were wired on 2026-08-14** by the canvas
   text-selection work, and both read the same page extraction the canvas
   does, so ribbon-copy and selection-copy cannot disagree.)
2. ~~**Worded decline**~~ **— CLOSED 2026-08-14, built as specified.** `ZoomOutcome::NoBounds`/`NoCanvas` are worded in the status bar through `app/status/decline.rs`; the ceiling-clamped region zoom is deliberately left unworded as a partial grant. One thing came back with it: no chord binds `view.zoom_selection`, and its ribbon control is greyed exactly when it would decline. **Settled 2026-08-14 under the reference-application instruction** (§3 item 4): SolidWorks and Acrobat both reach zoom-to-selection by right-click and only a drawing program binds a key, so it joined the `canvas.object` context menu and **no chord was invented** — a drawing program's key is a bare digit, this shell's chords are `Ctrl`-modified by construction, and `Ctrl+1/2/3` are the mode selector. A menu on an object implies a selection, so the decline sentence stays **race-only**, which is the right shape: it is a safety net for the case where bounds evaporate between the frame that drew the enabled control and the frame that applied it.

Phase 5 is therefore **last**, not next — which is worth stating plainly,
because it is the defect that began this project (*"text editing is weird
and doesn't just edit the existing box and move the text correctly as you
type plus flow to the next line doesn't work"*) and every earlier version of
this file treated it as the obvious next move. It is not. Do not start it
early.

Two things that order does not tell you, and that cost a day to find out:

- **Phase 6 and Phase 7 are both bigger than their rows implied.** Neither
  is "add kinds"; both begin by building a canvas tool substrate this shell
  does not have. See §8.
- **OCR is a licensing question before it is a GUI one.** The engine can
  recognise text end to end (`ocr::layer` writes the invisible sandwich at
  render mode 3, the `ocrs` weights ship at 12,240,008 B) and **no shell has
  a surface**. But `GUI_ROADMAP.md` records the blocker as *shipping a
  CC-BY-SA-4.0 model in an MIT repo* — "not a GUI problem". Settle that with
  the operator before building anything, and note the engine also says
  recognition quality is **unproven**: its only test documents are vector
  PDFs that already contain text.

---

## 2. The founding rule, which is not a slogan

> **Verify by driving the binary, not by a passing test.**

The project exists because two defects were invisible to a green suite.
Since then the count of defects found *only* by running the program and
reading its trace or its pixels has reached **eleven**:

1. `Ctrl+O` printed in a tooltip, in the keymap, bound to nothing.
2. The icon painter existed, was tested, and was never passed to the ribbon
   — the whole ribbon was text buttons.
3. Find's current-hit highlight completely covered the word it highlighted.
4. Find's bar drew 108 pt left of its place for one frame on every open.
5. An undrawn page used a fill that read as blank paper, so a page still
   rendering looked like an empty one.
6. That page's explanatory sentence was centred in the *page* rather than
   in the part of the page on screen — a metre below the window.
7. A newly added panel was invisible to anyone who upgraded.
8. The grid was a tint rather than a grid: a one-point minor step, ~2,450
   lines a frame. **A screenshot could not catch this one** — 2,450
   hairlines and a wash are the same picture. It was found by printing the
   ladder the running app had actually chosen.
9. The page-text extraction was paid **at open** rather than on the gesture
   that needs it — 392 ms on the benchmark sheet, charged to an operator who
   had touched nothing. **The suite was green and the cache was working**:
   exactly one extraction happened, which is all a test can ask about. What
   was wrong was *when*, and the only thing that carries a when is a
   timestamped trace line. Found by reading `page-text` in a driven run and
   noticing it sat beside `open` instead of beside the first sweep.
10. The freehand ink trail was read **after** the gesture machine had already
    cleared it. `GestureState::update` drops its own drag on the frame it
    reports `Complete`, and `ink::sync` was called after it — so on exactly
    the frame the release arrived the trail answered `None`, and every
    freehand stroke authored **two points**. Every unit test passed: they
    call `drag` directly, and **none of them can see the order
    `canvas::interact` calls two functions in.** Found from the trace line
    `markup-commit kind=Ink raw=2 kept=2` on a drag that was hundreds of
    points long — which is also why that line carries `raw=` beside `kept=`,
    since a build whose simplification did nothing emits an otherwise
    identical line.
11. The redaction panel's apply control was laid out **below the bottom of
    its own pane** — declared at `y = 801.7` inside a body ending at
    `y = 770.0`, on the shipped window size, with a mark already made. Every
    unit test passed. `MODES_AND_PANELS.md` already records the rule this
    proves twice over: *layout and clipping defects have exactly one oracle,
    a rendered screenshot* — and the control it hid was the one that applies
    an irreversible edit.

Number 8 carries the sharpest lesson available here: the existing test
passed because it asserted the grid was *finer* than the ruler, which it
emphatically was. **A test that checks a relation rather than a magnitude
is satisfied by any absurdity in the right direction.**

How to actually do it:

```bash
cargo build --release -p pdfcer-gui
PDFCER_DIAG=1 ./target/release/pdfcer-gui.exe "D:\Dev\temp\pdfcer\SW41177.pdf"
```

Test documents that matter:

| file | why |
|---|---|
| `D:\Dev\pdfTests\ncored-benchmark-cad-drawing.pdf` | A3, 129,758 objects, ~1.2 s per raster. The performance case. |
| `D:\Dev\temp\pdfcer\SW41177.pdf` | 36 SolidWorks sheets. The multi-page and mixed-size case. |

---

## 3. Standing instructions from the operator

> ### ★★★ 0. Scope a request to the whole expected behaviour — 2026-08-18
>
> The instruction that reframes every other one on this list:
>
> > *"when I ask for something, my expectation is usually that everything
> > surrounding that request is also done to where it would match the behaviour
> > a user would expect. Otherwise I am left typing out every little missing
> > detail."*
>
> and, on a decision not to ask the engine for two capabilities because nobody
> had requested them:
>
> > *"not adding such things just because they weren't explicitly asked for i
> > think is how we end up with partially finished features."*
>
> **The failure it names is real and it is ours.** The pattern is: ship the core
> of a request, enumerate the deferrals honestly in the commit message and in
> `RESUME.md`, and treat the enumeration as sufficient. It is not — it relocates
> the work onto the operator, who then has to notice the gap, remember it, and
> ask again. In one day: *Insert from file* landed with no position choice, no
> page range and no page count; *New at a chosen size* with no remembered
> default; *annotation selection* with no move or resize. Each defensible alone;
> together, a GUI that does the first 70 % of everything.
>
> **What to do instead.** Before calling a feature done, ask *"what would a
> competent user reach for next, within this same gesture?"* — a position, a
> range, a count, a preview, a default that is remembered — and build it.
>
> **Deferring is still allowed. It must be a decision with a reason**, not a
> scope boundary drawn where the request's sentence ended. *"Blocked on an
> engine verb"* is a reason. *"They only literally asked for X"* is not.
>
> **★ And it changes how the request channel is used.** R151's *"a verb with no
> caller is drift"* applies to a **convenience query** duplicating something
> already reachable — it is why `markup_rects` was rightly not shipped. It does
> **not** apply to the missing members of one feature: those make the feature
> permanently partial, and the partiality is discovered by a user rather than by
> us. Ask for the cluster.


These were given explicitly and are still in force.

1. **Check `D:\Dev\FeatureRequests\pdfce_FeatureRequests\open\` periodically
   while waiting on anything from pdfcer.** Empty means nothing is owed. Read
   `INDEX.md` for the history; `archive/` is not read by default.
2. **Continuous scroll is an option, not a replacement.** Single page stays
   the default outside Read mode — *"the way I move around a page is great
   when working with drafting drawings"*. A change that makes single-page
   feel like a degraded continuous mode has failed regardless of the tests.
3. **Ignore the "nothing floats over the canvas" stance** when placing a
   transient bar. Superseded for Find; the bar floats, and the operator said
   to drop the argument.
4. **Make it work the way other programs do.** This retired the `Editing on`
   master toggle and it is the tie-breaker for interaction questions.

   **★ Sharpened 2026-08-14, and this is the most useful instruction in the
   file**: *"make your best educated guesses to match what a drawing program, acrobat,
   and SolidWorks do."*

   Three named reference applications, and they are named for reasons that
   cover the product between them: **Acrobat** is what pdfcer replaces,
   **a drawing program** is the vector editor whose docking and tool model this shell
   already benchmarks against (`MODES_AND_PANELS.md` Part 2), and
   **SolidWorks** is where the operator's drawings come from and therefore
   where their muscle memory lives.

   What it changes in practice: **do not ask the operator how an interaction
   should behave.** Look at what those three do, pick, and *record which one
   you followed and why*, so the guess is auditable rather than merely made.
   Where they disagree, say so and say which won — that disagreement is
   usually the interesting part of the decision.

   Worked example, from the day it was given: *how is zoom-to-selection
   reached?* SolidWorks and Acrobat both put it on the right-click menu;
   only a drawing program binds a key (bare `3`, in its `1`–`6` zoom family). Two of
   three said menu, so it went on `canvas.object` — and no chord was
   invented, because a drawing program's family is *unmodified digits* while this
   shell's manifest chords are `Ctrl`-modified by construction and its
   `Ctrl+1`/`2`/`3` are the mode selector. Transposing `3` onto `Ctrl+4`
   would have matched the letter of neither convention and the muscle memory
   of nobody. The whole argument is at the registration site in
   `shell::menus`.

   **A second worked example, and it sharpens the rule.** *How does a
   polyline or polygon end?* All three double-click, so that half was not a
   judgement call. The disagreement was the *other* way out: a drawing program and
   SolidWorks both close a shape by clicking the first vertex, and **Acrobat
   does not**. Acrobat won — two against one — because `/Polygon` closes back
   to `/Vertices[0]` by ISO 32000-1 §12.5.6.13, so pdfcer is in Acrobat's
   position, and a click-the-first-vertex rule would author a duplicate
   vertex and a zero-length closing segment. **The majority had never faced
   the surface.** SolidWorks' Escape-to-end was refused outright on a
   different ground: in this shell Escape means *abandon*, and committing on
   the key an operator presses to say "no" is the least recoverable reading
   available.

   So the rule has two halves, and the second is the one that keeps being
   load-bearing: **match what they do, but first ask which of them actually
   has the surface you are deciding about.** That test has now decided three
   cases — zoom-to-selection, the Edit text tool, and this one — and in two
   of the three it overturned the head-count.

   The instruction does **not** license guessing about *claims* — refunds,
   licensing, what the engine does, what a file format permits. Those are
   still verified. It licenses guessing about **behaviour**, where a
   defensible convention beats a blocked question.
5. **★ Read may produce a new document; it may not modify this one.**
   Operator instruction, 2026-08-14, given as a rule about OCR:

   > *"if in read mode ocr should still be available, but it will prompt to
   > save changes as save as instead of save."*

   Recorded in its **general** form, because that is the form that decides
   future cases rather than one. It explains the two exceptions Read already
   carries — **form filling** (2026-08-14) and now **OCR** — as exceptions
   rather than inconsistencies: neither changes the document the operator was
   handed. It also settles in advance every capability of the same shape that
   is still to come: flatten, redact-apply, PDF/A convert, page export.

   The line Read's gate actually draws is therefore **not** "no writes". It
   is *no writes to **this** file*, and the enforcement point is the **save**,
   not the operation. That is worth knowing before anyone tries to make the
   canvas gate cover it: `app::modes::capability` governs *gestures*, and OCR
   is not a gesture.

   **Two things about it that are true today and easy to get wrong:**

   - **It is currently vacuous.** There is exactly one save command,
     `file.save_copy`, and pdfcer never overwrites the original unless the
     operator picks it — so every mode already behaves this way. The rule
     becomes load-bearing **the day in-place `Save` lands**, which is
     precisely when someone will be least likely to remember it. That is why
     it is written here against a command that does not exist yet.
   - **OCR is still blocked, and not on anything in this repo.** The blocker
     is shipping a CC-BY-SA-4.0 model in an MIT repo, plus the engine's own
     note that recognition quality is unproven. Both are the operator's to
     settle. See `FEATURES.md`'s OCR section for the Find-offers-OCR trigger
     rule, which has one trap in it: *"the document is images"* is not
     *"this search had no matches."*

6. **Dispatch subagents freely; do not ask permission.** See the global
   `CLAUDE.md`. `D:\Dev\pdfcer` is READ-ONLY to this project.

---

## 4. How the parallel work was actually run

This is the part that is easy to get wrong. Up to six agents ran at once,
and the only thing that prevented collisions was an explicit **territory
partition given in each prompt**.

**The pattern that worked:**

- Give each agent a *write territory* as an explicit list of directories,
  and an explicit **do-not-touch** list naming the other agents' territory.
- **Forbid command registration** to every agent but one. `shell/` is a
  single-writer resource — `commands.rs`, the manifest and the generated
  RON must move together.
- Tell each agent to **report entry points** rather than wire them, and do
  the wiring yourself afterwards.
- Tell them **not to commit**. Take the commits yourself, after verifying.
- Expect the crate not to compile at times. Tell agents to report breakage
  outside their files and carry on rather than fixing it.

**What still went wrong, so you can watch for it:** an agent added an
`Action` variant to `app/actions.rs` outside its territory because the
crate would not compile without it (harmless, and correct); another ran
`cargo build` inside `D:\Dev\pdfcer`, which touched only its gitignored
`target/` but violated the read-only rule.

**Coordination beats racing.** When the Pages panel needed five lines in
`shell/` and another agent owned it, the right move was to message that
agent with the patch rather than edit around it.

---

## 5. Registering a command has six obligations

Every one has a test that fails loudly. This is the single most common way
to break the build.

1. The registry count in `shell/commands.rs`.
2. The group count in `shell/manifest/mod.rs`.
3. Removal from the `PLANNED` list if the command is named there.
4. Regenerate the RON:
   `cargo test -p pdfcer-gui --lib rewrite_built_in_ron -- --ignored`
5. A `KNOWN` entry for any new `enabled_when` condition name.
6. **★ A dispatch arm — or an argued entry in
   `shell::commands::reach::SCAFFOLDED`.** Added 2026-08-15, and it is the
   only one of the six that asks whether the command *does anything*.
   `file.save_copy` passed the other five for the whole life of the project
   while doing nothing: registered, drawn on the quick access toolbar, bound
   to `Ctrl+S`, printed in its own tooltip and in the shortcuts reference.
   `edit.undo`, `edit.redo` and every page verb shipped in v0.1.0 the same
   way.

   The check parses `app/dispatch.rs` with `syn` — a `match` is not a regular
   language, so it is not grepped — and it does not parse the guard arms at
   all: it extracts *which function* each guards on and then **calls the real
   one** against the real registry. A set-equality test welds the two halves,
   so a new guard fails by name and a deleted one stops vouching for its
   family. `include_str!` makes a moved dispatcher a compile error, so
   "scanned nothing" cannot pass as "found nothing".

   **The list has already gone down twice**, which is the outcome this
   obligation exists to produce rather than a register that only grows:
   `SCAFFOLDED` 38 → 33 and its `★ P3` subset 11 → 8, by wiring three
   controls that had five surfaces and no behaviour. A fourth,
   `view.show_points`, was investigated and **stayed** — with its reason
   upgraded from *"no recorded reason anywhere"* to a cited blocker, which
   is the other honest outcome and the more common one. Then **33 → 31**
   on 2026-08-15 when `edit.text` and `edit.add_text` got real dispatch
   arms; `★ P3` unchanged at 8.

Adding a **panel** has its own set — see `panels/mod.rs`, whose header
explains that three panels once shipped with a body, a rail entry and *no
control anyone could click*, passing every verification for their whole
shipped life.

---

## 6. Invariants that are not up for renegotiation

- **Actions, not mutations.** A widget is handed `&OpenDoc` and pushes an
  `Action`; everything is applied after the frame, in one place. This is a
  compile-time fact, not a convention.
- **One choke point for dispatch** (`app/dispatch.rs`). The arms *route*;
  they do not compute. The moment an arm works out *how* to do something,
  that rule exists in two places and only one gets fixed.
- **No placeholders.** A capability that is absent renders **nothing**,
  never a greyed control that explains itself badly. An unknown icon key
  draws a visible "missing" mark rather than a blank — because the label
  fallback is decided *upstream* of the painter.
- **Disclosure lives off-canvas** (Rule 4). The one-line test: *would a
  screenshot of the editing canvas differ from a screenshot of the same
  document saved and reopened?*
- **Every operator-visible string lives in `text/`**; every colour is a
  named role in `egui-shell/src/theme/`. Both have gates, and both gates
  have self-tests, because a grep that stops matching prints exactly what a
  clean run prints.
- **No `.rs` file over 1,500 lines.** `app/mod.rs` has been split twice
  under this rule, into `dispatch.rs` and `conditions.rs`, both at real
  seams. The old GUI reached 25,005 lines in one `main.rs`.
- **`egui-shell` knows nothing about PDF.** Enforced by
  `check-shell-purity.sh`. It reports; the application decides.

---

## 7. Build and package

```bash
cargo test --workspace
bash tools/gates/run-all.sh                 # 8 gates; exit 3 means SKIPPED, which is NOT a pass
python tools/package-portable.py --verify --note "what this milestone added"
```

`--verify` runs tests and gates **before** building, so a failure costs
nothing and leaves no folder. When it is not run, `BUILD-INFO.txt` says so
in those words.

**"Integrated with pdfcer as a single exe" needs no fold-in.** Rust links the
engine statically, so the release binary already carries it. Folding this
shell into `D:\Dev\pdfcer` today would ship a *regression*, because measure,
redaction, the settings dialog and text editing still live only in the old
shell.

> ### ⚠⚠ **CORRECTED 2026-09-10 — the block below is TRUE HISTORY and FALSE ABOUT THIS BUILD. Read this first.**
>
> Two of its load-bearing facts have changed, and both would send a reader
> down a dead end:
>
> 1. **It no longer fetches from GitHub.** `crates/pdfcer-gui/Cargo.toml:437`
>    reads `pdfcer-core = { git = "file:///D:/Dev/pdfcer", branch = "main", … }`
>    — the **local** tree, on a **branch**, not a `rev` on `origin`. So the
>    "unpushed commits are invisible" hazard in point 2 below is retired: local
>    `main` is exactly what this shell can see. The commits do not need pushing
>    to be reachable.
> 2. **A branch dependency still pins.** `Cargo.lock` records the resolved sha
>    and Cargo will not re-resolve it on its own, so the staleness hazard is
>    unchanged in kind even though its mechanism moved. On 2026-09-10 the pin
>    was `d4a4e3b` against a tip of `b1f4bbc`, **three commits behind**, and one
>    of the three was the standard-icon painting that had been rendering
>    appearance-less sticky notes and stamps as *nothing at all*.
>
> **The check that is actually correct today**, and it is two lines rather than
> one because a count alone does not say what was missed:
>
> ```bash
> grep -m1 'pdfcer?branch=main#' Cargo.lock            # what this build has
> cd /d/Dev/pdfcer && git log --oneline -1 main         # what the engine has
> cd /d/Dev/pdfcer && git log --oneline <pin>..main     # WHAT IS IN BETWEEN — read it
> ```
>
> Discharged by `cargo update -p pdfcer-core -p pdfcer-render -p pdfcer-print`
> and by nothing else.
>
> ★★★ **And the standing consequence, which outlives both mechanisms:** every
> sentence in this repository of the form *"the engine cannot do X"* is a claim
> about **a pin**, not about the engine, with a shelf life measured in hours.
> This project has now corrected that class of sentence seven times. Under
> **O165** the pin comparison is the **first act of a session**, not a thing
> done when a rendering complaint arrives — because the 2026-09-10 case had no
> complaint and could not have had one: the defect's symptom was clean paper.

### ★★ The engine is PINNED, and it goes stale silently — checked 2026-08-17

The sentence above used to say *"depends on `pdfcer-core` and `pdfcer-render`
**by path**"*. **That has been false since 2026-08-14** and the consequence
is not cosmetic:

```toml
pdfcer-core   = { git = "https://github.com/KenM76/pdfcer", rev = "718d1e9d4", … }
pdfcer-render = { git = "https://github.com/KenM76/pdfcer", rev = "718d1e9d4", … }
```

It fetches from **GitHub**, not from `D:\Dev\pdfcer`. So the local engine tree
can move arbitrarily far ahead and nothing here notices — no compile error, no
warning, no test. It measured **seven commits behind** on 2026-08-17, and one
of the seven was `1e7a0be`: images in `Separation`, `DeviceN`, `Lab`, `CalGray`
and `CalRGB` went from `UnsupportedColorSpace` — *dropped from the raster
entirely* — to decoding. Eighteen pictures on the operator's own file. It also
fixed `/Separation /None` painting white, which **erases the backdrop** on a
real page.

So on that date **the old shell rendered a file correctly and this one did
not**, purely because the old shell uses `.workspace = true` and builds the
local engine. That is the reverse of what anyone assumes and it is the exact
failure mode a pin creates.

**Three things follow, and the third is the one that will be forgotten:**

1. **The direction is engine → shells.** Nothing this project builds flows into
   `D:\Dev\pdfcer`, and compiling the old GUI there inherits nothing from here.
   The operator asked this directly on 2026-08-17 and the assumption was the
   other way round.
2. **`origin/main` is what this shell can see**, not local `main`. On
   2026-08-17 `origin/main` was `718d1e9` and local `main` was `f08effd`, so
   the seven commits were **unpushed** — bumping the pin was impossible until
   they were pushed, which is the operator's act and not this project's.
3. **Bumping is scheduled work, not remembered work.** It has no failing test
   behind it — the same structural weakness as the RON regeneration in §10,
   and worse, because the RON at least fails for whoever next touches the
   manifest. Check it whenever a rendering complaint arrives:

   ```bash
   cd /d/Dev/pdfcer && git rev-list --count 718d1e9d4..origin/main
   ```

   Non-zero means this shell is rendering with an older engine than the
   repository has, and **a rendering complaint should be checked against that
   before it is investigated as a shell defect.**

**Known environment quirk:** `--verify` may report the gates as skipped
because a spawned bash does not inherit `~/.cargo/bin`. If that happens,
run the tests and gates by hand, then package without `--verify` and state
the results in `--note`.

---

## 8. What is left, in the operator's likely order

| | |
|---|---|
| **Phase 5 — text editing** | **Started 2026-08-15 on the operator's explicit instruction, and partly landed.** Of D4's three problems: **D4b's two wrong cases are FIXED** — aligned tails are pinned and rotated text is no longer shifted along the wrong axis (`canvas::textedit::disposition`), proved by a `ui-verify` check that re-opens the saved copy in a second process and asserts the untouched line's `Tm` survived, with the old `EditOptions::default()` build planted twice to confirm the check fails against it. **Not done:** per-keystroke re-layout — measured at 102.77 ms on a SolidWorks sheet and blocked on the engine, which keeps `plan_edit` `pub(crate)` so there is no dry run; **D4a's cross-run edit**, which needs a multi-run request core does not have and now refuses in a sentence rather than by a dead keyboard; **D4c's three gates**, untouched. `edit.add_text` is wired and unit-tested but not driven, and has no font/size/colour surface. `DEFECTS.md` D4 carries the measurement table and the honest single-line limit. |
| **Phase 6 — markup** | **In progress, and larger than this row used to imply.** The new shell has *no markup placement at all*: all eight `markup.*` commands draw and fall through to `command-unimplemented`, `CanvasTool` has two variants, and there is no `canvas/markup.rs`. So it is *build the tool substrate, then ten kinds*, plus the Comments panel (which does not exist here either). **Three items needed engine changes; all three were filed and answered on 2026-08-14, accepted and scheduled, none started.** Revision clouds land as `MarkupSpec::Cloud` plus `Square { border_effect }` — and the *rectangular* cloud ships first, being the gesture people actually reach for. Note text lands as `/Contents` + `/T` + `/M` together, `/M` engine-stamped and `/T` optional with **no invented placeholder**. Opacity is `/CA` **alone** — writing `/ca` into the appearance stream would encode a pdfcer render bug into the file format; see **`DEFECTS.md` D9**, which is the more urgent half of that exchange and is about *viewing*, not authoring. Polyline, polygon, ink, underline, strikeout, squiggly, width and fill are engine-ready and blocked on nothing. |
| **Phase 7 — measure** | **Three tools place dimensions**: Linear (three clicks — what, to what, where), Two-line, and **Radius / diameter**. `measure_tool.rs` came across whole into `canvas/measure/{pick,scale,state}.rs`, the 12.M1 snap primitives into `canvas/snap.rs`, 45 tests carried, **no engine API had moved**. ★ **This row used to name three remaining decisions and two of them are taken.** *Radius/diameter had no natural end to its gesture and the only place to say "done" was an accept box decision 024 retired* — the operator's answer on 2026-08-14 was **two** endings that are not boxes, a double-click and `measure.finish`, through one commit path in `canvas/measure/circular.rs`; the Finish control is gated on a new `measure.finishable` condition so it is live only when there is a non-degenerate fit to commit. *The snap query is unwired* — it is wired. What is left is **Set scale**, which still has no dialog to ask the length in. Area and Count still need engine changes; Angular is core-complete with no tool. See `SALVAGE.md`'s Phase 7 entry for the three deliberate departures from the source and the axis collision it surfaced. |
| **Salvage remaining** | Redaction (its true-removal proof exists **only** in the old shell), and the settings dialog. |
| **S6 — deep zoom** | ⛔ Blocked on the reusable parsed handle, which pdfcer has scheduled as `Pass 75.0`. Do not build tiling: measured as a 9× regression. ★ **This row is about per-viewport REGION TILING, not about O186.** O186's two defects — a whole-sheet raster ordered above the pixmap ceiling, and a pasteboard so wide that a blank screen was a legal position — were both fixed on 2026-09-13 and are unrelated to this blocker. A reader who sees *deep zoom* and ⛔ in the same cell will otherwise conclude the zoom work is stalled. |

Smaller, unblocked, and recorded in `FEATURES.md`:

- ~~Panel toggle semantics~~ — **done 2026-08-14.** An open panel's control
  closes it; `file.properties` and `markup.comments` deliberately do **not**
  toggle, because they answer *"tell me about this thing"* rather than *"is
  this panel open?"*. See `app/panels.rs`.
- ~~The **edit-disclosure surface**~~ — **done 2026-08-14**, and the two
  things that were waiting on it are settled: the zoom decline is built
  (`app/status/decline.rs`, same surface, *different* store), and the
  guide-count refusal can now follow the same pattern.
- ~~**A text tool for Edit**~~ — **done 2026-08-14.** `CanvasTool::Text`,
  armed by `view.tool_text` beside the hand tool in View ▸ Navigate. It
  closed **two** things: Edit could not sweep text, and the three
  text-markup controls were drawn on the Markup tab in Edit and could never
  enable — a live P3 tension, now observed closed by `ui-verify`'s
  `text_tool_selects_and_marks_in_edit`.

  ★ **The reference applications disagreed, and how that was resolved is the
  reusable part.** Acrobat and SolidWorks resolve text-versus-object
  *contextually inside one tool*; only **a drawing program** uses a separate Text
  tool. A drawing program won and **not by head-count**: an object marquee over
  vector content is a surface Acrobat does not have at all, so its
  contextual answer was not an answer to this conflict. The deciding
  argument was concrete rather than taxonomic — a contextual press would
  make a marquee over a region containing text unpredictable, and that is
  the commonest gesture in Edit. **When the three references disagree, ask
  which of them actually has the surface in question**; a majority that has
  never faced the problem is not a majority.

  One consequence worth knowing before touching the gesture layer: the new
  rung sits **above** the `caps.edit_content` branch, so text-versus-content
  exclusivity moved from *construction* to *precedence*. An object selection
  and a text selection can now both be non-empty, which is why
  `canvas::keys`' Escape ladder had to be re-argued rather than merely
  extended.

- ~~**Paper size, tray and printer Properties in the print dialog**~~ —
  **done 2026-08-18.** All three of this project's print filings were answered
  as one engine defect (`build_devmode` synthesised a zeroed `DEVMODE`, and
  tray, paper and orientation all resolve through it). The shell half is a
  combo, a button and a checkbox — plus one thing that is not a control:
  `plan` now reads `printer_caps_for(printer, config, paper)`, without which a
  job asking for A3 on a Letter-default device is *planned* for Letter and
  *printed* on A3, with no clip reported. Two disclosures the operator could
  not otherwise learn: a chosen paper is a **request** two measured drivers
  were found silently ignoring, and a job whose driver would not report its
  settings prints with media type, quality and finishing **fallen back**.

  ★ **The tray control is drawn in all three capability states**, which
  inverts R83's usual direction. `pdfcer-print` declined our `bool` proposal
  with a measurement: `DC_BINS` on Microsoft Print to PDF returns nothing
  while that same device's `dmDefaultSource` is already `DMBIN_FORMSOURCE`.
  R83 forbids offering what the hardware *cannot* honour; it does not forbid
  offering what the driver merely declined to advertise.

- ~~**New at a chosen page size**~~ — **done 2026-08-18.**
  `file.new_from_template`, beside `file.new` in File ▸ File, `Ctrl+Alt+N`:
  A0–A6, Letter, Legal, Tabloid, Executive, ANSI A–E, both orientations, plus
  a custom size in millimetres. `NO_SURFACE.md` had listed this as an unbuilt
  GUI surface and it was an **engine** gap — `app::blank` §3a refused the
  ten-assets implementation because it could not answer a custom size at any
  count, and filed instead. `set_media_box` shipped the next day and the
  answer is one asset.

  ★ **The document is serialized and re-parsed** rather than handed over as
  the `EditSession` that resized it. Otherwise a brand-new A1 sheet arrives
  already modified, with `Ctrl+Z` waiting to take it back to A4. A new
  document is not an edited document.

- Scoped reset chooser.
- `ui-verify`'s `find_opens_and_finds` **has never passed here**: synthetic
  keyboard input does not reach the target window from the session that
  wrote it. It reports SKIP rather than blaming Find, on purpose.

  **★ A lead was raised against this on 2026-08-14 and then failed to
  reproduce. Recorded because the next reader will otherwise have it
  again.**

  The canvas form-filling work reported driving typing, Enter *and*
  Escape into the real binary successfully, and attributed it to
  `SetForegroundWindow` on the target PID plus verifying the foreground
  actually changed. That would have made this SKIP a two-line gap in
  `ui-verify` rather than an environment limit, and would have recovered
  every keyboard-blocked check — including the Escape rules for markup
  and for a focused form field, both currently asserted by test alone.

  **I tried to reproduce it directly and could not.** With the foreground
  PID confirmed equal to the target's, `keybd_event` for `Ctrl+2` produced
  no `chord-command` line and no mode change. A **mouse** click sent by
  the same mechanism moments later landed and traced
  `canvas-selection via=click`, so the window was live, the process was
  reading input, and the pointer half of the same API worked — **only the
  keystrokes went nowhere.** Sending a click *first*, on the theory that a
  real click confers something `SetForegroundWindow` does not, changed
  nothing.

  `ui-verify` already does the raise and already checks `is_foreground`
  before typing; its own SKIP text says the window reported itself
  foreground. So the missing ingredient, if there is one, is **not**
  foreground rights and **not** a prior click. Two candidates remain
  untested: the harness's 48-frame wait may be too short, and the
  successful report may have used a different injection API
  (`SendInput` rather than `keybd_event`). Worth an hour if keyboard
  coverage ever becomes the blocker; **not** worth treating as solved.

---

## 9. Two open questions worth putting to the operator

1. ~~**Should Read mode fill forms?**~~ **Answered by the operator on
   2026-08-14: yes.** Acrobat Reader fills forms in its default view and
   replacing it is the stated goal. It cost the taxonomy amendment plus a
   tab move — `edit.form_fill` became `view.panel_forms` on View ▸ Panels,
   because Read is shown File and View alone and a command lives on exactly
   one tab. Edit ▸ Forms kept create, manage and flatten: **filling is not
   authoring** is the line that move draws.

   Canvas filling then arrived the same day with **no mode gate at all**,
   which means Read fills forms on the page as well as in the panel. That
   is the same answer reached twice by different routes, so it stands — but
   note it was reached the second time *by omission* rather than by
   argument, and if anyone ever wants a mode to be genuinely read-only,
   `canvas::forms` is the second place that would have to learn about it.

   **★ The operator asked for exactly that on 2026-08-14** — *"in read mode
   the document shouldn't allow editing"* — and the answer to the sentence
   above turned out to be **no, `canvas::forms` stays out.** Filling is not
   authoring; it is the primary reason most form documents exist, and
   Acrobat Reader fills forms in its default view. What the gate covers is
   the canvas *gestures* (`app::modes::capability`, `app::gating`), derived
   from the mode's **tab list** rather than from the id `"read"` — so the
   ribbon and the canvas cannot disagree about what a mode is. `forms.rs`
   was left untouched, deliberately, and its header's argument for that is
   now load-bearing rather than incidental.
2. **Per-mode memory of the page-display choice.** Deliberately not built:
   it is a second axis that collides with per-document, which is what was
   actually asked for.

---

## 10. Things that will bite you

- ★★★ **2026-09-13 — a FIXED path under `%TEMP%` is a cross-PROCESS race
  that is invisible inside any single run, and it presents as a regression in
  whichever test lost.**

  Eleven test fixtures built a scratch path from a constant name. Inside one
  `cargo test` that is safe: each name has exactly one user, and the per-caller
  tagging two of them already carried is enough to separate THREADS. It does
  nothing about two `cargo test` **processes**, because both have the same set
  of callers and therefore ask for the same filenames. Two runs overlapping is
  ordinary — a backgrounded sweep plus a foreground run, a watcher, or a second
  suite started because the first looked stuck.

  ⚠ **The symptom is what makes this expensive.** It is not *"two tests
  collided"*. It is one unrelated assertion going red several lines downstream
  of the real event, in whichever process lost the race, and passing on re-run.
  That reads first as a regression in the feature that test covers and then as
  a flake, and neither reading points at shared state. ★★★ The control run
  proved the shape: rebuilding the **pre-fix** source and running its binary
  twice at once named **two different victims** than the failure that opened the
  investigation. *The casualty is whichever test lost the race*, so the same
  defect reports a different feature broken every time.

  ★★★ **And two of the eleven carried a confident note saying the hazard was
  handled** — *"tagged per caller, because `cargo test` runs these in
  parallel"*. True, and half. ⇒ **A note that names a hazard and fixes half of
  it is worse than no note**: the next reader sees the hazard named, sees a
  mechanism beside it, and stops looking. `canvas/guides.rs` had carried the
  correct pattern (`std::process::id()` in the directory name) since it was
  written, so the convention existed in this tree and simply was not uniform —
  the textbook condition for a rule that lives only in prose.

  Fixed and gated in `7b48dd0`. `tools/gates/check-test-temp-paths.py` is the
  instrument. Its rule has **no taxonomy in it**: `std::process::id()` in the
  path, or `// temp-path-exempt: <reason>`. Four helpers that were already safe
  on a nanosecond stamp took the pid anyway, because a rule reading *"a
  process-unique component, and here is how the gate recognises one"* contains a
  classification, and a classification is where the next exception goes.

  ⚠ **Its evidence window is derived from the code, not counted.** It starts at
  the statement holding `env::temp_dir()` and, where that statement binds a
  name, follows the `.push`/`.join`/`.set_extension` chain still building the
  same path. A fixed N-line window would let a compliant neighbour vouch for a
  bare site — precisely how `check-gate-input-scope`'s first draft reported zero
  of three planted violations while printing PASS.

- ★★★ **2026-09-13 — `build.rs` has no `rerun-if-changed` on `.git/HEAD`, so
  the rebuild between the release commit and the packaging is a no-op and ships
  the PRE-COMMIT stamp.**

  The declared triggers are `src`, `Cargo.toml`, `../../Cargo.lock`, the two
  Windows asset files, and `rerun-if-env-changed=PDFCER_BUILD_STAMP`. A commit
  touches none of them. So `cargo build --release` after the commit finishes in
  about a second, changes nothing, and the binary that gets packaged still
  carries the dirty, pre-commit build stamp — while
  `the_title_bar_carries_the_build_time` and `about_reports_the_build` go on
  passing. ★ That is not a hole in those checks; the first one says so itself,
  in its own words: *"What a passing run does NOT prove: that the stamp matches
  when the binary was actually compiled. Nothing observable from outside can
  establish that, and `build.rs` owns it."* They assert the **shape** reaches
  the operator. Currency is the build system's job, and the build system was
  not asked.

  `touch crates/pdfcer-gui/build.rs` between the commit and the rebuild forces
  it. This cost a rebuild-and-re-drive cycle on the way out of
  `v0.5.0-dev.20260913.4`. ⇒ It is the shape worth remembering, not the fix: a
  build system's staleness model is a **list someone wrote**, and anything not
  on that list is invisible to it no matter how obviously it changed the output.

- ★★ **2026-09-14 — `BUILD-INFO.txt`'s "THE ENGINE HAS MOVED ON: N COMMIT(S)"
  banner is a property of ONE ZIP, never of a OneDrive slot, and a warning
  about it carried forward one release becomes a false claim about a file
  anyone can open.**

  `RESUME.md` carried a paragraph warning that `pdfcer-gui1`'s `BUILD-INFO.txt`
  opened with that banner, with a correct explanation of why it was harmless.
  It was true of the package that was in slot 1 on 2026-09-13. The next release
  rotated a new package into that slot, `grep -i 'MOVED ON'` over both slots
  found nothing, and the paragraph was left describing a file that no longer
  existed.

  ⇒ **The shape, which outlives the banner:** the number is computed at
  PACKAGE time by comparing the pin against the engine's tip, and then it is
  frozen into a text file. The slot is a **destination**, and a destination has
  no properties — everything true of it is true of whatever was last copied
  there. Any sentence of the form *"slot N says X"* has the shelf life of one
  publish, so it is re-read rather than re-quoted, and it is the *two* slots'
  `BUILD-INFO.txt` files that are the instrument:

  ```bash
  for s in 1 2; do head -9 "/c/Users/Ken/OneDrive/pdfcer-gui$s/BUILD-INFO.txt"; done
  ```

  This is the same family as the pin sentences under §7 — a claim that reads as
  a standing property and is really a dated observation about one artifact —
  and it is why the rotation is never steered by hand: `--slot` exists to
  RETRACT a bad build, and passing it to steer a normal publish is how both
  slots end up holding the same program with no fallback behind them.


- ★★★ **2026-09-13 — a change to LAYOUT SLACK changes where a document
  OPENS, not only where it can be dragged, and the whole suite will stay
  green while it does.**

  `O186` had two halves. The first was arithmetic: `PASTEBOARD_FRACTION` was
  `1.0`, so the blank room the canvas keeps around the sheet was **exactly one
  viewport**, which makes the ends of the allowed travel the position where
  sheet and screen overlap at **no point at all**, at every zoom. The blank
  screen the operator reported was not an escape from the confinement; it was
  an *allowed* position inside it. `geometry::pasteboard` now subtracts
  `sheet_sliver(viewport) = MIN_SHEET_ON_SCREEN.min(viewport / 2.0)`, so the
  far end always keeps 32 pt of sheet on screen.

  ⚠ **Narrowing it by that sliver broke where documents open.** The chain,
  in order, because every link is ordinary and the result is not:

  1. frame 0 of a multi-page file now draws a **sliver** where it drew nothing
  2. so `canvas::present` no longer early-returns on `reason=nothing-visible`
  3. so `zoom::remember_frame` runs
  4. so on frame 1 `zoom::last_frame` is `Some`
  5. so `fit::placement`'s resize arm — which outranks the open-seed arm —
     no longer declines, and preserves the “centre” of a frame nothing had
     placed: egui's own default `(0, 0)`, the top-left corner of a pasteboard
     one viewport above and left of the page
  6. `geometry::strip_offset`'s lower clamp turns that into a request for
     `(0.0, 0.0)`
  7. the open-seed arm is a **one-shot keyed on a single frame index**, so it
     never fires at all, and nothing ever places the document again

  Symptom: a freshly opened file sat with its page off the bottom-right corner
  of the canvas, permanently, until the operator scrolled. ⚠ **Every unit
  test and all 43 gates were green while it did that**, because the defect
  lives in the interaction of two subsystems on one frame and nothing that
  calls either function in isolation can reach it.

  ★★ **The arm that broke it was commented as impossible.** It began
  `let before = before?;` under a comment claiming *“the very first frame of a
  document declines by construction”*. That was true about the **intent** and
  was never a guard: the code tested *is there a previous frame*, and leaned on
  that being `None` only because those frames happened to draw nothing. ⇒
  **A guard that works because some other condition happens to be false is a
  coincidence with a comment on it.** The predicate is now written out —
  `doc.canvas_frames <= crate::canvas::offset::SEED_FRAME` — with `SEED_FRAME`
  a named constant read by the arm that FIRES and the arm that DECLINES, so
  they cannot drift. The “no previous frame” decline is kept separate
  beneath it, because it is also true on the first frame after a tab switch,
  where the placement fact is not.

  ★★★ **What made it findable in twenty minutes instead of a day.** Three
  separate arms of `canvas::offset::decide` can emit exactly `(0.0, 0.0)`, so
  the trace's `want=` field could not identify its producer and three plausible
  hypotheses were indistinguishable — two of them were investigated and killed
  by source reading before anything was measured, and the culprit was a fourth
  arm nobody had suspected. `decide` now returns a
  `Decision { offset, source: &'static str }` and `canvas::trace::placed`
  prints `src=` on the `canvas-place` line, published **before**
  `doc.canvas_frames` is incremented so the index on the line is the one the
  chain decided on. One launch after that existed named the arm.
  ⇒ **When more than one producer can emit a value, the value is an
  OUTCOME, not a measurement, and it will support whichever theory the reader
  brought with them.** The tell that you are already inside this defect: the
  number in the trace is correct and the behaviour is wrong.

  ★ Three sibling resize tests broke on the new guard because they ran at
  `canvas_frames == 0`. The repair is a `settled(&mut doc)` call **in each
  test**, deliberately not folded into the shared `place_at` helper — folding
  it in would make the un-seeded world unreachable, and the new test exists
  precisely to cover that world. The new guard was falsified with `if false`
  before it was trusted (red, `left: Some(Page([-1.0, 0.0])) right: None`).

  ⇒ **The operational rule: smoke-launch off-screen after any geometry
  change.** Ninety seconds, `PDFCER_DIAG_VIEWPORT`, no focus stolen. It beat
  the unit suite and the gate suite to this one, and the only oracle a
  placement defect has ever had is what the program actually drew. Written up
  at `D:/dev/rag/egui/a_guard_that_leans_on_another_conditions_accident_fails_when_the_accident_ends.md`
  and `D:/dev/rag/egui/several_arms_of_a_ranked_chain_produce_the_same_value_so_the_trace_must_carry_the_SOURCE.md`.

- **★★★ 2026-09-12 — the commit that falsifies a measured sentence is very
  often the commit that MOVES the constant the sentence is about, and it will
  update the test instead of the prose.**

  `crates/pdfcer-gui/src/app/prefs/mod.rs:168-190` documents
  `MAX_MAX_ZOOM_PERCENT`. The constant is `1e12` — a trillion percent. Four
  sentences of its doc comment describe `1e11`:

  > *"The highest a maximum-zoom setting may be — **a hundred billion percent**,
  > which is the deepest zoom the page has been confirmed to actually DRAW at."*
  > … *"The operator named a trillion, and a trillion very nearly works. What it
  > does not do is put a page on screen … Measured by driving: drawn at 8.6×10^9×
  > (859 billion percent), not drawn at 1×10^10×."* … *"So this is set **an order
  > of magnitude inside** the confirmed-working range rather than at the edge of
  > it."* … *"Removing this needs the strip to stop being built in `page × zoom`
  > space at deep zoom."*

  **All four were falsified by `390fcc40` (2026-08-22), which is the commit that
  raised the constant from `1e11` to `1e12`.** That commit removed the strip-extent
  ceiling the last sentence asks for, measured *"a page DRAWN at 10^12 % … with no
  failed rasters"* on the operator's own file, and deleted the clamp. It renamed
  and rewrote the unit test in the same diff —
  `asking_for_a_trillion_percent_gets_the_deepest_that_actually_draws` became
  `a_trillion_percent_is_accepted_and_the_page_actually_draws_there` — and never
  touched the doc comment eleven lines above the constant it changed.

  ★★ **Why this particular staleness is worse than ordinary drift: the wrong
  prose is the most authoritative-looking text in the module.** It carries a
  driven measurement to two significant figures, a named file format, a unit
  conversion, and a paragraph on *what would have to change for the limit to
  move*. Everything that makes a comment trustworthy is present. A session asking
  *"how deep can this canvas actually go?"* reads it, gets a hundred billion, and
  gets a flat statement that a trillion shows a blank page — the exact opposite
  of what was measured, in the voice of the measurement.

  ★ **And it was nearly dismissed for the right-sounding reason.** It was found
  while auditing the public `README.md` claim *"Up to a trillion percent, and the
  detail is genuinely there"*, on the assumption that product copy overstates and
  source comments are conservative. **The product copy was correct and the source
  comment was wrong.** That direction is rarer and therefore less looked for; the
  audit habit from the landing-page pass — *cite the row for every member* — is
  what turned it up, and it works in both directions.

  ⇒ **Two rules.** (1) When a numeric constant changes, its doc comment is part
  of the change; a test assertion and a doc comment are two records of one claim,
  and only one of them can go red. (2) A doc comment that states a **magnitude**
  for the constant it documents is machine-checkable: a gate can require that a
  `pub const NAME: f32 = <literal>;` whose comment contains a numeric literal or a
  magnitude word (*thousand, million, billion, trillion*) agree with the literal.
  Filed as `R7` in this session's repair list; the grep says the claim appears at
  exactly these two lines and nowhere else in the repository.

- **★★★ 2026-09-12, second sweep of the day — a SKIP count is not a measure of
  bad luck. Sixteen of the first hundred skipped; FOURTEEN had one cause, and one
  of the other two is a check that CANNOT RUN on a default install.**

  The Tranche-A harness repairs worked: the first hundred checks of the evening
  sweep produced **84 PASS, 16 SKIP and zero FAIL**, against the morning sweep's
  `162 / 11 / 40` over 213. Every verdict changed for the better. What did not
  improve is the thing the morning sweep already said — *a shared harness
  parameter is N checks' unwritten precondition* — because nothing was done
  about it yet.

  **Fourteen of the sixteen trace to one line in `sweep-full.sh`**: the
  `--pdf fixtures/a1-titleblock.pdf` it passes to every check. A single-page CAD
  title block has no optional content, no AcroForm, no transparency, one page
  tile, one `/Rotate` already set, a crop box ending at 2383.94, and six embedded
  fonts that are all identity-encoded or Type 3. Each of those facts silently
  disqualifies a different check. ★ The repair is **one change made fourteen
  times** — a per-check `const FIXTURE: &str` and
  `workspace_root().join(FIXTURE)`, which about thirty checks in the suite
  already do. Prefer it over adding rows to the ALONE table: the table puts the
  knowledge in a shell script, far from the check that depends on it, where the
  next reader of the check cannot see it.

  ⚠ And note the trap one of them fell into: `a_drawing_dropped_on_the_thumbnails_becomes_pages`
  **already pins its second document** (`fixtures/four-pages.pdf`, held back 20 s)
  and still takes the shared first one. **Pinning one input and inheriting the
  other is worse than inheriting both**, because the check then reads as though
  its inputs were under its own control.

  ★★★ **The other kind, and it is the serious one:
  `print_clip_claim_follows_the_preview` skipped with a message that concedes the
  skip is NORMAL.** Verbatim: *"the sheet on screen reports `overhang=fits`, so
  the correction this check exists to verify was never exercised. **That is the
  expected result on most machines**: the scale mode defaults to Fit, which does
  not clip."* Everything in that sentence is honest — it measured, it printed
  `clipped=Some(0) claim=none:0 overhang=fits`, it named the mechanism. And it
  means the check has almost certainly **never run its assertion on any sweep
  since it was written**, because the condition it needs is one the operator
  would have to change a setting to produce.

  ⇒ **Triage a SKIP by asking what would have to be true for the assertion to
  run, and whether the check is in a position to MAKE it true.**

  | the SKIP says | verdict |
  |---|---|
  | "the document lacks the feature" | fixture defect — repair the input |
  | "the default setting does not produce the condition" | **the check is inert** — it must drive the setting itself, not wait for it |
  | "expected on most machines", "usually", "on a typical setup" | any hedge about the *environment* is the check announcing it was written to be skipped |

  This is the mirror of the recorded *unevidenced excuse* defect. There, an
  absence was explained without being measured, so nobody investigated. Here the
  absence **was** measured, the explanation is **true**, and still nobody
  investigates — because a precise SKIP reads as diligence. A clean
  `passed=N failed=0` line is exactly the invitation to skip the work of reading
  sixteen messages one at a time.

  ★ Two more of the sixteen are not harness defects at all and must not be
  "repaired": `a_save_that_would_produce_blank_pages_is_refused` is reporting a
  **fixed engine** and should be deleted (the guard stays), and
  `removing_embedded_fonts_reaches_the_document` is reporting a **correct
  refusal**. Counting either as a harness defect inflates the repair list with
  work that makes the suite worse.

  ⚠ A second check — `the_print_window_opens_on_the_settings_you_last_used` —
  skipped because *"the click on `ribbon.tab.file` produced no
  `ribbon-tab-activated tab=file` line"*.

  ★★★ **CORRECTED AND FIXED 2026-09-13. This paragraph used to end "that
  File-tab route has been on the housekeeping list since an earlier sweep as a
  curiosity; two checks blocked by it makes it a suite-wide blocker" — and all
  three clauses were wrong.** `ribbon/tabs.rs` emits `ribbon-tab-activated` for
  **every** tab unconditionally, so there is no File-tab route to be broken. The
  cause was sixty lines above the click, inside the check: its control launch
  deleted `userdata/preferences.txt` to reach the shipped print defaults, and that
  is the file carrying `ask_default_app = false`. An absent key takes its
  compiled-in default, that one's is `true`, so the O173 *"Open PDFs with
  pdfcer"* offer opened as a real OS window and took the press — the trace said
  `dialog-owned — owned=true` and `dialog-focus — focused=Some(true)` forty lines
  ahead of it. `sandbox::reset_prefs` instead of `std::fs::remove_file`, and the
  check **PASSES**: all twelve remembered print settings come back into the dialog
  and the job is planned with them, which is a capability this suite had never
  once observed.

  ⚠ **And "on the housekeeping list since an earlier sweep" cited a record
  that has never existed.** `git log -S "File-tab route" --all` names exactly one
  commit, and it introduced all five mentions of the phrase in the same change.
  The clause was what promoted a single sighting to a suite-wide blocker, so an
  unverifiable appeal to the register's own history set the next session's
  priorities. ⇒ A row that cites its own prior existence is making a checkable
  claim; check it.

- **★★★ 2026-09-12 — a human-readable landing page was written from the
  program, audited against `FEATURES.md` bullet by bullet, and FIFTEEN of its
  claims came back wrong. None of them was a lie anybody told on purpose.**

  Ken asked for the repository front page to be rewritten for ordinary readers
  — *"sell people on the features and be concise about each one."* The draft
  was written by someone who had spent three weeks inside this program. An
  adversarial pass then walked **every bullet** against `FEATURES.md` and a grep
  of the source. Result: **2 claims outright false, 13 partly false**, against
  about twenty that were correct and cited.

  The two false ones are the instructive pair, because both were *inferred from
  the shape of a feature that really does exist*:

  * *"Edit text in place and let it reflow."* Text editing in place is real.
    **Reflow is a separate command the operator invokes**, live re-layout while
    typing is blocked on the engine, and `FEATURES.md:787` says in terms that it
    *"will not become automatic."* The sentence joined two true facts with a
    connective that made a third, false one.
  * *"You never wait for detail after moving."* The held-picture work is real and
    measured. But `render/strategy.rs`'s own **"what it does NOT fix"** section
    says a pan of more than a quarter of the window inside one raster's ~1.6 s
    still arrives beyond the held picture and still shows the backdrop at its
    leading edge. The module under the claim contained the refutation of the
    claim.

  ★★ **The thirteen partial ones are all the same shape: a FAMILY.** Every
  single one was a sentence naming three or more members where one member was
  absent — and the absent member is invisible, because the sentence reads as one
  claim:

  | the copy said | the member that does not exist |
  |---|---|
  | "Export to **PDF**, DXF, PNG, JPEG, SVG, EMF, plain text or form data" | there is no export-to-PDF command at all; PDF out is Save a copy |
  | "position, size, colour, **line weight**" | object line weight is a **read-only fact row**; the only object-paint write is fill/stroke colour |
  | "text fields, checkboxes, radio buttons, dropdowns, **buttons**" | a push button can be placed and authors no `/A` action, so it can never do anything |
  | "Panels dock, undock, **tear off** and remember…" | there is no drag-to-tear; floating a panel is a *command*, and it has never been driven |
  | "a live preview that can **pop out into its own window**" | `dialogs/print/popout.rs` has never rendered a window |
  | "Copy and paste **any** markup" | `/Widget`, `/Popup` and `/Redact` are refused by name |
  | "the scale is **read out of the document** where the document states one" | the only scale ever read is pdfcer's own `/PieceInfo` sidecar — there is no `/Measure` or `/Viewport` reader anywhere, so an ordinary PDF stating a scale by standard means is not read |
  | "signatures are read **and evaluated for trust**" | trust is opt-in and **off by default**; out of the box every signature reports `NotChecked` |
  | "pastes into Word, **a drawing program and LibreOffice** as shapes" | `imageexport.rs:89` records that LibreOffice 24.x has no route to a foreign SVG clipboard entry before 25.2, so it gets EMF; a drawing program is verified nowhere |

  ⇒ **The rule that falls out: a family is a list of claims wearing one
  sentence, and the partial members are structurally invisible to the author.**
  The writer checks the *claim*; the reader consumes the *members*. Writing
  "lengths, areas and angles" takes one verification in the author's head and
  makes three promises. This is the same failure as the recorded
  limitation-sentence defect, pointed the other way — and this direction is the
  dangerous one, because a reader acts on a capability claim and then reports a
  bug.

  ★ **The remaining category is honest and still needs saying: BUILT AND
  UNDRIVEN.** Four families — the image/text export formats, the comment-list
  filters, the sticky-note pop-up, the vector clipboard — are `⬜` in
  `FEATURES.md`: the code ships in the binary and no human or harness has driven
  it in a window. Those were **kept in the copy** and a paragraph was added to
  *"Status, honestly"* naming them, because withdrawing a shipped capability
  from the page is its own kind of inaccuracy. The tick discipline only protects
  anybody if the public page repeats it.

  ⇒ **Procedure for any future public-facing page:** write it, then run a
  separate adversarial pass whose single question is *"for each member of each
  list, cite the row"*. Do not let the author do that pass. The draft here was
  written by the engineer who built most of it, which is precisely why the
  families read as obviously true.

- **★★★ 2026-09-12 — the first full driven sweep in three weeks found ONE
  candidate defect in the program and THIRTY in the checks. Read that
  ratio before you read any single check's failure message.**

  `=== TALLY passed=162 failed=11 skipped=40` across 213 checks. The
  dispositions: **1** application defect, 30 harness defects, **21 of the
  30 traceable to one shared fixture or one shared aim point**, 5 checks
  that accused a named application module wrongly, and **4 checks whose
  own trace contained the line that refuted them** — usually forty lines
  above the assertion that failed.

  Four things came out of it that will change how the next sweep reads.

  **(a) A shared harness parameter is N checks' unwritten precondition,
  and when it stops suiting one of them the check does not say *my input
  is wrong* — it says something specific and plausible about the
  program.** `sweep-full.sh` passes every check
  `--pdf fixtures/a1-titleblock.pdf --doc-point 0,2000,320`. That file is
  one page, `/Rotate 0`, no AcroForm, no optional content, no
  transparency, no removable font — and every one of those is some
  check's silent requirement. Ten checks reported ten unrelated-sounding
  problems. They were one decision. ⇒ **A check pins its own fixture**,
  the way `off_page_census.rs` already does with a `const FIXTURE`,
  because that puts the knowledge of what a check needs *beside the
  check* rather than in a shell script nobody has reason to open. About
  thirty checks already do this; the rest are the repair list in §8.
  ★ And the shared `--doc-point` should be **derived from the crop box in
  the trace, not typed**: one check missed the page by **16 points out of
  2,384** because someone typed 2400 against a crop box ending at 2383.94.

  **(b) A shared fixture that disarms a check does not always make it go
  quiet. Sometimes it makes it lie.** Five checks named a real module in
  real prose a reader would believe — `OpenDoc::prefs` is a snapshot, the
  form classifier, `xobject::fanout` — about documents that had no form,
  no second page, no shared resource. A SKIP is at least honest about
  knowing nothing. **A wrong accusation costs the next reader an hour
  and this one cost exactly that.**

  **(c) ★★★ One measurement explains more of the sweep than any other:
  `a1-titleblock.pdf` carries 123 characters on a 2383.9 × 1683.8 pt
  sheet, and at the fit zoom the sweep drives at, the tallest text on it
  is 2.4 SCREEN PIXELS.** Sixteen checks reported sixteen different
  reasons for that one fact. The repair is a fixture or a zoom; it is
  not sixteen aim points. ⚠ Any future text-related failure on this
  fixture is this, until measured otherwise.

  **(d) A capability the shell gained can blind a check silently, and a
  SKIP is not red so nothing says so.** Ken asked on 2026-09-05 for no
  tab strip in the left dock while the rail is visible; the dock now
  suppresses the strip whenever a rail is drawn and can raise every panel
  in the stack — which, here, it always can. `dock.tab.*` has not been
  published since. Three bookmark checks called `raise_dock_tab`,
  **discarded its `false`**, and read whichever panel happened to be in
  front, for a week, with a green suite. ⇒ The rule, and it is on the
  helper rather than the callers: **a helper that can decline must not
  hand back a `no` a caller is free to ignore.** `raise_dock_tab` now has
  three routes — dock tab, already-raised (`dock.body.<id>`, probed
  *before* anything is pressed, because `view.panel_*` is a TOGGLE and
  pressing it on an open panel closes it), then the left rail. All three
  checks pass again and none of them changed.

  ⇒ **And the one application defect was real, two days old, and broke
  every canvas context menu for the operator** — see the next bullet.
  It survived 4,193 green unit tests and 41 green gates. That is the
  argument for R1 restated as a measurement rather than a slogan: **no
  driven check had ever activated a `menu.item.*` row.** Publishing a
  rect and being clickable are different claims, and this harness had
  only ever asserted the first.

- **★★★ 2026-09-12 — a popup's identity is its anchor `Response`'s id, so
  the code that chooses between two responses per frame must not be the
  code that attaches a popup.** This is the one application defect the
  sweep above found, and it is written here rather than only in the RAG
  because the shape recurs wherever a surface has two hit rectangles.

  Right-click an object on the canvas and the menu **vanished as the
  cursor moved toward it**. Introduced by `bfc8dea` on 2026-09-10, whose
  diff is literally `- &image_response,` ⇒ `+ acting_response,` — a
  feature that let a rubber-band start out in the pasteboard took the
  menu's anchor with it.

  The loop, and neither half is surprising alone:

  1. `Popup::default_response_id(r) == r.id.with("popup")`
     (`egui-0.35.0/src/containers/popup.rs:639`), so the popup's identity
     *is* the response it was attached to.
  2. `Response::contains_pointer` is **layer-aware** — egui's own words at
     `response.rs:323`: *"also checks that no other widget is covering
     this response rectangle."*
  3. ⇒ The open menu covers the page ⇒ the page stops containing the
     pointer ⇒ the per-frame surface choice flips to the pasteboard ⇒ the
     menu is re-shown under an id **nobody opened** ⇒ `keep_popup_open`
     no-ops on the stale id ⇒ `Memory::end_pass` drops the popup as
     abandoned.

  ⚠ **No close call, no event, no trace line, no panic.** And the frame
  after reads healthy, because with the menu gone the page contains the
  pointer again — so a reader scrolling the trace sees `surface=page`
  either side of the failure.

  ★ Why unit tests could not see it: the defect lives in the **identity
  of a `Response`**, and `egui::Response` cannot be constructed without a
  live `Context`. `canvas::pasteboard`'s module header had *already*
  argued for extracting the surface rule to a pure function of booleans
  *"so that it can be tested at all … a rule with this many cases that is
  only ever exercised by driving is a rule that silently loses a case."*
  The case it lost was the input nobody had thought to make a boolean.
  ⇒ **When a rule is extracted to booleans for testability, the next
  defect will be an input that was never made one.**

  The fix is a fifth boolean —
  `Popup::is_id_open(ctx, Popup::default_response_id(&image_response))` —
  placed as a **clause of the same rule** the drag clauses state, not as a
  special case at the call site: an open menu owned by a surface is an
  interaction in flight owned by that surface, exactly as a band started
  on the sheet and dragged off it is still the page's gesture. Falsified
  by removing the clause and rebuilding: **2 of the 5 new tests go red**,
  the other 3 being the calibration pair and the precedence rows. The
  trace now publishes `pagepopup=` beside `onpage=`, because the failing
  frame had said `onpage=false` and nothing distinguished a pointer
  genuinely out in the pasteboard from one standing on our own menu.

- **★★★ An engine capability can ship, be announced on the channel,
  and sit unreached for FIVE DAYS behind a test that is green the whole time.**

  2026-09-11, the automatic style ladder. `Pass 179.0` landed on 2026-08-30 and
  `notice_2026-09-06-automatic-bold-ladder.md` announced it. This shell kept
  calling the old verb until the afternoon of 2026-09-11.

  **What the ladder does**, four rungs, in order: (1) a real face already on the
  page that claims the style and passes coverage; (2) **the standard-14 sibling
  of the run's own family**, bound as a new `/Font` resource with nothing
  embedded; (3) a `--font-dir` donor; (4) synthesis — thicken the strokes —
  subject to `StylePolicy`.

  ★★★ **Rung 2 is the whole operator-visible story, and it fires on
  his commonest page.** A CAD title block carrying `Helvetica` and nothing else
  has **no bold resource on the page**. The shell's own question was *"is there
  a real bold face here?"*, which answered **no**, so `gate_synthesis` passed
  and the letters got thickened — while `Helvetica-Bold`, standard-14 and
  requiring no font file at all, was one binding away. In his terms: **Bold was
  faking it, and worst on the page he looks at most.**

  ★★ **The shell's workaround was a whole mechanism, and it had its own
  defect.** What the ladder replaced was: build a request pinned to `Refuse`,
  send it as a probe, read the refusal, learn a face name from the refusal's
  prose, then re-issue with `RealFaceAvailable`. That probe **overwrote the
  operator's own posture**, so *Settings ▸ Fonts ▸ never fake it* was being
  rewritten before the engine ever saw it — the setting was doing less than it
  said, and nothing said so. Deleting the workaround deleted the defect. Per
  decision 058 that is the shape to expect: **a workaround is a boundary defect,
  and its side effects are usually invisible from inside the workaround.**

  ★★★ **Why nothing caught it: the test asserted a property BOTH
  outcomes have.** `bold_applies_on_a_page_with_no_bold_face` — a name written
  specifically to describe the interesting case — asserted exactly one thing:
  that the edit epoch moved. **The faked weight moves the edit epoch too.** So
  the test was green on the outcome its own name was written to rule out, for
  five days, in a suite of four thousand.

  The repair is the generalisable part. **Name the observable the WRONG
  mechanism cannot produce.** Here it is the run's **`/Font` resource key
  changing**: rung 2 binds a new resource, and synthesis cannot — it thickens
  strokes on the same one. One field, and the two branches separate cleanly.
  Falsified by **putting the old call back** and watching it go red — not by
  breaking the input, which only proves the test can fail for some reason.

  ★ **The tell, for next time:** a test whose *name* contains a mechanism and
  whose *assert* contains a side effect. *"…uses a real bold face"* asserting
  *"something changed"*. *"…falls back to X"* asserting *"no error"*.
  *"…picks the nearest Y"* asserting *"a Y was picked"*.

  ★★ **Five requests came out of one consumption, and two of them gate
  FEATURES that were not written — read them before redesigning the
  disclosure.** All five are in the channel's `open/`, one topic per file:

  | what is missing | what it cost |
  |---|---|
  | `StyleLadder` has no `same_family` flag | The shell cannot say *"we used the bold sibling of your own font"* versus *"we substituted a different family"* without re-deriving `family_stem`, which **R74 forbids**. It names both `/BaseFont`s instead — correct, and worse prose. |
  | No read-only ladder preview | `preview_style_resolution` previews the **R90 gate**, not the ladder, and `preview_font_resources` walks 129,758 objects on the benchmark sheet, so it is not a hover instrument. The hover hints were narrowed to what the gate measures. |
  | `passed_over` is pre-formatted prose | **This one cost a feature, not a workaround.** The *"which faces were tried, and why each was rejected"* sentence was never written, because writing it would mean parsing strings the engine formatted. |
  | `FormatError::CoverageFailure(Refusal)` is unconstructable by a consumer | `Refusal` is `#[non_exhaustive]` with a private constructor, so E0639 — **we cannot fixture the arm we most need to defend.** |
  | `SynthesisRefusedByPosture`'s `Display` runs two words together | `"rung 1: page facesHelvetica-Bold"`. Trace-only here; `pdfcer-cli` surfaces it verbatim. And *"page faces X"* reads as *"X was used"* when it means *"X was tried and rejected"*. |

  ★ **Disclosure obeys rule 4 and that had to be argued for.** The rung is
  reported **off-canvas only** — a status-line sentence built from
  `StyleLadder`. Nothing is drawn onto the page, so a screenshot of the editing
  canvas and a screenshot of the same file saved and reopened are identical.
  `SynthesisRefusedByPosture` now reaches a **named** arm ahead of the wildcard,
  so *"never fake it"* reads to the operator as pdfcer **obeying his setting**
  rather than failing — which is the difference between a setting he trusts
  and one he turns back off.

  ⚠ **Shipped in `v0.5.0-dev.20260911.3` WIRED AND NOT DRIVEN**, with that
  caveat printed in his release notes, because the operator was at the machine.
  Unit and gate evidence only. **If bold misbehaves on a real page, start here.**


- **★★★ One sentence from the operator can describe TWO consequences produced
  by TWO functions — and a check that watches one of them reports green on a
  half-flipped switch.**

  2026-09-11, O175. The ask was *"in our view ribbon area we need an option to
  show the stuff that is off page or not"*, and the parenthesis that followed
  is the part that mattered: *"and when not showing the stuff that is off page
  there shouldn't be a gap between pages where the stuff is, so it just goes
  back to looking before we added the view things that are off the page
  feature."*

  Read quickly that is a restatement — *hide the off-sheet ink*. It is not.
  The shell reaches past the sheet for **three separate reasons**, only two of
  which this feature owns — and his one sentence names both of those:

  | layer | function | what it does | gated? |
  |---|---|---|---|
  | base pasteboard | `canvas::tier` | `viewport × PASTEBOARD_FRACTION`, the free-navigation slack | **no** — predates the feature |
  | the raster tier | `canvas::tier::decide` | widens the rendered bitmap to hold off-sheet ink (`halo`) | yes |
  | the overhang | `canvas::tier::overhang` | widens the **layout** so the canvas reaches past the sheet | yes |

  The first clause is `decide`. The parenthesis is `overhang`. Suppress only
  `decide` and the off-sheet square vanishes while the band of grey stands
  exactly where he said it must not be — and every test, gate and eyeball on
  the ink would call that shipped.

  ★ **So the two gate sites were put ADJACENT, in one file, deliberately**:
  `content = None` inside `decide`, and an early `return Vec2::ZERO` at the top
  of `overhang`. Adjacency is the cheap half of the defence; the expensive half
  is that `off_page_toggle` now reads **two oracles on every rung** — the
  `canvas-raster` tier *and* a new `canvas-pasteboard offpage=… overhang=x,y`
  line carrying the number the layout was actually given.

  ★★ **The early return is what makes an EXACT-ZERO assertion legitimate.**
  `overhang` returns before measuring rather than multiplying a measured box by
  zero, so there is no rounding to forgive and the check asserts `(0.0, 0.0)`
  with no tolerance. A tolerance here would have been a place for a one-pixel
  band to hide, and the whole complaint is about a band.

- **★★★ "Remembered per mode" is not observable in a one-launch check, and a
  single global flag passes the first four rungs of the obvious ladder.**

  The same request asked for defaults of Read = **off**, Review = **on**,
  Edit = **on**, all three changeable, each remembered **separately**. The
  rule lives in `app::prefs::offpage` and is three lines long; proving it is
  the work.

  `ui-verify` sandboxes **per check**, not per launch: `--isolate` hands each
  check a private exe copy and a private `userdata/`. That is what makes the
  proof possible — a **five-rung ladder inside ONE check** shares persisted
  state across launches, which is the only arrangement in which the word
  *remembered* means anything.

  | # | rung | launch | must be | and the EVENT is the assertion |
  |---|---|---|---|---|
  | 1 | `read-default` | Read | **off** | `off-page-seed` — the answer came from the store at document open |
  | 2 | `read-toggled-on` | Read, then toggle | **on** | `off-page-remembered` — raised through `dispatch_command`, the same choke point a click reaches |
  | 3 | `read-remembered` | Read | **still on** | `off-page-seed` — a preference that lasts until the program closes is not remembered |
  | 4 | `edit-toggled-off` | Edit, then toggle | **off**, having started **on** | `off-page-mode` first (Edit's default), then `off-page-remembered` |
  | 5 | `read-unaffected` | Read | **still on** | `off-page-mode` — Read is untouched by what rung 4 did in Edit |

  ★ **Which event carries the answer IS part of the assertion.** A rung that
  expects `off-page-seed` is asserting the answer came from the **store** at
  document open; one that expects `off-page-mode` is asserting it came from
  the **mode change**. A build that computed the right boolean by the wrong
  route fails on the event name, before the pixels are ever looked at.

  ★★ **Rung 5 is the whole point.** A single global boolean — the
  implementation anybody would write first — passes rungs 1 to 4 and fails
  only rung 5, which is why its `means` string opens *"★★★ THE ANSWER IS NOT
  PER MODE … one global flag wearing the name of three preferences."* Drop
  that rung and the check certifies a feature the operator did not ask for.

  ⚠ Rung 4 also carries a `before` clause — an earlier line in the **same**
  run that must hold — because it has two things to say: that Edit *starts*
  on, and that the toggle then turns it off. Those are two of the operator's
  sentences and collapsing them into one rung would have proved neither.

- **★★ Falsifying a check by driving an OLDER binary tests the harness, not the
  check.**

  First falsification attempt: run `off_page_toggle` against the pre-feature
  release. It returned **SKIP**, with *"the application emitted no
  `canvas-pasteboard` line"* — which is correct behaviour and completely
  worthless as evidence, because it exercises the missing-trace error path and
  never reaches `judge` at all. A binary that predates the instrument cannot be
  interrogated with it.

  Second attempt, which is the one that counts: **plant the defect in source**
  — `default_for_mode` rewritten to `let _ = mode; true`, i.e. the always-on
  build — rebuild, drive. Genuine **FAIL on rung 1**, naming Read. Restored
  from a kept copy (`offpage.rs.GOOD`), never through git.

  ⚠ A SKIP is not red. A check that has quietly stopped being able to fail
  looks exactly like a check that keeps passing — which is why the falsification
  has to end in the word FAIL, not in the absence of the word FAIL.

- **★★ A compile error from an engine bump is an invitation to read the reply.**

  The 2026-09-11 pin bump (`1eb1c7c` → `f3ca53d`, v0.52.0 → v0.53.0) produced
  exactly one `E0061`: `offpage_bands(scan)` had grown `tolerance: f64`.
  `0.0` compiles, passes every test, and **declines both halves of the engine's
  fix in silence**:

  - a border stroked **on** the page boundary overhangs by half its line width,
    so an exact band would cut content a scan with a fringe had just reported
    clean — one feature giving two answers to one question;
  - a full-bleed image reaching a hair past the edge **intersects** an exact
    band, so every such image is decoded, cleared by a sliver and re-encoded.
    The engine measured half a second becoming ten minutes on a forty-sheet
    drawing.

  The call site passes `offpage::DEFAULT_TOLERANCE_PT` and carries a comment
  saying why, and saying that it must track the tolerance the SCAN used, 84
  lines above it in the same file. **A new parameter with a keep-old-behaviour default is the
  compiler going quiet about a decision you have not made.**

- **★★ A measured state table can carry a WRONG COMMAND, and re-measuring
  faithfully reproduces the wrong answer forever.**

  `RESUME.md`'s state table said *driven checks: 212*, measured with
  `ui-verify --list | wc -l`. `--list` prints **two lines per check plus a
  header**, so that command answers **434**, and the true count is **213**
  (`grep -cE '^  [a-z0-9_]+$'`). The discipline this project built over eight
  count-drift corrections — *never quote, always re-measure* — defends
  against a stale number and is completely blind to a wrong instrument. The
  header warning about drift sat four lines above the drifting row.

  ⇒ The first time a command enters a measured table, check its **output
  shape** before its output: `head -6` before `wc -l`. Any `wc -l` over
  something with a header, a blank line, or a multi-line record is a claim
  about formatting, not about the subject.

- **⚠ Three pointer-driven off-page checks were EDITED and never DRIVEN, and
  that is the exact failure mode this harness exists to remove.**

  `an_object_off_the_page_survives_being_zoomed_in_on`,
  `a_band_dragged_into_the_margin_reaches_an_object_off_the_page` and
  `a_band_that_starts_in_the_margin_reaches_an_object_off_the_page` each had
  their `PDFCER_DIAG_INVOKE` string changed to open in **Edit**, because Read
  now correctly hides off-page content. The operator's instruction was *"go
  ahead and build without screen testing it"* — pointer checks need his
  desktop and he was at it — so the release shipped with the edits unrun.

  Both directions are wrong until they are driven: a mode-less run would now
  report a **defect that is a correctly-implemented setting**, and a mode-ful
  run that was never made reports **nothing at all**. `RESUME.md` carries this
  as item 1 of "Do next", in those words.

- **★★★ An API-drift gate hit is sometimes a FEATURE REPORT, not paperwork —
  and the cheap discharge destroys the report.**

  On 2026-09-10 `check-engine-api-drift` went red on one new public engine
  item: `pdfcer_render::Diagnostics::annotations_icon_painted`. The gate's
  contract is only *"this repository names it somewhere"*, so an exemption
  line discharges it in fifteen seconds, and the exemption would have been
  defensible on its face — the counter records a duty pdfcer **discharged**,
  not an inference it made, so R8b rule 4 asks nothing of it directly.

  ★★ **The question that was worth asking instead is what the counter is
  positioned relative to.** `annotations_icon_painted` is incremented inside
  the same arm that has just written `annotations_without_ap`, so the painted
  set is a **subset** of the appearance-less set on every page. The difference
  is therefore a number no surface in this shell could previously compute:
  *how many annotations on this page is the operator being shown nothing for?*

  ⇒ It became the tenth Render-notes finding the same afternoon, placed second
  in the table because the absence it reports is the only one that leaves
  **clean paper** — and clean paper is exactly what an unannotated drawing
  looks like, so it is the one absence he cannot discover by looking.

  ★ **The engine had already refused to fold the two numbers**, in its own doc
  comment: *"folding them together would make one of the two numbers a lie"* —
  the map is a fact about the FILE, the counter a fact about what the OPERATOR
  SAW. That refusal is what made the consumer-side subtraction the right shape
  rather than a workaround, and it is the recurring pattern: **when an engine
  deliberately hands out the parts instead of the sum, the sum belongs at the
  consumer with its argument written down.**

  ⚠ **And the one way the subtraction could lie was guarded before it shipped.**
  The census is taken under every annotation scope but the icon painter runs
  only in scope, so under a **narrowed** scope the subtraction would report
  *"not drawn"* about content the operator **withheld on request**. Those are
  opposite facts. The entry is dropped entirely when `annotations_out_of_scope`
  is non-zero rather than being reported smaller. Dormant today — the only
  scope this crate narrows is the print dialog's, which does not feed the bar —
  and pinned by test, because the day somebody adds a *View ▸ Display ▸
  Comments* toggle is the day this sentence starts accusing the file of
  something the operator did on purpose.

  ⇒ **The rule: before writing an exemption, spend five minutes on what the new
  item measures and what it is measured against.** The gate exists to notice
  the engine moving; an exemption is the one response that guarantees nobody
  ever asks why it moved.

- **★★★ When a blocker clears, the prose that DESCRIBED the blocker is the
  most dangerous thing in the tree — and no test on either side can see it.**

  On 2026-09-02 `EditSession::reorder_annotations` shipped hours after the
  request that asked for it. Wiring it up took a morning. Finding everything
  that had *asserted the gap* took longer, and three of the four places were
  found only by looking:

  | where | what it said | how long it had been true |
  |---|---|---|
  | the panel's explainer, on screen | *"This view reports the order; it does not change it."* | the view's whole life |
  | the module header | a **prohibition** — no drag handles, no `Sense::drag`, not even disabled ones — ending *"when the engine verb lands, the affordance arrives with it"* | 3 days |
  | a unit test | `no_string_in_this_view_offers_a_reorder`, **passing**, and it would have *forbidden the feature* | 3 days |
  | `FEATURES.md` | a ⛔ row: *"the operator asked for it; no verb can do it"* | 19 days |

  Plus a fifth in the **engine's** `docs/FEATURES.md`, saying the verb was
  *"Not reachable in `pdfcer-gui`"* — a statement about **our** surface in
  **their** document, which is the shape neither side re-checks.

  ★★ **Every one of them was correct when written.** That is what makes the
  class survive: nothing about a true-when-written sentence looks wrong, and no
  gate evaluates it. `check-ui-strings` proves a string is *in the catalog*, not
  that it is *true*. A green suite is silent on all five.

  ★★★ **The test is the worst of them, and note the inversion.**
  `no_string_in_this_view_offers_a_reorder` was a *correct* tripwire while the
  verb did not exist — it guarded against somebody shipping a disabled drag
  handle "ready for when it lands", the placeholder R9 forbids. The day the verb
  shipped it became a test that would fail the feature the operator had asked
  for, **while still passing**, because the strings had not changed yet. A
  tripwire aimed at an absence must be re-aimed when the absence ends; the right
  move is to replace it with what it was protecting all along, pointed the other
  way, and say so in its doc comment rather than delete it quietly.

  ⇒ **The procedure, when any blocker clears:** grep for the *feature's* words
  before writing a line of it — the verb, the noun, "read-only", "blocked",
  "cannot", "no verb", "when … lands". Check `FEATURES.md` on **both** sides,
  the module headers, the operator-visible strings, and any test whose name
  contains `no_`, `never_` or `not_`. Budget it as part of the work, not as
  tidying afterwards; the on-screen sentence is the one the operator reads, and
  it is usually the one nobody thinks to change.

  ★ The discoverability corollary, which arrived in the same hour: the sentence
  that *replaced* the false explainer is now the **entire** discoverability
  surface for a drag with no handle, no grip glyph and no button. Deleting the
  stale claim was necessary and not sufficient — a stale sentence removed and
  not replaced would have shipped an invisible feature.

- **★★ Registration is not implementation, and five surfaces will lie about
  it.** `file.save_copy` was registered, drawn on the **quick access
  toolbar**, bound to `Ctrl+S`, listed in the shortcuts reference, and
  printed "(Ctrl+S)" in its own tooltip — with **no dispatch arm**. Nothing
  this shell built could be written to disk, for the whole life of the
  project, and it was within an hour of being released that way.

  An audit afterwards found the same shape in **`edit.undo`/`edit.redo`**
  (QAT, three chords) and in **every page operation**, six of which the
  Pages context menu offers while `panels/pages/select.rs` maintains a
  multi-select model to feed them.

  The audit is one command and is worth running before any release:

  ```bash
  # every registered id, against the ids dispatch.rs actually names
  # (remember the guard arms: markup_for_command, measure_for_command,
  #  Panel::from_command_id, page_display_for_command, chrome_for_command)
  ```

  **A `command-unimplemented` trace is the only honest signal**, and nothing
  reads it. The durable fix is a test asserting that every registered command
  is reachable by *some* arm — literal or guard — with an explicit,
  argued allow-list for the ones deliberately scaffolded. Until that exists,
  audit by hand.
- **★ The conventional value can be the worst one, and only measurement
  tells you.** OCR shipped with `OCR_DPI = 300` — the number every scanning
  guide gives. Measured against `SW41177.pdf` using its own vector text as
  ground truth: 72 DPI → 34.8 %, 100 → 20.0 %, **150 → 44.7 %**, 200 → 27.5 %,
  **300 → 3.3 %**. The conventional answer was the worst of the five by an
  order of magnitude, because `ocrs` resizes every image to its model's fixed
  input — so **pixel count governs, not resolution**, and 300 DPI on an A1
  sheet throws away almost everything in the downscale. The constant is now
  `TARGET_PIXELS`, with the table in its doc comment. **Before trusting a
  parameter because it is standard, ask what the standard was measured on.**
- **★ The RON has now been found stale three times in one day**, by five
  separate changes that each missed it. See §5 obligation 4. Nothing about
  this is going to improve by asking people to remember; it wants either a
  non-`--ignored` test that regenerates and fails on a diff, or a pre-commit
  hook. Until then, run it after **every** manifest touch, and re-run it last
  when several sessions are landing at once.
- **★ A test fixture that is not themed like the running application hides
  spacing bugs.** The two-row ribbon's first cut padded rows by
  `rows×height + (rows−1)×spacing` — one gap short, because egui advances the
  cursor past *every* rect including the last. **Every test in the crate
  passed**, because `width_tests`' context installs a font but no theme, so
  egui's default `interact_size.y` (18 pt) sat 6 pt under the theme's
  `control_height` (24 pt) and the slack swallowed the error. It was visible
  only in the running binary's trace, as one group 68 pt tall beside another
  at 64. `height_tests::context()` now applies the theme, and
  `the_fixture_is_themed_like_the_running_application` guards it. **A layout
  fixture must be built like the thing it stands in for**, or its slack is
  the bug's hiding place.
- **★ A gate can be satisfied by a comment saying the thing is missing.**
  The shipped-assets gate's first self-test plant — declaring the OCR weights
  redistributed before writing their notice — **was not caught**, because
  `about.hbs`'s epilogue names that directory inside an HTML comment
  explaining it is deliberately absent, and a presence check found the string.
  Fixed by stripping comments before the check, and pinned by a sixth
  self-test case. The general form is worth carrying: **a check that greps for
  a string is a check on the file's *text*, not on its *output*** — render
  first, then assert.
- **★ Attribution is a shipped artefact, not a source-tree one.** Building
  the OCR prerequisite found **three third-party works this shell had been
  redistributing with no notice at all** — the Foxit CFF faces, the Adobe
  Core-14 AFM metrics and the Adobe Glyph List, all compiled into the binary
  by the engine crates. Nothing detected it for the whole life of the project,
  because `cargo-about` sees Cargo dependencies and these are `include_bytes!`
  payloads. **If it is in the binary and someone else wrote it, it needs a
  notice**, and the only thing that finds those is a gate that reads what
  packaging actually copies.
- **★ The RON regeneration is the obligation that silently rots**, and it has
  now rotted twice. Of the five obligations in §5, four fail loudly — a
  count assertion, a group assertion, a `PLANNED` disjointness test, a
  `KNOWN` lookup. **Obligation 4 has no compiler behind it and no failure
  until someone else runs the round-trip**, so a session that forgets it
  leaves `shell/ron/built_in.ron` describing a ribbon the build does not
  have. On 2026-08-14 it was found stale by *five* separate changes at once
  — the text-copy move to File ▸ Export, Edit ▸ Clipboard's deletion, three
  text-markup commands, two measure commands, and a context-menu entry —
  none of which had written it back. Run it, every time, even when your
  change "obviously" did not touch the manifest:

  ```bash
  cargo test -p pdfcer-gui --lib rewrite_built_in_ron -- --ignored
  ```

  The round-trip test `the_ron_file_and_the_rust_agree` is what eventually
  catches it, which means the person who pays is whoever next touches the
  manifest rather than whoever broke it. **It has now been found stale twice
  in one day**, by two different sessions, which is the strongest available
  argument that this should not depend on anyone remembering.
- **★ A fixture can flatter the thing it measures, and the numbers will look
  fine.** The ink simplification was first measured against a synthetic trail
  whose disturbances were applied *along the arc's tangent* — so both of them
  only re-spaced samples along a path whose shape never changed. It reported
  17 points kept at a 0.5 pt tolerance and 33 at 0.125: a suspiciously flat
  response to a 16× change, and the tell. Recomputing retention independently
  exposed it; the fixture now offsets **radially** and carries an assertion
  that the worst deviation actually exceeds half the tolerance, so a future
  fixture that stops exercising the bound fails rather than flattering it.
  This is `HANDOFF.md` §2's grid lesson wearing different clothes: **a
  measurement that moves in the right direction is not evidence that it
  measures the right thing.**
- **Prose that quotes a number drifts from the number.** This has now
  happened five times: the command count in two module headers, the group
  count in six places, the test count in two documents, and — caught
  2026-08-14 — the icon coverage split, which read *"82 of 93 named, 12
  refused"* when 82 + 12 = 94 ≠ 93. Each was true when written. The fix that
  works is a **test that asserts the arithmetic**, not a comment asking the
  next reader to keep it current; `the_icon_coverage_split_adds_up_to_the_registry`
  is the current example.
- **`core.autocrlf` is true globally.** `.gitattributes` predates the first
  commit for that reason: CRLF normalization of PDF fixtures lands **in the
  index at `git add` time**, and a PDF's xref stores absolute byte offsets.
  Do not remove it. Do not add a binary type to it without `binary`.
- **`cargo test -p egui-shell` and `cargo test --workspace` compile with
  different `egui` features** (no fonts vs `default_fonts`). Layout tests
  can be entirely vacuous under one and not the other. Assert that a
  measurement *happened* (`Some(false)` rather than `None`), not just its
  value.
- **`ui-verify` refuses a stale binary.** That is the guard working; rebuild
  or point `--exe` at a packaged build.
- **Selection is an identity** — page, object, subpath, node — not a
  position. Paint-order indices survive `move_*` and do **not** survive
  `delete_*`.
- **~99 % of render cost is resolution-independent** on dense CAD. A small
  thumbnail is not a cheap thumbnail. A 1×1 *point* region costs 691 ms.
- **★ An `Options` flag that defaults off will silently neuter a correct
  decision function, and every unit test will stay green.** The text-edit
  disposition chooser is pure — it reads a text matrix, a CTM and an
  alignment, and picks `Pin` or `Reflow`. It was correct, and it was
  about to be permanently dead: `ExtractOptions::capture_provenance`
  **defaults to `false`**, and the shell's shared `page_text()` cache is
  built with `default()`. Fed from that cache the chooser would have
  received a `None` pin and identity matrices — so the rotation guard
  could never fire, on any document, while its own tests passed against
  hand-built matrices. `plan` now runs its own provenance-capturing
  extraction once per commit.

  The general shape: **a pure function's tests prove the function, not
  its inputs.** When the input arrives through a cache someone else
  configured, assert on a real document that the discriminating field is
  actually populated — or the feature is decorative.
- **Two files are now at the R2 ceiling**: `canvas/tool.rs` (1,487) and
  `shell/commands/reach.rs` (1,498), against a limit of 1,500. The next
  edit to either must split it first. `reach.rs` in particular grows
  with every scaffolded command that gets an argued reason, so it will
  hit the wall on ordinary work, not on a rewrite.

- **★★★ The idle machine is the one time the driven suite cannot run — and the
  read path records only the opposite hazard.**

  Measured 2026-08-22. After several hours with no human input, **every** driven
  check began reporting *"the window could not be brought to the front. Windows
  refuses `SetForegroundWindow` to a process without foreground rights"* — with
  no code change between the working runs and the failing ones, and with unit
  tests and every gate green throughout. Windows grants `SetForegroundWindow`
  only to a process that is already foreground, received the last input, or has
  recent user input behind it; on an idle desktop a background harness has none
  of those.

  ★★ `RESUME.md` and the standing memory both say the suite may not run *while
  he is at the machine*, which invites the inference that the ideal window is
  overnight. **It is not. Schedule driven runs for when he hands the machine
  over, not for when nobody is there.** And read a window-activation SKIP as an
  **environment** verdict rather than an application one — it survives
  re-running, so it reads exactly like a defect.

  ★ The unattended set was measured, not assumed, and its shape outlives its
  counts: under `--no-input`, 4 of the 68 checks that then existed verified
  anything, with nineteen skipping on *"this check clicks a mode segment"*
  alone. **An input-disabled run is not a reduced suite; it is a different and
  much smaller thing.** What the four that did run were is the durable part:
  capture and dialog checks — so **screen capture needs no foreground rights,
  only synthesised input does.** The unattended set is therefore unit tests, the
  gates, an off-screen launch under `PDFCER_DIAG_VIEWPORT` / `PDFCER_DIAG_INVOKE`
  asserting on the trace, and the capture checks. Everything that asserts *a
  gesture produces a result* needs an attended machine.

- **★★★ A flow made only of commands can be verified at any hour; a flow made of
  gestures waits for the desktop — so the shape of a check is a scheduling
  decision taken at authoring time.**

  Measured 2026-08-29. Nine new surfaces had landed in two days. Exactly **one**
  — the unsaved-changes warning on the signature path: a structural edit, a save
  attempt and a modal — had a complete operator flow reachable end to end **by
  command id**, with no pointer anywhere in it. That is why it was the only one
  of the nine verified that night, on a machine that was not available.

  ★★ This is the converse of the prohibition in `RESUME.md`, and the converse is
  the half that changes what a blocked session can do.
  `PDFCER_DIAG_INVOKE=mode.edit,edit.form_push_button` reaches `dispatch_command`
  without passing the ribbon at all, and an off-screen launch proves a surface
  drew. **Where both routes are possible, prefer the command** — not because it
  is a better test of the gesture (it is not), but because a check that can only
  run while he is away is a check that runs rarely, and this project has already
  measured what a check that stopped running costs.

- **★★ A keystroke is not a reliable harness primitive while a panel is open.**

  Measured 2026-08-28 on `the_line_weight_switch_reaches_the_resize`: three of
  six runs failed at the same step. `V` — the chord that selects the pointer
  tool — **never arrived at all** with a dock panel open; `Escape` arrived on
  attempt 1, or not within five polled attempts. A chord is routed through
  whatever holds focus, and an open panel holds it.

  ⇒ The remedy is not a longer wait or a retry loop: **click the command
  (`ribbon.item.view.tool_select`) instead of pressing its chord**, because the
  dispatcher's own surface is the only route whose delivery the harness can
  confirm. `tools/ui-verify/src/input.rs:148,1030` records the mechanism — *a
  keystroke follows the focus* — but nothing said it makes a chord unusable as a
  step, and **three other checks still press a chord after opening a panel.**

  ★ From the same investigation: that check's magnitude constant was wrong three
  times, each differently — page fractions, then points, then fractions of the
  shape. **A uniform scale is equal RATIOS, not equal distances**, and a check's
  travel must be expressed in the operand's own space or it measures nothing at
  the size it happens to run at.

- **★★ A smoke launch is not idempotent — it mutates the persisted layout, so
  two runs of one command can answer differently.**

  Measured 2026-08-29. A smoke launch writes the dock arrangement back to
  `target/release/userdata/`. Run 1 closed a panel and the layout was saved;
  **run 2 found the panel absent, which reads as a different defect entirely.**
  The trap is not the state, it is that the second run's report is *plausible*:
  it names a surface that is genuinely not on screen, and nothing in it hints
  that the previous run is the reason. A session that repeats a smoke launch to
  confirm a finding gets a fresh, confident, wrong answer.

  ★ The good news, which must not be generalised: that state lives under
  `target/release/`, so **his published build's own settings were never
  touched** — and that holds only because the smoke launch runs the repo's own
  release binary. The same technique aimed at a copied exe writes beside that
  copy instead, which is why *"copy the exe to `target/scratch/drive/` first"*
  exists for the driven suite.

  ⇒ The remedy is to **normalise or tolerate both**. A check that asserts about a
  toggled surface must first ask whether the surface is already drawing, never
  assume the arrangement it last left behind — which is also what makes such a
  check survive whatever arrangement the operator happens to have saved.

- **★★ A check written by the author of the feature inherits the author's model
  of it, and nothing in the source reads wrong.**

  Measured 2026-08-29. Nine driven checks were written in one session by the
  same agent that wrote the features they cover, in the same hour. An
  adversarial review the next tick found **three of the nine cannot detect the
  defect they exist for, and one cannot pass at all.** Every one was green in
  the sense that matters least: it compiled.

  ★★ The read path carries only the *fixture* half of this —
  `tools/ui-verify/src/checks/text_edit_real.rs:19`: *"a feature verified only
  against the fixture that was written to verify it is verified against the
  author's model of the problem, not against the problem."* That is about the
  document a check opens. **This is about the check itself, and it is the harder
  half.** The clearest case was a check whose fixture carried **one** invocation
  of a form while the check asserted about the others; the author never noticed,
  because the author already believed the form was shared.

  ⇒ The remedy is a separate adversarial pass whose only question is *"is this
  fixture able to tell the two answers apart?"* ⚠ That review's own addendum
  referenced its findings #12 and #13 — **two further unrun checks that cannot
  detect the defect they were written for, neither ever identified.** Re-run a
  review over `git log 539835f^..HEAD` before trusting that part of the suite.

- **★★ `--second-pdf` must have MORE THAN ONE PAGE, and not one check says so.**

  A one-page source cannot be moved out of, because **the engine refuses to
  leave a document with no pages** — so `page_drag_between_documents`,
  `drop_onto_thumbnails` and their siblings fail on a perfectly valid second
  document for a reason none of them states. Their refusal messages say only
  that the file must be *DIFFERENT from `--pdf`*
  (`page_drag_between_documents.rs:173`, `document_tabs.rs:122`,
  `drop_onto_thumbnails.rs:159`, `attachment_clip.rs:165`), so the next reader
  supplies a one-page file, satisfies the stated condition, and gets a failure
  that looks like the feature being broken rather than the fixture being wrong.
  The fixture `CONTINUE.md` named (`D:/Dev/temp/pdfcer/big.pdf`, 5 pages) no
  longer exists, so **this has to be carried as a rule, not as a path.**

---

- **★★★ A full sweep forbids the very thing its ninety-five minutes
  tempt you into: editing any `.rs` or `.toml`, anywhere in the repository,
  while it runs.**

  A full driven sweep is **226 checks** (2026-09-14) in twelve chunks plus the
  ALONE table — the figure grows with every check added, so read it from
  `ui-verify --list` rather than from this paragraph — each
  check launching its own copy of the application, and it takes about an hour and
  a half on this machine. The obvious use of that wall clock is source work.
  It is the one use that is not available.

  Two independent staleness guards fire on a source edit, and both are right to:

  * `refuse_if_self_is_stale` compares the running `ui-verify.exe` against the
    newest `.rs` or `.toml` under `tools/ui-verify/`;
  * `staleness_complaint` compares the driven `pdfcer-gui.exe` against its own
    sources.

  Either refuses with **`rc=2`**, and `sweep-full.sh` aborts the whole run on the
  first `rc=2` — correctly, since every later chunk would be rejected identically.
  ★★ **So one edit two minutes in costs the entire sweep**, and the transcript
  ends in usage text rather than in a tally.

  ⇒ The guards are correct and the asymmetry is invisible to them: refusing one
  invocation is cheap; refusing one invocation **inside a long batch** discards
  everything the batch had already measured. Neither message can know which it is
  doing.

  **What IS safe during a sweep:** Markdown, new fixtures, new shell scripts, the
  request channel, the RAGs, and reading anything at all.
  **What is not, besides sources:** `sweep-full.sh` itself — bash reads a running
  script incrementally, so editing it mid-run can change what the remaining half
  of the run does.

---

- **★★★ The harness is guarded against its own staleness on every path
  except the one whose answer gets published.**

  `ui-verify --list` returned from `run()` **above** `refuse_if_self_is_stale`
  from the day that guard was written until 2026-09-14, on reasoning written
  into the comment beside it: `--help` and `--list` *“answer without driving
  anything”*. That is true, and it is the wrong question. **`--list` later
  became the authoritative COUNT command** — `RESUME.md` names it, and its
  answer is quoted into `FEATURES.md`'s revision header and into the GitHub
  release notes. So the single path the guard deliberately skipped was
  **the one path whose output reaches a shipped document.**

  It bit the same day. A check was added and committed; `ui-verify.exe` on disk
  was an hour older; `--list` answered **223** where the roster was **224**,
  cheerfully, with nothing anywhere complaining. ★★ **The number was not
  wrong about the binary — it was wrong about the tree**, which is why no
  compiler, linter or gate can see it. It was caught only because a release
  rebuild happened to fall between the measurement and the document.

  ⇒ **Every softer fix is defeated by the pipe the command is used in.** A
  warning on stderr is discarded by the `2>/dev/null` that session had in fact
  typed. A warning in the `--list` header is invisible to `grep -c`, whose
  pattern matches only check-name lines. A non-zero exit is swallowed, because
  in `a | b` the shell reports **b**'s status and `grep` succeeded at counting
  what it was handed. Only the ORDER works: behind the guard, stdout is empty
  and the count command answers **0** — not a plausible roster size, which
  223 very much is.

  ★ **The general shape, and it is the part worth carrying:** *a guard is
  placed against the uses that existed when it was written.* When a command
  later grows a second job, nothing re-asks which side of every guard it
  belongs on — not the compiler, not clippy, not a test, because nothing has
  changed about either the guard or the command. **Re-ask it by hand, at the
  moment the second job appears.**

  The instrument is `tools/ui-verify/tests/list_is_behind_the_staleness_guard.rs`
  and it drives a process rather than scanning the source, deliberately: the
  fix now carries forty lines of doc comment naming `--list` and the guard in
  one breath, and a gate keyed on a name is discharged by prose. It copies the
  built harness to a pid-tagged scratch path, **sets the copy's mtime to the
  epoch** — which makes it stale against the crate's real sources, since
  `CARGO_MANIFEST_DIR` is baked in at compile time — and asserts three
  things: a bare `--list` prints nothing and exits 2, `--help` still answers,
  and `--allow-stale --list` still lists. The third is the control; without it
  a `--list` broken outright would satisfy the other two. It was falsified by
  putting the old order back: one test red, the two controls green.

## 11. The relationship with `D:\Dev\pdfcer`

Another session works that repository live, in parallel, and answers most
filings within the hour. It is **read-only** here, without exception, until
fold-in day.

The channel is `D:\Dev\FeatureRequests\pdfce_FeatureRequests\`. Its
`INDEX.md` carried **241 rows** on 2026-09-14 — this section once said
*“five exchanges have completed”*, which is a good measure of how long ago
it was written and of why no prose in this file should be trusted for a
count. **Re-measure; never quote.**

### 11.1 The founding lesson, and it has never stopped being the right one

Early on, **one of four claims in a filing was rejected, correctly**.
`deletion_refusal` predicts deletion and matches its guard exactly; I had
compared it against *flatten*, which was my own next item. Acting on my
report would have **disabled a working Delete control**, and the engine now
carries a test whose stated job is to stop a future reader “correcting” a
correct function on the strength of it.

⇒ **Verify a claim against their source before filing it**, and when a
filing is wrong, record that it was wrong where the next reader will find
it rather than deleting it.

### 11.2 Three findings the channel itself has produced since

**(a) A delivery can reach you as a COMMIT before it reaches you as a
reply.** `request_G015` was fixed in engine `025d703d` at 09:49 on
2026-09-14 and **nothing was written into the channel**. This side found it
hours later by reading the engine's `git log` while checking something
else. The key scheme's own audit rule — *a `reply_G*` with no `done_G*` is
an answer nobody acted on* — is structurally blind to the inverse. The
engine's answer, in writing: *“the reply is the convention and I skipped
it… your `git log` habit is a good backstop and I would keep it, but it
should be a backstop.”* ⇒ **`git -C /d/Dev/pdfcer log --oneline -3 main` in
the same breath as listing `open/`.** It is two seconds.

**(b) `open/` is not a work count, and the audit that proved that regressed
in three days.** On 2026-09-14 the folder held **48** files of which
**44 were already closed** — worked, consumed, written up, several with a
`done_*_CONSUMED.md` sitting in `open/` beside the very reply it closed.
The sweep took it **48 → 4**. The channel README's invariant is *“a session
lists `open/` and nothing else — EMPTY MEANS NOTHING IS OWED”*, and that
invariant had been false for three days while `RESUME.md` quoted the file
count as a work count.

★★★ **It had already been fixed once, correctly, by this project.** A note
in the folder records driving `open/` from **229 to 13** on 2026-09-11,
carrying the exactly-right sentence *“a move without a row is not a close,
it is a deletion that leaves a file behind.”* That pass was not wrong. It
**ran as a sweep and was never adopted as a habit**, so every topic closed
afterwards wrote its `done_*` into `open/` and stopped there. ⇒ **Closing
is part of doing the work**: archive both files and write the `INDEX.md`
row in the same sitting as the `done_*`.

⚠ **No gate on either side can ever see this.** The folder is in no git
repository — which is exactly why it regressed silently, and why the
standing rule is that **nothing may exist only in the channel**. The durable
record of every exchange is the `INDEX.md` row plus the code in one of the
two repositories, never the file in the folder.

**(c) A symbol that stops being PRODUCED is invisible to every
signature-based drift instrument either side owns.** A public enum variant
that nothing constructs any more gains nothing and loses nothing public, so
an API-drift check sees no change — while every sentence in this shell that
says *“the engine refuses X”* on the strength of it silently becomes false.
Three limitation sentences here had already outlived their limitations, two
found by accident months later. That is what `tools/gates/check-unreachable-refusals`
exists for: it reads the **engine's source at the pinned revision** on every
commit and diffs the comment-stripped code lines naming each symbol a
`UNREACHABLE-FROM:` marker cites. It watches our sentences, not their API.

### 11.3 What still crosses the boundary as a request, not a fix

Unchanged and not negotiable: if the shell needs something `pdfcer-core` or
`pdfcer-render` does not have, **write it up and hand it over**. A GUI
project that starts editing the engine has stopped being a GUI project. The
cost of a request is measured in minutes here — `G016` was filed and
shipped inside an hour — and the cost of a local patch is a fold-in that
does not apply.

---

## 11b. ✅ TAKEN — the `3e73a02` ⇒ `4851316` bump, and the two since

> ★★★ **VERDICT 2026-09-13, afternoon: this was taken, shipped and driven, and
> the lock has moved twice more on top of it.** *— and as measured THAT
> afternoon, and only then:* the pin was **`f37598b`**,
> and the engine's `main` was three DOCUMENTATION commits ahead of that — the
> code diff against HEAD was empty, measured with
> `git diff --stat f37598b..main -- ':!docs' ':!*.md'`.
>
> ⚠⚠⚠ **CORRECTION, 2026-09-14: BOTH HALVES OF THAT SENTENCE ARE NOW FALSE,
> AND THE SECOND HALF IS THE DANGEROUS ONE.** The pin has moved twice since —
> `f37598b` ⇒ `7378c83` ⇒ **`3f416fb`** — and the claim *“the code diff
> against HEAD is empty”* stopped being true when `025d703d` landed, which
> **removed the reflow refusal outright** rather than documenting it. A reader
> who carried that clause forward would carry *“nothing has landed”* straight
> past the commit that falsified a claim this shell had been repeating since
> August. ⇒ **The live figures are the `Engine pin` and `Engine HEAD` rows in
> `RESUME.md`, which have their commands printed beside them; nothing in this
> file is re-measured.** ★ The sentence above is kept verbatim and scoped
> rather than corrected in place, because a superseded figure sitting beside
> its successor teaches the next reader that this file's numbers decay — which
> is worth more than a silently right number. ⇒ **Do not read the
> plan below as outstanding work.** It is kept because it is the reasoning
> behind how the port was done, and a superseded plan with a dated verdict on
> top is worth more than a deleted one. ⚠ The heading used to read *"planned
> and deliberately not taken"*, which is the single most dangerous kind of
> stale sentence in this file: a sentence that instructs.

**Written 2026-09-13 morning, while the ninety-five-minute sweep was still
running.** It was filed rather than done because of a rule this project keeps
re-learning: **a pin moved after a measurement makes every number in that
measurement a statement about a program that no longer exists.** The pin was
taken at 09:40, the notice arrived at 10:31, the sweep ran 10:16 to 11:51. The
instruction was: ship the measured build, then take this as its own commit
immediately afterwards. **That is what happened.**

Source: `open/notice_2026-09-13-three-more-all-accessors-are-slices-and-one-deliberately-is-not.md`.
It is a **notice**, not a reply — nothing is owed back. The engine batched the
breaking changes together on purpose so that one `cargo update` breaks us once
rather than three times.

### The two engine commits waiting

| sha | what |
|---|---|
| `d378417` | `refactor(core)`: two more `all()` accessors become slices, one deliberately stays an array, and a rotten ordering guard is replaced |
| `4851316` | the librarian filing for the above |

### What changes

| accessor | before | after |
|---|---|---|
| `CheckStyle::all()` | `[Self; 6]` | `&'static [CheckStyle]` |
| `InfoField::all()` (`edit::DocInfoField`) | `[Self; 4]` | `&'static [Self]` |
| `SnapKind::all()` | did not exist | `&'static [SnapKind]` — **new, additive** |
| `PermissionBit::all()` | `[Self; 8]` | **unchanged on purpose** — do not "finish the job" |

★ `PermissionBit`'s eight are ISO 32000-1 Table 22, a **closed** set, so the
cardinality in that signature is information rather than debt. The engine's own
argument is worth keeping: *an accessor whose type encodes the cardinality of a
set that is expected to **grow** turns every addition into an API break.* Table
22 does not grow. Our two call sites (`protect/mod.rs:281,288`,
`protect/tests.rs:567`) need no change.

### Our call sites, inventoried

`CheckStyle::all()` — **none.** Nothing in this repository calls it.

`InfoField::all()` — six live sites plus four in doc comments:

- `panels/docprops/mod.rs:258` — `const FIELDS: usize = InfoField::all().len();`
  ✓ **Measured, not assumed:** the new accessor is
  `pub const fn all() -> &'static [Self]` (`pdfcer-core/src/edit.rs:250`, read in
  the engine worktree at `4851316`), and `<[T]>::len` is const-stable, so this
  line compiles unchanged and still follows the engine. **Had it not been const,
  that module's whole `[_; FIELDS]` design would have had to become a
  runtime-sized `Vec`** — a far larger edit than the notice implies, which is
  why it was checked before the port was scheduled rather than during it.
- `panels/docprops/mod.rs:317` — `InfoField::all().map(|field| ...)` builds
  `[Option<InfoText>; FIELDS]`. A slice has no array-producing `map`; use
  `core::array::from_fn`, **not** indexing — `clippy::indexing_slicing` is
  denied crate-wide and that denial is load-bearing here.
- `panels/docprops/mod.rs:397` — `.into_iter().enumerate()` ⇒ `.iter().copied()`
- `text/panels/docprops.rs:374` — `for field in ...all()` ⇒ `.iter().copied()`
- `panels/docprops/mod.rs:975,977,991` — tests, same treatment

★★★ **Read `panels/docprops/mod.rs:244-258`'s doc comment before editing it,
and again after.** It argues at length that deriving `FIELDS` from the array's
*length* is a type-level protection `#[non_exhaustive]` cannot give. The
engine's notice says the front end "hard-coded the cardinality in a type" —
that sentence is about a different front end, or about `[String; FIELDS]` rather
than `FIELDS` itself, which does follow the engine. Either way **the comment's
argument changes when the return type does**, and a doc comment arguing from a
signature that has moved is the defect this project has corrected repeatedly.
Rewrite it in the same commit or delete it.

`SnapKind::all()` — additive, and it **closes one of the nine FOREIGN entries**
in `tools/gates/completeness-snapshot.txt`, line 14:

    crates/pdfcer-gui/src/canvas/snap.rs::every_snap_kind_has_a_non_empty_marker_and_the_derived_one_is_distinct
        SnapKind   FOREIGN   8

Eight variants, hand-written, against an engine enum — the exact pairing the
completeness register calls severe. Rewrite the test to iterate
`SnapKind::all()`, then re-run the gate with `--write-snapshot` so the register
loses the row rather than keeping a stale one. Watch the outstanding count drop
from nine foreign to eight; that is the register earning its keep in its first
week.

★★ **And the register earned it twice over.** `SnapKind` is one of the nine
foreign rows it produced this morning, and the engine's independent sweep of its
own crate found a **live ordering hazard** in exactly that type: `SnapKind`'s
ordering test carried a hand-written copy of eight variants and had stopped
asserting rank *uniqueness*. Two kinds sharing a rank makes `snap_candidates`'
winner depend on generation order, under the operator's cursor, which R19
forbids. Two instruments, built independently, pointing at the same type within
the hour.

### Also worth carrying back

The notice's §2 is a **third shape** of the completeness-guard class, and it is
not in the memory yet:

> a guard that worked for the thing it was written for (completeness, via an
> exhaustive `match` next door) while never covering the thing it was NAMED for
> (the ordering, and the rank *uniqueness* the ordering assumes).

Ours was a guard that never worked; an earlier one was a guard deleted by an
improvement. This is the third. Append it to
`feedback_a_hand_written_list_inside_a_completeness_test_is_the_gap.md` when the
bump lands.

---

## 12. To resume

Read, in this order: this file, `FEATURES.md`, then whichever of
`PROJECT_PLAN.md` / `RIBBON_IA.md` / `MODES_AND_PANELS.md` /
`SHELL_FRAMEWORK.md` the task touches. `SALVAGE.md` before carrying
anything across from the old shell. `BENCHMARK.md` before making any claim
about rendering performance.

Then check `open/`, confirm the tree is green, and ask what to work on —
unless the operator has already said.
