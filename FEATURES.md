# pdfceGUI — what is built, and what is next

**Updated:** 2026-08-14 (fifth revision). **Scope:** the new shell only. `pdfce-core` and
`pdfce-cli` capabilities live in `D:\Dev\pdfce\docs\FEATURES.md`, whose
**`gui` column is this project's acceptance criteria** — nothing there may
regress at fold-in.

Two lists. The first is what works **today, in the running binary**. The
second is what does not, **in the order it is planned**.

**A row is ticked only when an operator can reach it in a real build.**
Not when the code exists, not when a test passes. Three panels in the old
shell shipped with a body, a rail entry and a diagnostic step and **no
control anyone could click**, and every verification passed for the whole
of their shipped life. That is what this bar exists to prevent.

**Legend:** ✅ reachable · 🔨 in progress · ⬜ planned · ⛔ blocked, with
the blocker named.

---

## Where it stands

| | |
|---|---|
| **Stages complete** | S0 skeleton · S1 `ui-verify` · S2 ribbon · S3 panels + dock · S4 selection · **S5 salvage** (print, forms, icons) · **Phase 3** (navigation, Find, thumbnails, rulers, grid, guides) · **Phase 4** (page display modes) · **Phase 6 begun** (markup substrate, four kinds, Comments panel) · **Phase 7** (measure: Linear, Two-line, Radius/diameter, snapping) · **the mode gate** (Read is genuinely read-only, canvas *and* keyboard) |
| **Tests** | 1,584 passing, 0 failing |
| **Gates** | 10 of 10, 0 skipped — `check-shipped-assets` added 2026-08-14, with a self-test that catches five planted violations |
| **Source** | ~128,000 lines across three crates |
| **Commands** | 101 registered · 86 declared-and-deferred (`PLANNED`) |
| **Ribbon surface built** | ~52 % of `RIBBON_IA.md` §5 · 31 groups (32 until 2026-08-14, when Edit ▸ Clipboard was deleted rather than left empty — see the text-copy move below) |

---

## Complete

### Shell and chrome

- ✅ **Ribbon, seven tabs** — File · View · Pages · Edit · Markup · Measure · Tools, plus the contextual **Format** tab that appears on selection
- ✅ **The ribbon is data, not code** — a serializable manifest, which is what makes it customizable *and* reusable by another application
- ✅ **Mode selector** — Read / Review / Edit, right-aligned on the tab row, driving both the tab set and the panel layout
- ✅ **Quick access toolbar** — Open, Save a copy, Undo, Redo, drawn **icon-only** now that a painter exists
- ✅ **Open, Recent, Close** — a second document can be opened. `Ctrl+O` was in the keymap and printed in the tooltip since the ribbon landed and **did nothing**: `DERIVED` held only digits, so the chord could not be spelled
- ✅ **Keyboard chords derive from the manifest keymap** — `keyboard.rs` no longer knows what `Ctrl+0` *means*; it spells the key, looks it up, and returns a command id through the same dispatcher a ribbon click reaches. Rebind it in a customization layer and the keyboard follows
- ✅ **`Ctrl+1/2/3` switch mode**, `Ctrl+0` is actual size — one owner per chord, with a test that fails naming any chord claimed twice
- ✅ **Every ribbon control that can be ON renders pressed** — the last two were the hand tool and marquee zoom, whose armed flag lives in `egui::Memory` rather than on the document, so `conditions()` now takes the `Context`. The obvious alternative, a shadow copy on `PdfceApp`, was refused: it fails as a ribbon claiming Hand while the canvas selects, and each half would be self-consistent so no test would catch it. Published outside the `Status::Open` arm on purpose — with no document the control is greyed **and** pressed, which is exactly "this is the tool you are in, and there is nothing to use it on"
- ✅ **Group captions, enforced by construction** — one closure draws every group, so a caption cannot be omitted
- ✅ **Band overflow** — reserved-space "⏷ N more", proven hit-testable at a width narrow enough to hide groups
- ✅ **Tab-strip overflow** — active tab pinned; collapses to the affordance below ~47 pt rather than hiding the tab you are looking at
- ✅ **Status bar** — render-notes disclosure (closed by default), Actual size / Fit width / Fit page, zoom −/%/+, page ⏴ n/N ⏵
- ✅ **Find** — `Ctrl+F` and a status-bar toggle open a floating box at the page's top right: search, `3 of 47`, Enter / Shift+Enter to step, hits highlighted with the current one distinguished, and Match case · Whole word · Wildcards behind an Options menu. Literal by default — the old shell's bar ran through `find_text`, which patterns, so typing `?` matched every character on the page. An edit clears the highlights and says so rather than drawing a mark that may no longer be over the text it names. Measured at **350 ms** on the 5.6 MB benchmark drawing, which is why nothing searches on a keystroke
- ✅ **Editable page box** — type `37`, press Enter. Commits on Enter or focus loss, clamps out-of-range and says so, rejects non-numeric without discarding what you typed
- ✅ **Three themes** with a *rendered-pair* contrast gate over all five widget states — **and, as of 2026-08-14, actually installed.** This row was ticked from the day the theme module landed and was false for all of it: `Theme::apply` was never called, so every colour an operator ever saw was `egui`'s stock style. Found by sampling pixels, not by a test — see `DEFECTS.md` D10. Enabling it immediately exposed a second defect the stock style had been hiding: the active ribbon tab borrowed `egui`'s *selection* visuals, which this theme points at the translucent **canvas** object-selection tint, so the tab drew pale text on a 27 % wash. It now paints `accent` + `on_accent`, as the mode selector beside it always did. **The preset is not yet choosable** — that is the settings dialog, still unsalvaged

### Panels and dock

- ✅ **Dock** — multiple columns per side, vertical stacks, tabbed groups, draggable splitters
- ✅ **Tab overflow** — reserved-space menu; the old two-panes-per-group cap is retired (nine panels in one stack, tested)
- ✅ **Layout persistence** — `<settings dir>/layout.ron`, debounced 750 ms with a 5 s ceiling, per-item fail-soft loading
- ✅ **Named workspaces**, and **a mode is a workspace** — leaving Edit and returning restores your arrangement, not a default
- ✅ **Scoped reset** — right dock alone, left alone, or all
- ✅ **Bookmarks** — navigation, raising `GoToPage`
- ✅ **Layers** — full `/RBGroups` radio semantics, locked-member handling, Reset to the document's own default
- ✅ **Signatures** — what each signature *covers*, opening with the sentence that pdfce performs no cryptographic verification
- ✅ **Fonts** — inventory, embed status, byte cost, font-folder resolution
- ✅ **Objects** — every object on the page, front-most first; 129,758 on the benchmark drawing
- ✅ **Properties** — read-only facts for a selection
- ✅ **Pages** — thumbnail grid, click to navigate, multi-select (click / Ctrl+click / Shift+extend), context menu of the six page verbs. Selection is marked by a *shape* change plus a written count, never colour alone
- ✅ **Comments** — every annotation in the document, page order then `/Annots` order, reusing `pdfce-cli list-annotations`' ordering by name. `/Widget` excluded because Forms owns it, `/Popup` excluded as an implementation detail of another annotation, and **ce dimensions deliberately *not* excluded** — they are `/Line` annotations, and filtering that subtype would also hide a real `/Line` markup. Every exclusion is disclosed **in numbers**, so nothing is silently omitted; the old shell stated the rule only on the empty case. Reads the session, so unsaved edits show. A markup with no note says so as a fact about the document, not as an error — pdfce cannot write `/Contents` on geometric markup yet, which is filed and accepted
- ✅ **Forms** — fill, **in all three modes including Read**. Reading the session, so unsaved edits show. Read was the operator's call on 2026-08-14 — *Acrobat Reader fills forms in its default view, and replacing it is the stated goal* — and it cost the taxonomy amendment plus a tab move: a command lives on exactly one tab and Read is shown File and View alone, so `edit.form_fill` became `view.panel_forms` in View ▸ Panels. Edit ▸ Forms keeps create, manage and flatten, which is the line the move draws: **filling is not authoring**

### Canvas

- ✅ **Render** — off-thread, generation-counted, cancellable between content-stream operators
- ✅ **Zoom ladder** with a per-page raster ceiling that accounts for `pixels_per_point`
- ✅ **Cursor-anchored Ctrl+wheel zoom** — under 0.01 px drift
- ✅ **Middle-drag pan**, wheel scroll, **hand tool and space-to-pan**
- ✅ **Four page-display modes** — Single · Continuous · Facing · Facing-continuous, as a radio whose active position renders pressed. **Single page is provably unchanged**: its strip is one row with no gap, so the scroll range, centring margin, pan clamp and zoom anchor are the same arithmetic, asserted as an equality against the pre-Phase-4 expression
- ✅ **An undrawn page says so** — its real boundary, a fill that is visibly not paper, and a sentence centred in the part of the page **on screen**
- ✅ **Selection as identity, not position** — page + object + subpath + node, four integers and no coordinate
- ✅ **Selection survives navigation** — zoom, pan, fit, view rotation, page-display mode and tab change, all asserted byte-identical
- ✅ **Multi-select**, marquee, level ladder with Escape ascending one rung
- ✅ **Delete** — click then Delete, verified end to end by `ui-verify` against the real binary
- ✅ **Context menus** — canvas object, canvas empty, Objects row, Pages row, dock tab; a menu with nothing to offer never opens
- ✅ **Read mode does not edit the document** — 2026-08-14, on the operator's ask. Capability is derived from the **mode's tab list in the manifest**, not from the string `"read"`, so the canvas and the ribbon read one sentence: a mode showing the Edit tab can always edit and one hiding it never can, which makes *"a visible control, silently inert"* unrepresentable rather than merely avoided. Read grants pan, zoom, hand, marquee-**zoom**, Find, a right-click offering the three zoom levels, and **form filling** (unchanged — `canvas::forms` still reads no mode). It refuses object selection, move, resize grips, marquee-select, Delete and markup placement. Review refuses content and keeps markup and dimensions, which is the row that proves the gate is per-capability rather than one on/off. Three things the gesture gate could not fix on its own, each closed separately: a **click is not a drag**, so gating presses alone would have left the commonest gesture on the canvas ungated; an **armed tool outlives a mode switch** (it lives in `egui::Memory`, app-scoped) and left a crosshair promising a gesture already refused; and a **selection outlives it too**, leaving eight resize handles on a page in Read. Entering a mode now retires a tool it forbids, clears a content selection, and cancels a gesture in flight — a selection is not *work* under rule 1, and the undo stack is untouched
- ✅ **Find** — `Ctrl+F` or the status-bar toggle. Case, whole-word (with a configurable word rule, because ISO 32000-1 declines to define "word"), and **wildcards off by default**: `find_text` enables them, which is why typing `?` into the old shell's Find bar matched every character on the page. Exactly one `TextSearchOptions` is constructed in the whole crate
- ✅ **Find never searches on a keystroke** — measured at 331–449 ms per search on the benchmark sheet, because the engine re-extracts the document's text every call. Enter, the step buttons, or an option change after a search has run
- ✅ **Stale hits are cleared and said** — an edit clears the highlights, keeps the query, and the readout reads *Document changed*. A quad recorded before a delete can cover different glyphs afterwards
- ✅ **Move** — drag a selection; live ghost preview with no re-raster; multi-select moves as **one** command
- ✅ **Subpath and node moves** — Part rung → `move_subpath`, Node rung → `move_node`; a text run declines rather than borrowing the Object rung's verb
- ✅ **Escape cancels a drag in flight** without committing, and never both cancels and ascends a rung
- ✅ **Eight handles** — drawn, cursors correct, drag consumed so it cannot fall through to a marquee *(commits nothing — see ⛔ resize)*
- ✅ **Dock-tab context menu** — `egui-shell` hands the tab's `Response` to the application; the built-in Close survives for consumers that do not opt in

### Verification

- ✅ **`ui-verify`** — drives the real binary through the OS, asserts on the diagnostic trace **and** the pixels
- ✅ **Three checks**, each of which **fails against the old binary** and passes against the new one
- ✅ **Eight CI gates** — ui-strings and theme-colours (each with a self-test proving it catches its own planted violation), file size, shell purity, fmt, clippy. The theme gate was **missing entirely** until 2026-08-13 and found five unmarked colours on its first run
- ✅ **`PDFCE_DIAG`** — canvas layout, pointer in three coordinate spaces, object counts, named UI rects

---

## Planned, in order

### Next — small, unblocked

| | |
|---|---|
| ✅ | **Chords are gated on the active mode** — 2026-08-14, operator decision. `app::keyboard` dispatched by id and consulted neither the ribbon nor `Capabilities`, so Read hid the Edit tab and `Ctrl+E` still reached `edit.text`. The rule is *"a chord may reach a command the active mode **shows**, or a command that lives on **no ordinary tab at all**"*, and the second clause is what makes an exception list unnecessary: **undo and redo were already on no tab** — they sit on the QAT, which every mode draws — so they keep working in Read for free. `edit.find`, `view.read_mode`, `view.fullscreen` and the three `mode.*` commands are tab-less for the same reason. A **contextual** tab counts as no tab: Format is governed by `visible_when: selection.any`, and in a mode that cannot select it never appears, so gating it again would be two rules for one thing. `read_mode_refuses_exactly_these_bound_chords` pins the whole consequence as an exact set, so moving a command between tabs fails loudly |
| ✅ | **The text-copy commands moved to File ▸ Export** — 2026-08-14, operator decision, closing the taxonomy question the chord gate surfaced. `Ctrl+Shift+C` was bound to `edit.copy_page_text`, which sat on the Edit tab, so Read refused it — and Acrobat Reader copies text, which is the standard Read is measured against. **Copying is not authoring**: it reads the page and writes to the clipboard, changing nothing. So by the same argument that moved `edit.form_fill` to `view.panel_forms`, both verbs left the authoring tab: `edit.copy_page_text` → **`file.copy_page_text`** (token 420 → 122) and `edit.copy_document_text` → **`file.copy_document_text`** (421 → 123), with the chord following the command in the manifest keymap, which is the only place a chord is bound to a meaning. They are in **Export** rather than a Clipboard band of their own because an export is *content written out to somewhere that is not this document* — DXF to a file, form data to a file, text to the clipboard — and a lone Clipboard band would have implied the object clipboard, which is still **N**. **Edit ▸ Clipboard was deleted, not emptied**: those two were its only members and a captioned band with nothing under it is the placeholder P3 forbids, so the group count went 32 → 31 across six documented sites. The old tokens stay gaps, as `edit.form_fill`'s 430 already does. `both_text_copy_commands_are_offered_by_every_mode` asserts the restored property directly — the document-text command has no chord, so nothing else stands under it |
| ✅ | **Read selects text, and copies it** — 2026-08-14, closing the last gap in the operator's original ask. Drag sweeps a range, double-click a word, triple-click a line, Shift+click extends from the anchor, Escape clears, Ctrl+A takes the page, Ctrl+C copies. **It needed no new capability**, and that is the design: selecting text authors nothing, so it belongs beside Find in `capability`'s not-gated list — a `select_text` flag would restate the operator's own *copying is not authoring* ruling somewhere free to disagree with it. What it needed was the **primary button**, which in a content mode is already the marquee, so the rule is one predicate: *a press means text when the select tool is active and the mode cannot select content.* Read ✓, Review ✓, Edit ✗ — and the two meanings are mutually exclusive **by construction**, both branches reading the same flag, asserted as an exclusive-or over every capability combination |
| ✅ | **Panel toggles** — 2026-08-14, operator decision: pressing an open panel's control **closes** it. `view.panel_*` and `file.fonts` had no dispatch arm at all and now have one, through `Panel::from_command_id` — the single id↔panel binding, so there is no second table to drift. Three states, and the **middle one is the trap**: a panel behind a sibling tab is *not* on screen, so its control **raises** it rather than closing the thing the operator just asked to see; `DockState::is_on_screen` is the dock's own predicate for exactly that distinction. Closing goes through `DockLayout::close`, the same path the dock's own tab Close takes. ★ **`file.properties` and `markup.comments` are deliberately NOT toggles** — Properties is offered by the Objects row context menu to describe the row just clicked, and a second invocation that closed the description would be hostile. The first draft toggled everything and an existing test caught it, having argued the point in advance. The rule is about the **control**, not the panel: *is this panel open?* toggles, *tell me about this thing* shows |
| ✅ | **Edit-disclosure surface** — the move and delete verbs return operator-facing disclosures when the surgery changed an operator's *form* (an `re` rectangle expanded into explicit segments, an implicit `m` materialised). They were traced and nothing more, which `vector_edit`'s own header named as the outstanding half: *"tracing is not surfacing"*. Now one line in the status bar's left half, in every mode, keyed on the **edit epoch** — so an undo retires it with nothing having to remember to clear it. Core's sentences pass through **verbatim**; the catalog contributes only the mark, the lead-in and the separator. Shares one body with the form-fill disclosure, which is the R128 defence: bounded width, fixed row, elide-not-wrap, hover for the rest — four rules that only work together, now written once. The height test asserts a measurement *happened* (`Some(true)`, not `None`) **and** counts painted shapes, because a height comparison alone is satisfied by a function that drew nothing |
| ⬜ | **Scoped reset chooser** — reset currently applies `All`; the scoped variants need three commands and a split-button item kind |

### Phase 1 remainder — making selection mean everything it should

| | |
|---|---|
| ⛔ | **Resize** — `EditSession` has the whole `move_*` family and **no scale verb at all**. Blocked on a capability, not on identity |
| ⬜ | **Object clipboard** — cut, copy, paste, paste-in-place |
| ⬜ | **Format tab contents** — colour, width, style, opacity for a *placed* markup |
| ⬜ | **Editable geometry** — X/Y/W/H in the Properties panel, typed rather than dragged |
| ⬜ | **Undo/redo** — the action funnel exists precisely so this is possible; the command log is not yet surfaced |

### Phase 3 — viewer conventions

| | |
|---|---|
| ✅ | **Hand tool**, space-to-pan — Space is read by the canvas itself, so it needs no keymap entry and cannot be unbound by accident |
| ✅ | **Cursor-anchored discrete zoom** — the rule was decided once, in `canvas::zoom::anchor_point`, and **all five** paths route through it: wheel, the three commands, and the framing verbs. Armed from one statement in the frame, not from the six sites that raise the actions |
| ✅ | **Zoom to selection** — gated on `selection.bounds`, which is *not* `selection.any`: an identity can outlive the box it described, and framing nothing is a jump to the origin that looks like a bug |
| ✅ | **Marquee zoom to region** — one rubber band shared with marquee-select, branched only at release; a zoom marquee never touches the selection and decomposes nothing |
| ✅ | **Recent files** — `recent.txt` beside `layout.ron`, capped at 10, move-to-front; missing entries dropped at display time only, throttled so a dead network path cannot block the UI thread |
| ✅ | **Rulers** — in **points**, or in the document's own unit at its own scale when its dimension sidecar carries one, through the *same* `pdfce-core` `format_measurement` a dimension label uses, so a ruler and a dimension across one span agree to the digit. The gutters take a **constant** bite out of the viewport (R128): switching them on costs exactly one re-fit, and the trace shows it. Zero is the current page's own top-left, which is the frame the pointer readout already reports |
| ✅ | **Grid** — **per page, in page space**, clipped to the sheet, so it scrolls with the drawing and the row gaps between sheets carry none. Every numbered ruler tick has a grid line under it, because both come from one 1-2-5 ladder. Its pitch is bounded on the **drawn** step, which a measurement of the running binary corrected: bounding the labelled step put a line every 1.4 screen pixels on the benchmark A3 sheet, and neither a screenshot nor the suite saw it |
| ✅ | **Guides** — belong to a **page**, dragged out of a ruler, moved on the canvas, deleted by dragging off it or by a double-click. A guide's catch band is registered after every page widget, so grabbing one cannot also rubber-band a selection. Persisted per document in `guides.txt` — a fourth store beside `layout.ron`, `recent.txt` and `page-display.txt` — and a document that has remembered guides opens showing them, because the presence of the work is the preference. **Escape abandons a guide drag and abandons exactly that**: it is the fourth claimant on Escape and it sits above an armed region zoom, because a drag following the pointer this frame is the more transient of the two. Nothing is rolled back — a drag holds a *proposed* position and only release raises `SetGuides` |
| ✅ | **A new panel reaches an operator who upgrades** — a layout records which panels *existed* when it was written, so a genuinely new one appears while one closed on purpose stays closed. Verified against a real layout file written before the Pages panel existed |
| ✅ | **Thumbnail grid** — one tile per frame, on-screen only, current page first, 64-texture cap, and a **hard stop past 400 ms** naming the page and its cost. Measured: 918 ms for the benchmark CAD sheet, 238 ms for one sheet of a 36-sheet set against 58–72 ms for its siblings |
| ✅ | **Worded decline** — 2026-08-14. `ZoomOutcome::NoBounds`/`NoCanvas` reach the operator instead of the floor: `app/dispatch.rs` carries the outcome into a new `app/status/decline.rs` and the status bar's left half says so. **Same surface, different store** — the bar, `disclosure_line` and the R128 fixed row are reused; the edit-epoch key is not. A decline changes no document, so the epoch never moves and an epoch-keyed sentence would still read *Nothing to zoom to* forty gestures later; and a decline must be **repeatable**, which an epoch key cannot express because nothing changed between the two presses. The precedent is `page_box`'s clamp note: retired by **the operator's next act** (`decline::retire`, at the dispatcher's one choke point) and additionally filtered while its reason still holds — asked through the *same* predicates that produced it, because `doc.page_texture.is_some()` is a different question by one frame and would have hidden a genuine `NoCanvas`. The wording diverges too — `⊗ Nothing to zoom to`, never `⚑ About your last edit` — because one slot for both speech acts would make a completed gesture and a refused one indistinguishable in the same place, which is worse than the trace-only state it replaced. **The ceiling-clamped region zoom is deliberately NOT worded**: it is a partial grant, the region is still framed centred, and the clamped scale is already stated by the zoom readout on the same frame — so a sentence would word a non-event. `Declined` is a narrower type than `ZoomOutcome` and *cannot represent a grant*, so no later edit can word it by accident. `app/status.rs` split a third time under R2, taking out the **narrator** (`app/status/notes.rs`) — the seam its own header already draws between narration and a fact about the operator's document |
| ✅ | **…and how it is reached was decided rather than left open** — 2026-08-14, under the operator's *match a drawing program/Acrobat/SolidWorks* instruction. **SolidWorks and Acrobat both reach zoom-to-selection by right-click**; only a drawing program binds a key (bare `3`, in its `1`–`6` zoom family). Two of three said menu, so `view.zoom_selection` joined the `canvas.object` context menu — least-destructive first, above Delete. **No chord was invented**: a drawing program's family is *unmodified digits*, this shell's manifest chords are `Ctrl`-modified by construction, and `Ctrl+1/2/3` are the mode selector `MODES_AND_PANELS.md` specifies, so transposing `3` onto `Ctrl+4` would match neither convention nor anyone's muscle memory. **Consequence, accepted deliberately:** a menu on an object implies a selection, so the decline sentence stays reachable only by the race in which bounds evaporate between the frame that drew the enabled control and the frame that applied it. That is the case an operator finds most confusing, so a race-only safety net is the right shape — the sentence is correct to be rare |

### Phase 4 — page display modes

| | |
|---|---|
| ✅ | **Continuous scroll**, and **Read defaults to it**. Single page stays the default everywhere else and is unchanged — the strip lays out one row for it, so its size, scroll range and centring margin are the same arithmetic they were, asserted as an equality rather than as an intention |
| ✅ | **Facing** and **facing-continuous**, cover page alone. Fit and the raster ceiling became per-*row*: a spread fits as a spread, and the ceiling is a minimum over the row's pages because a spread is two pixmaps rather than one |
| ✅ | **A continuous fit does not depend on where you scrolled to** — under a continuous mode the fit is taken over the document's tightest row, per axis; under Single and Facing it is the current row, which the operator chose. `page_index` is *derived* from the scroll in a continuous mode, so fitting the current row made the zoom depend on the scroll and the scroll depend on the zoom: a mixed-size document oscillated between `zoom=1.4773` and `zoom=0.9559` for as long as the wheel moved. `PROJECT_PLAN.md` R128 in a new place |
| ✅ | Per-document persistence of the choice, so a sheet set does not inherit a report's setting. A third store, `page-display.txt`, beside `layout.ron` and `recent.txt` — `recent.rs`'s own header had already refused to become one |
| ✅ | **Only visible pages rasterize**, one at a time, nearest the viewport centre first, bounded by a texel budget. Measured: a scroll across four pages of a 20-page document whose pages cost ~460 ms each spent **four** renders, none cancelled and none evicted |
| ✅ | **An undrawn page says so** — its real boundary, a fill that is visibly not paper, and a sentence naming the page and its state, centred in the part of the page on screen. Both the fill and the placement were corrected from a screenshot of a driven scroll after every test was green |

### Phase 5 — text editing

| | |
|---|---|
| ⬜ | **Alignment and rotation fixes** — right/centre/justified tails move the wrong way; rotated `Tm` is shifted along the wrong axis |
| ⬜ | **Live re-layout while typing** — the draft is currently ghost text in the wrong typeface at the wrong widths |
| ⬜ | **Reflow reachability** — three gates, one of which demands save-and-reopen *after* showing a correct-looking preview |
| ⬜ | **Multi-run editing** — the edit unit is one show-text operator, so a paragraph split across four `Tj` runs is four edits |

### Phase 6 — markup completeness

| | |
|---|---|
**★ The substrate comes first, and it does not exist.** This shell can place **no markup at all** today: the eight `markup.*` commands are registered and drawn, and every one falls through to `command-unimplemented`. `CanvasTool` has two variants and there is no `canvas/markup.rs`. So Phase 6 is *build the tool, then the kinds* — the six "engine-ready" rows below are blocked on our own substrate, not on pdfce.

| | |
|---|---|
| ✅ | **Markup tool substrate, and four kinds placing** — Rectangle, Ellipse, Arrow, Highlight. One `CanvasTool::Markup(MarkupKind)` carrying a kind rather than one variant per shape, so a tool that is two kinds at once is unrepresentable and the four ribbon controls behave as a radio with nothing enforcing it. Rubber-band preview, `Action::CommitMarkup`, an apply arm calling `EditSession::add_markup`. **A click with no drag places nothing** — the old shell dropped a 120×60 default box justified as "a placeholder the operator will resize", and there is no resize verb here, so that box could only be corrected by undo. Arrow keeps **raw** endpoints rather than a normalised rect, verified by driving a reversed drag and getting the same two page points in the opposite order — which a normalising implementation cannot produce |
| ✅ | **Drag origins are the button-down point** — `Response::drag_started()` fires only once egui has *decided* an interaction is a drag, by which time `interact_pointer_pos()` reports where the pointer has travelled to. Measured at **94 PDF points** of error on A1 at 0.21× zoom. The fix went into `PointerFrame::press_origin`, not into markup, because **the marquee and the move drag had it too**: a marquee that starts late encloses less than the operator drew round, and a move under-shoots by the same distance. Neither had ever been reported, because both fail by a plausible amount rather than a visible one |
| ✅ | **Polyline, polygon, ink** — 2026-08-14, three gesture families in one substrate. **Ink** is drag-shaped and reuses the existing path; **polyline and polygon are click-shaped** and get a live click and no drag from `press_kind`, in an early return beside the measure tools' — same shape, same reason. Ending follows `measure/circular.rs` exactly: **a double-click and a registered `markup.finish`, through one commit path**, because consistency with the tool that already solved this beats a marginally better third answer. `Geometry::{Band, Vertices, Strokes}` is **one enum on one** `Action::CommitMarkup` rather than three actions, so the CLI-equivalence claim keeps resting on one `spec()`. **Ink simplifies by Ramer–Douglas–Peucker at 0.5 pt, and the tolerance is derived rather than chosen**: RDP bounds deviation by ε, the pen is 2 pt wide, so ε = half the half-width keeps the simplified centreline strictly inside the stroke the raw trail would have drawn — a test asserts the pen and the tolerance stay tied. Measured 240 → 31 points at that tolerance, and `markup-commit … raw= kept=` carries both numbers because a build whose simplification did nothing emits an otherwise identical line |
| ✅ | **…and the ending disagreement is the second worked example of the reference-app rule** — a drawing program and SolidWorks both close a shape by clicking the first vertex; **Acrobat does not, and Acrobat won on applicability rather than head-count**: `/Polygon` closes back to `/Vertices[0]` by §12.5.6.13, so pdfce is in Acrobat's position and a click-the-first-vertex rule would author a duplicate vertex and a zero-length closing segment. SolidWorks' Escape-to-end was refused outright — in this shell Escape means *abandon*, and committing on the key an operator presses to say "no" is the least recoverable reading available |
| ✅ | **Underline, strikeout, squiggly** — 2026-08-14, the direct payoff of the text-selection gesture that unblocked them. **Select text, then press the control**: the selection is the operand, so there is no `CanvasTool` variant, no new gesture and no second text-range resolver — which is the same divergence `textsel` already refused Acrobat's `Alt`+rectangle over. Model taken from Acrobat *Reader*, which leads with select-then-mark; a drawing program and SolidWorks have no vote, neither having PDF text markup. The **wash is the preview** — literally the same boxes — so no second affordance was added, and `TextSelection` grew `page_quads` in the *same* walk that builds the canvas quads rather than inverting the projection at the authoring site, which on a `/Rotate 90` page would mirror the mark about the page centre. Gated on a new `selection.text` condition, published only for a live selection, so the control cannot be enabled while the press would decline. **Reachable in Review only** — see the row below |
| ✅ | **…and Edit reaches them too, since the Text tool landed** — the P3 tension is closed rather than recorded. With `view.tool_text` armed, Edit sweeps text and `selection.text` becomes true, so the three controls enable. **Observed, not argued**: `ui-verify`'s `text_tool_selects_and_marks_in_edit` drives Edit through dead control → arm tool → sweep → the *same* control now invoking → `add-text-markup epoch=1`, and then **retires the tool and proves the sweep stops working**. That last phase is the falsifier — every phase above it would also pass against a build that had simply deleted `takes_the_press`'s `!caps.edit_content` clause, which would have silently replaced the only content-selection gesture the product has |
| ⛔ | **Revision clouds** — table stakes for drawing markup, and not even on the old shell's deferred list. **Filed and accepted 2026-08-14, scheduled, not started.** `/BE` appears nowhere in `pdfce-core`, `MarkupSpec` is `#[non_exhaustive]`, and there is no verb taking a caller-built appearance — so all three routes were closed. Landing as `MarkupSpec::Cloud` **plus `Square { border_effect }`, and the rectangular cloud ships first**: drag-a-box-make-it-cloudy is the gesture, the free-form polygon is what people reach for second |
| ⛔ | **Note text** — markup cannot carry `/Contents`. **Filed and accepted 2026-08-14**, landing as `/Contents` + `/T` + `/M` **together**, on the argument that a note with no author reads as a broken panel rather than an absent field. `/M` is engine-stamped (a caller-supplied date is a caller-supplied lie); `/T` is optional and `None` omits the key — **no placeholder author is invented** |
| ⬜ | Style: **width and fill** *(colour works)* — both engine-ready |
| ⛔ | Style: **opacity** — `/CA` is never written. **Filed and answered 2026-08-14: write `/CA` alone, never `/ca` in the appearance stream.** The control must not be drawn until the renderer lands, because a control that visibly does nothing is not a partial feature (P3). The question uncovered a live viewer defect — see **`DEFECTS.md` D9** |

### Phase 7 — measure completeness

**★ The substrate landed 2026-08-14.** `measure_tool.rs` came across whole —
2,044 lines split into `canvas/measure/{pick,scale,state}.rs`, all 36 tests
carried, and **no engine API had moved**. The 12.M1 snap primitives came with
it as `canvas/snap.rs`. `CanvasTool` grew a `Measure(MeasureKind)` variant on
the same one-variant-carrying-a-kind argument markup settled.

| | |
|---|---|
| ✅ | **Linear ce dimension** — click A, click B, click where it sits. The third click **is** the commit: the old shell's Accept/Reject property bar is deliberately not carried across, because decision 024 retired *"a separate accept / reject box somewhere on the screen"* at the operator's instruction and `MODES_AND_PANELS.md` makes application-initiated floating default to **Never**. Three clicks is also what SolidWorks does, which is what *"make it work the way other programs do"* asks for; the corrective for a mis-placed dimension is undo, as it is for a markup. A live preview draws the constrained A→pointer segment while measuring and, once placing, the dimension itself through the **same** `dimension_preview_segments` a committed one is drawn from — so what you see is what commits |
| ✅ | **Two-line ce dimension** — pick two lines already on the drawing; `pick_line_in_page` resolves each click against the page's own geometry, so the shell and `pdfce-cli dimension-add` resolve the same click to the same line. Registered as `measure.two_line`, moving out of `PLANNED`. **Corrected 2026-08-14:** this row used to read *"the canvas gesture has no caller"*, false in five documents at once — the caller that was missing was **ours**, and it now exists |
| ✅ | **Escape is two rungs, not one** — a measure pick is a sequence of *clicks*, so there is no drag for claimant 1 to cancel, yet a dimension with point A taken and B not is unmistakably in flight. One Escape corrects a mis-aimed pick; a second puts the tool down. Without the split, one press would do both — decision 025's L1 violated in a new place |
| ✅ | **Radius / diameter** — armed 2026-08-14, and it is the one measure gesture with **two endings** rather than none. A click toggles an object into the fit set (`CircularPick`, the tool's own pick set — never `SelectionState`, which `CircularPick`'s docs forbid because a half-assembled fit is not a selection and would arm Delete over it); the Taubin best-fit re-runs live; and the operator says when the set is complete by **double-clicking on the canvas** or pressing **Measure ▸ Finish** (`measure.finish`). Both go through **one** commit path (`canvas::measure::circular::commit`) — two arms that each assembled a `DimensionKind` would agree the day they were written and diverge after, invisibly, because a circle fitted from the same points looks the same whichever code drew it. Neither ending is a floating accept box, so decision 024 stands. Finish is enabled on `measure.finishable` — the circular tool armed **and** a non-degenerate fit — because a Finish that is always live is a control that does nothing on almost every press. The picked objects are outlined and the fitted circle is previewed through `dimension_preview_segments`, the same function a committed dimension is drawn from; without both the tool has no feedback at all, since its output is an inference and its picks land on geometry already on the page |
| ✅ | **The measure preview draws in the right place** — found while arming the circle preview and fixed with it. `measure::preview` converted PDF user space through `viewer::pdf_space_to_canvas` and handed the result straight to `ui.painter()`. That lands in **canvas** space (page top-left origin, no zoom) and the painter speaks **screen**, so the snap indicator and the linear preview were drawn offset by wherever the page sat in the window and at 100 % whatever the magnification — invisible at zoom 1 with the page at the window origin, wrong everywhere else. `measure::page_to_screen` now does both hops, the second through `PageMapping::to_screen`, which is the same outward crossing `canvas::overlay` has always used. `HANDOFF.md` defect 4's shape exactly, and no unit test could see it: the picking was always right, only the drawing was wrong |
| ⛔ | **Set scale** — `ScalePick` and the back-calc through `preview_group_scale` are salvaged; the **dialog** is not. Drawing the reference line is half the gesture and the half that matters is being asked what the length is. Arming it would be a live tool with no outcome |
| ✅ | **Snapping** — the query is wired, so a pick lands on the geometry rather than near it. On a CAD sheet that is the difference between a dimension that measures a line and one that measures *close to* a line, which is worse than none because it is wrong by an amount nobody can see. `snap_candidates` is the **engine's** query, not a second one here; `PageMapping::snap_tolerance` sits beside its selection sibling so there is still exactly one place in `canvas/` that divides by zoom. **The indicator is drawn before the first pick**, which is the point of it — gating it on a gesture already in progress would show it everywhere except where it is needed. **One `Resolved` per frame** feeds both the marker and the click, so the point aimed at and the point committed are the same value rather than two derivations that agree until they don't. Alt refuses a snap for one pick, which is what makes the generous 10 px catch affordable. **Tab cycles candidates**, guarded on the armed tool rather than a mode, so focus navigation is untouched everywhere else |
| ✅ | **A derived candidate is confirmed, never assumed** — an inferred centerline takes two clicks: the first promotes, the second commits. The call site passed a constant `is_derived: false` until the query existed, which silently turned an inference into a commitment — rule 4's fuzzy-never-sneaky line, crossed by a placeholder argument |
| ⬜ | **The snap indicator has no colour yet** — `Overlays` is never installed by `pdfce-gui` (`grep Overlays crates/pdfce-gui/src` → zero hits), so `snap_indicator_tint` returns `None` on every frame and the marker falls back to the selection stroke. The theme wiring still owes an `Overlays` set beside `Theme::apply`, plus `assert_distinct` over `preview` vs `dimension_selected` per preset |
| ⬜ | **Area** and **Angular** — the two a takeoff needs |
| ⬜ | Count tool and a takeoff schedule |

| ✅ | **Two-row ribbon bands** — 2026-08-14, operator feedback: *"your ribbons are only one row. the mockup previews I was shown have two rows and seem less cluttered."* `mockups/ribbon.html` specifies it precisely — `.gcmds {flex-wrap:wrap; max-width:440px}` inside a `.band {min-height:86px}` — and the shipped `render_group` emitted a single `ui.horizontal`, so controls never wrapped. Now `GROUP_ROWS = 2` with a balancing wrap that minimises the *widest* row rather than filling greedily as the mockup does. **Measured at 1,100 px, one variable changed**: Markup overflow 3 groups → **2**, File 3 → **1**, the Shapes group **45 % narrower** (548.7 → 300.5 pt). The row count is a **constant, not a parameter** — per-group or per-tab would make the band content-driven again, which is R128 exactly; a constant makes *"same height on every tab"* true by construction, and that is asserted including for the case where every group is in the overflow menu. Three rows refused: another `control_height + gutter` off the canvas permanently, and a caption three rows below its top row stops reading as that row's label. **Icons untouched** — the mockup had none and was still preferred, so the staging was the request |
| ✅ | **…and the group padding the mockup specifies is now drawn** — controls sat *flush* against their group box and against the separators, measured at an inset of **0.0**. Now 6 pt each side, symmetric, plus 4 pt of band bottom padding so captions no longer sit on the seam with the dock below. **It cost zero width budget**: `plan::GROUP_PADDING` had been budgeting 6 pt/side that the renderer never drew, and its own doc comment said so — the planner was reserving space the renderer spent as an accidental margin. Overflow unchanged on both tabs, verified rather than assumed. ★ **The mockup's 13 px and the build's 6 pt are the same gap**: the mockup separates groups with a zero-width `border-right` (13+0+13 = 26) and the build with a real 14 pt `ui.separator()` (6+14+6 = 26, measured at exactly 26.0). Raising the constant to 13 would have made it 40 pt and cost 70 pt across File's five band groups — enough to push a group out, which is the regression the change existed to avoid |
| ⬜ | **…and the remaining overflow is not a layout problem** — Style and Comments still overflow at 1,100 px and **no row count can fix them**: they are one-item groups (a custom colour swatch; one command), so they have nothing to wrap. That is the Markup-tab taxonomy question — does Finish belong in Shapes, does Ink, is Shapes now two bands — and it is the operator's, not a defect |

### OCR — specified and unblocked by the operator, 2026-08-14

✅ **The licensing question is answered.** Operator, 2026-08-14: *"yes ship
that model in the mit repo with proper credit."* The **mechanism to carry that
credit now exists** — see the attribution row below — and what remains when
OCR lands is one line in `PAYLOAD_ASSET_DIRS`, one section copied from the
engine's `about.hbs`, and one `Attribution` entry. **The gate refuses the
first without the other two**, which is the property that makes "with proper
credit" enforced rather than remembered.
The engine can already recognise text end to end (`ocr::layer` writes the
invisible sandwich at render mode 3, the `ocrs` weights ship at 12,240,008 B)
and **no shell has a surface**. The engine also records that recognition
quality is **unproven**: its only test documents are vector PDFs that already
contain text. Settle both before building.

**The behaviour is now specified, so it does not have to be re-derived when
the blocker lifts:**

| | |
|---|---|
| ✅ | **Find offers OCR when there is no text to find** — the trigger is `readout == Empty` **AND** `!page_has_extractable_text()`, the second behind a short-circuit so it is never evaluated unless a search already came back empty. The falsifying test is the one that matters: `an_ordinary_empty_result_on_a_text_page_offers_nothing`. A build that offered on *any* zero-hit search is one character simpler, passes the positive test perfectly, and would put *"this page has no text on it"* under every mistyped part number |
| ✅ | **OCR in Read mode, saving to a new file** — `file.ocr` prompts for a destination and suggests `<stem>-recognised.pdf`, **never the source**. No mode is consulted and no `Capabilities` flag was added: the rule holds in every mode *by construction*, because OCR's bytes have nowhere to go but a new file |
| ✅ | **…and it lives on File ▸ Recognise, not Tools ▸ Recognise** — `RIBBON_IA.md` §5.7 specified Tools, and Tools is not in Read's tab list, so building to the specification would have broken the instruction. **Third instance of one pattern**, now a rule in §5.7: a command refused where the operator needs it means the *tab* is wrong. Giving Read the Tools tab was the alternative and was refused — it would hand a reading stance batch merge, split and font embedding |
| ⚠ | **★ The conventional DPI was the worst of five measured** — `OCR_DPI = 300` yielded **3.3 %** accuracy against `SW41177.pdf`'s own vector text as ground truth. Measured: 72 → 34.8 %, 100 → 20.0 %, **150 → 44.7 %**, 200 → 27.5 %, 300 → 3.3 %. Cause: `ocrs` resizes every image to its model's fixed input, so **pixel count governs, not resolution**. Now `TARGET_PIXELS = 8_400_000` clamped to 50–300 DPI, with the table in the doc comment and a test pinning that the benchmark sheet lands near 150 |
| ⚠ | **Recognition quality on real scans is still unproven, and the fixture says so** — there is **no scanned PDF in the tree**: 30 documents in `D:\Dev	emp\pdfce\` and one fixture, every one carrying text-showing operators. `fixtures/synthetic-image-only.pdf` is a raster with one `Do` and no text operator; it establishes **the plumbing** — detection of no-text, the Find offer, the recogniser running, the invisible layer at render mode 3, the text becoming findable — and **nothing about quality**, having no noise, skew, ringing or uneven lighting. That caveat is in the fixture's header, in the check's report lines, and here |
| ✅ | **What the operator is told about confidence** — `ocrs` scores nothing, so the dialog recognises, **discloses, and only then offers to save**; the disclosure has force because it can still be declined. One shell-owned sentence sits above the engine's own list: *"This recogniser reports no confidence score for any word, so nothing here has been checked — that is not the same as everything being right."* Tests forbid accuracy claims anywhere on the surface |

★ **Two observations on that second row, both of which change what has to be
built rather than merely how it is described.**

**First, it is currently vacuous — and that is a fact about today, not a
reason to ignore it.** This shell has exactly one save command,
`file.save_copy` ("Save a copy…"), and `text::commands`' own note explains
that the label is load-bearing: pdfce *never* overwrites the original unless
the operator picks it, because a button labelled `Save` would promise
in-place saving, "which cannot ship before autosave and crash recovery
exist." So every mode already behaves the way the instruction asks Read to
behave. **The rule becomes load-bearing the day in-place `Save` lands**, and
that is the day it must be honoured — which is why it is written down now,
against a command that does not yet exist.

**Second, the instruction generalises, and the general form is the better
rule.** Stated as *"OCR prompts Save as in Read"* it is one feature's special
case. Stated as **"Read may produce a new document; it may not modify this
one"** it covers OCR, and it also settles in advance every future capability
of the same shape — flatten, redact-apply, PDF/A convert, page export. It
sits alongside the two exceptions Read already carries (**form filling**, and
now **OCR**), and it explains why both are exceptions rather than
inconsistencies: neither changes the document the operator was given.

| ✅ | **An attribution surface for shipped assets** — 2026-08-14, built as OCR's prerequisite. `PROVENANCE.md` per asset directory, `about.toml`/`about.hbs` generating a **319,430-byte `THIRD_PARTY_LICENSES.md`** into the package, a **File ▸ About** dialog (`file.about`), and a `check-shipped-assets` gate ported from the engine with a **seven-check** self-test. Two surfaces because a GUI needs both: the file carries the licence *texts*, the dialog carries the *attribution*. CC-BY-SA-4.0's **BY** clause requires the notice reach the end user, not merely a reader of the source tree — that distinction is the engine checker's own reasoning and it is why a `PROVENANCE.md` alone was never enough |
| ⚠ | **★ …and building it found three third-party works already being redistributed with no notice at all** — a **pre-existing** gap, not one OCR introduced: the **14 Foxit CFF faces** (BSD-3-Clause, `include_bytes!` in `pdfce-render`), the **Adobe Core-14 AFM metrics** (APAFML) and the **Adobe Glyph List** (BSD-3-Clause), all compiled into the binary. They now appear in the notice and the About dialog. Worth stating plainly: the shell has been shipping them unattributed for its whole life, and nothing detected it until an unrelated feature required the mechanism that could |

### Phase 6/S6 — rendering

| | |
|---|---|
| ⛔ | **Deep zoom via `render_page_region`** — the API shipped, but per-viewport regions cost ~700 ms each on a dense sheet. **Blocked on the reusable parsed handle**, filed in `open/request_reusable_parsed_handle.md`. Without it this trades smooth pan for zoom range |
| ⬜ | **`MAX_ZOOM` from measured performance** — not from `f32` (sub-pixel accuracy holds to ~5,000×) and not from the pixmap guard |
| ❌ | ~~Tiled rendering~~ — **cancelled.** A 1×1 *point* region costs 691 ms; a 3×3 ring is a 9× regression. See `BENCHMARK.md` |

### Standing backlog — shell-only work

Exists in `pdfce-core` or `pdfce-cli`; needs a surface, not an engine.

| | |
|---|---|
| ⬜ | Attachments panel · page image export |
| ✅ | **A text tool for Edit** — 2026-08-14. `CanvasTool::Text`, armed by `view.tool_text` beside the hand tool in View ▸ Navigate. **The reference applications disagreed and the disagreement is the interesting part**: Acrobat and SolidWorks resolve text-versus-object *contextually inside one tool*; a drawing program uses a separate Text tool. A drawing program won, and **not on a head-count** — an object marquee over vector content is a surface Acrobat does not have at all, so its contextual answer is not an answer to this conflict. The deciding argument is concrete: a contextual press would make a marquee over a region containing text unpredictable, and that is the commonest gesture in Edit. The variant carries **nothing** where `Markup` and `Measure` each carry a kind — the only thing text needs to persist is that it is armed. It requires **no capability**: retiring it on entering Read would take away a tool that mode plainly permits, and retiring it on entering Edit would delete the feature on the frame the operator enters the mode it exists for |
| ⬜ | Imposition in the print dialog · insert blank page · push-button field creation |
| ⬜ | Script-driven-field census · unencrypted-wrapper warning |

### Not salvaged yet

Present in the old shell, not yet carried across. All are Class A or B in
`SALVAGE.md` and none is a rewrite.

| | |
|---|---|
| ✅ | **Print dialog** with live preview — split 2,022 → five files at the three questions it answers. Fixed on the way: stale device capabilities after a printer change, `/Rotate` ignored so a rotated page was planned portrait and rendered landscape, and a texture-name collision |
| 🔨 | **Measure tools** — **salvaged 2026-08-14**, whole: `canvas/measure/{pick,scale,state}.rs` + `canvas/snap.rs`, 45 tests carried, no engine API had moved. Linear, two-line **and radius/diameter place dimensions**, and the snap query is wired. `canvas/measure/circular.rs` joined them when the radius/diameter tool was armed — the one measure gesture that does not end itself, so the machinery for *saying when it is over* is a subject the other two have nothing corresponding to. Only the **scale model** is still salvaged-and-unreachable, and it waits on a dialog rather than on a decision |
| ⬜ | **Redaction** — mark, review, apply, with the true-removal proof that **exists only in the old shell** |
| 🔨 | **Forms** — **fill** ✅ (all three modes since 2026-08-14); create field, flatten and FDF/XFDF/CSV still ⬜. Filling found a genuine `pdfce-core` defect: `fill_refusal()` omits two of the three guards `fill_guards()` applies |
| ✅ | **Fill a field on the canvas** — click the widget on the page and type; Enter or clicking away commits **one** `FormEdit::FillText`, Escape abandons the draft without also ascending a selection rung. Check boxes toggle, radio widgets select *that widget's* on-state. **No `CanvasTool` variant**: a widget's `/Rect` is a region the file itself marks interactive, so a press inside it is unambiguous — markup needed a variant precisely because a drag on blank paper is not. An *unfocused* widget registers **no interactive rect**, so pans, marquees, hover and Ctrl+wheel over a field are untouched; only the focused field is a real `TextEdit`, and it therefore owns its own drags. The hit test takes **no tolerance** — a tolerance exists so a hairline can be hit, and form fields sit a point apart, so a 6 px catch radius would silently focus the neighbour of the field aimed at |
| ✅ | **What a fill inferred is in the status bar** — `applied_autosize` and `unencodable_chars` are the only two facts of a fill **not re-derivable from the saved document**: afterwards they look exactly like the author's decision. The Forms panel showed them, which sufficed while the panel was the only way to fill; canvas filling can happen in **Read mode with the panel closed**, so the bar — present in every mode — now carries them too. Keyed on the edit epoch, so any later edit or an undo retires the sentence with nothing having to remember to clear it, and asserted not to change the bar's height (R128) |
| ⬜ | **Highlight fillable fields** — a View ▸ Display toggle tinting widget rects, Acrobat-style. Today the *cursor* is the whole discovery mechanism, which is honest but weaker; it is also the only thing that would make an **undrawn** field discoverable |
| ⬜ | **Field list in tab order** — a **read-only**, per-page, widget-level view beside the fill list, which stays in `/AcroForm /Fields` order because that matches the printed form. It must report a page with no `/Tabs` as **absent** and must not translate that into a mode name: pdfce's roadmap records *"what Acrobat's Unspecified tab-order state mechanically denotes"* as **unsourced after two attempts**, so naming it would assert something nobody has been able to source |
| ⛔ | **Reordering tab navigation** — the operator asked for it; no verb can do it. None of `pdfce-core`'s 108 public `EditSession` verbs reorders `/Annots`, writes `/Tabs`, or writes a field ordering. Filed 2026-08-14; **blocked on their F4**, which is itself blocked on a spec dispatch — and they declined to build around the block, correctly, because the semantics are unsettled and a permutation verb would bake a wrong model into an undo entry. Three things are already agreed for the day it lands: refuse a non-permutation as `reorder_pages` does, one undo entry, and **disclose that paint order moved with it** — `/Annots` order is both. Note the request's own reasoning was an *extension* of their rule R104, whose stated scope is field **insertion**; the paint-order consequence is identical but the inference is ours |
| ⬜ | **Settings dialog** — the spec-ambiguity model, plus the new Render group |
| ✅ | **Icons** — **72 glyphs**, rasterized at physical pixel size, tinted from the theme. All **65 keys** named by commands resolve, asserted against the live registry. An unknown key draws a **visible slashed mark**, never a blank: the label fallback is decided upstream of the painter, so drawing nothing silently reproduces the blank boxes it exists to prevent |
| ✅ | **Every ribbon control is a glyph or a recorded refusal** — 2026-08-14. It was 47 named and 41 bare with **no rule behind which was which**, so a band drew pictures and words side by side and the ribbon read as half-finished because it was. Now **77 of 88 named, 11 refused**, each refusal argued at its own registration: `view.zoom_actual` because the icon spec argues against it by name, the five `view.render_*` because their labels *are* the control's content, `view.app_initiative` because every honest drawing of it pictures what its default forbids, and the three mode segments because the renderer draws text there and a key would be art nothing can draw. Three glyphs were redrawn after being rendered at real size — `reset-layout` read as an umbrella, `form-flatten` was indistinguishable from `download`, and `zoom-region`'s lens filled to a disc |
| ⬜ | **Text editing** — the whole tool |

---

## Not planned, and why

| | |
|---|---|
| ❌ | **A Home tab** — would mirror commands across tabs and re-create the Pass 47.1 defect |
| ❌ | **Automatic reflow on edit** — R75: reflow invents line breaks the file never stated. Make it reachable, not silent |
| ❌ | **Tiled rendering** — measured as a 9× regression |
| ❌ | **JavaScript execution** — standing refusal |
| ❌ | **Provisional styling on the canvas** — Rule 4. Disclosure lives off-canvas; a second rendering path for the same content drifts |
