# pdfcer GUI — roadmap

What is not yet built in this shell, the order it gets built in and the reason
for that order, and the scope questions that need the operator's ruling; read by
whoever picks up the next piece of work.

---

## Operator hold: only X requests (held by operator 2026-11-28)

Until a channel note from Ken lifts it, only open `X###` requests and what
they depend on are worked. Everything below, and every G/E item not needed by
an X request, is **held by operator 2026-11-28**: E069's remaining gaps and
the GUI cross-cutting matrix, G339, G340, refactors and new features.
Releases that carry X work and engine pin moves proceed as before.

## The current queue: O288, a release, then O289

Ken's list sets the order and replaces every other ordering in this file until
it is done. Each item's wording is its row in `OPERATOR_REQUESTS.md`.

1. **O288 (Batch 1), in order.** Item 1 first: an edit never blanks a page or
   thumbnail, never blocks the next input, re-renders only the pages it
   touched, and keeps its live preview until the committed render replaces it.
   Then markup and page shapes (with an audit of every tool's edit features),
   ce dimension units converted through the scale, choosing a group when adding
   a ce dimension, a new group copying a scale, horizontal and vertical ce
   dimensions, selecting a ce dimension by its text, keys during a text edit
   reaching only the caret, and a multi-line text block re-opening as one
   paragraph.
   **O290 item 1** (recognised text no longer written into the PDF) is
   taken straight after O288 item 1; its other items join Batch 2.
2. **A release** after the batch; the main session publishes.
3. **O289 (Batch 2), items 10 to 21.**

Engine gaps found on the way are filed as G requests, and the work continues
around them.

### O288 item 2's tool audit: what the shell can still build

The engine gaps it found were filed as G148–G161; the ones still open are in
`ENGINE_BACKLOG.md`. Every verb the pin has for them has a route and a driven
check. A pasted link's
`/QuadPoints` follow its `/Rect` through a shell workaround, filed as G186.

---

## Parked for the next version

Work on the next release is paused by the operator. When it resumes, this is
the build order. Each O row's wording is in `OPERATOR_REQUESTS.md`, each X
request's in the channel `INDEX.md`.

1. **O471–O473, ce dimension text.** O471 (`<DIM>` typed in the override box
   keeps the measurement live) is GUI-only, on the engine's `DIM_PLACEHOLDER`.
   O472 (multi-line ce dimension text) and O473 (a drafting-symbol palette)
   answer X127 and X128, which shipped after v0.190.0: `set_dimension_label`
   accepting a newline, `label_rect`, `caption_symbols::symbols` with
   `CaptionSymbol { ch, name }`, and `AuthoredDimension::undrawable` /
   `DimensionLabelChange::undrawable` with `can_draw`. **Needs the pin at
   v0.193.0 or later.**
2. **O474, callout editing:** move the tip, move, add or drop the knee, resize
   the box alone, set the line ending. Waits on X131.
3. **O475, live re-edit of a text box:** the canvas shows the retyped note as
   it will commit. GUI-only, through `EditSession::free_text_note_preview`,
   which is at the pin with no caller.
4. **O476, Ctrl+B / Ctrl+I / Ctrl+U in a text box:** today refused as
   `TextStyleRefusal::NewText`. Waits on X132 (per-range rich text written as
   `/RC`, `/DS` and appearance).
5. **The full-tool audit, 21 work packages**, in this order. Package 1 is a
   bug and goes first.
   1. **Bug: Format-tab colour and opacity fail on a text box, sticky note and
      stamp.** `set_markup_style` refuses them because the engine's markup
      spec has no `/FreeText` arm. Route by subtype to `set_text_annot_style`
      and `set_annot_opacity`, and hide the rows
      `MarkupStyleSupport::for_subtype` rejects.
   2. Format tab for ce dimensions.
   3. Format tab for form fields and links.
   4. Text box font, creation defaults and fit-to-text.
   5. Angular ce dimension drag.
   6. Linear ce dimension re-pick.
   7. Snaps: intersections, grid, an F3 master switch.
   8. Live preview in Properties and Format (a preview/commit split).
   9. Copy and paste style, Use as default, multi-select restyle.
   10. Context-menu completions.
   11. Keys.
   12. Shape creation defaults and grips.
   13. Comment surfaces: popup reply and status, flags, a comment summary.
   14. Ink tools: whole-stroke eraser, simplify, move a stroke.
   15. Stamps: a Fit row, a stamp from a page region, aspect lock.
   16. Page-text paragraph controls: built, published in `v0.5.0-dev.20270101.2` and driven off-screen (O492, OPEN). Line
       spacing for a paragraph on the page (`ReflowRequest::with_leading`),
       alignment and line spacing for added text (`AddTextRequest::with_alignment`
       and `with_leading`), and a typed paragraph width beside the drag grip.
       Line spacing keeps every line's words and left edge (engine
       `LineBreaks::Keep`, G364, consumed at v0.212.0; built and unreleased,
       driven off-screen on a release build by
       `the_ribbon_spaces_the_paragraph_at_the_caret`). What the engine still lacks for them is the
       *Filed requests for paragraph options on page text* section of
       `ENGINE_BACKLOG.md`.
   17. Vector paths and images on the Format tab.
   18. Form-field layout and creation completeness.
   19. Link and bookmark destinations.
   20. Pages, attachments, redaction and header/footer GUI parts, including
       a route to `paste_pages`, which has no caller.
   21. Measure extras: a measure-only readout, composed chain and baseline.

   The engine half of the audit is X133–X160 (listed in `ENGINE_BACKLOG.md`);
   a package that needs one builds its GUI-only part first and wires the rest
   when the reply lands.

---

## Harness: `title_bars_follow_the_theme` off-screen

It fails reliably off-screen (3 of 3 runs). The app traces `caption-theme dark=true windows=2` and the main window's caption goes dark, but the harness's OS enumeration finds one window where two are expected (the Settings viewport). Reading, unconfirmed: a harness blind spot under `--no-input` / off-screen, not an app defect. Confirm by enumerating windows on a visible run, then make the check count the viewport another way or SKIP with a named reason.

Three more checks the harness cannot yet drive: `print_draws_sharp_edges_at_print_resolution` finds no `print.edges` region; `print_shop` finds no `ribbon.item.view.skip_tiny_details`; `print_dialog_body_does_not_deadlock_its_scrollbars` has a dialog that does not open at viewport `-4200,-4200,1600,1000`. Also `reading_by_layout_layers_each_region_apart` needs a paddle-vl model and `ocr_models_set_default_and_remove_down_to_none` wants `ribbon.item.file.ocr`. Fix each in the harness, not the app, once confirmed on a visible run.

**Findings, 2026-12-12 (`--affected` sweep against the 9739c7bfa build):** the three print checks above skip identically on the previous release `v0.5.0-dev.20261210.2` driven as a control, so they predate O487. `ocr_models_set_default_and_remove_down_to_none` skips on a different cause: after *Remove all* there is no `ribbon.item.file.ocr` region although the ribbon declares it; fix the region, not the app. `reading_by_layout_layers_each_region_apart` skips only because the paddle-vl models are absent on this machine. `ocr_models_download_into_the_models_folder` fails on HTTP 403 from the upstream model host (engine-owned, G354, open in `ENGINE_BACKLOG.md`), not a harness fault. Re-driven with models beside the binary, 7 of the 10 OCR checks PASS.

The v0.212.0 sweep adds `ctrl_d_duplicates_a_part_of_a_placed_drawing`, which SKIPs because no mode region is drawn when it looks; run alone it PASSES, so the SKIP is a sweep-only timing fault.

Release `v0.5.0-dev.20261231.1` sweep: eight checks that name a missing surface SKIP on both that build and the one before, so they verify nothing: `print_draws_sharp_edges_at_print_resolution` and `print_shop` (above) plus `remove_metadata_writes_a_copy_without_the_items_ticked`, `removing_embedded_fonts_reaches_the_document`, `a_copied_picture_pastes_as_a_stamp_in_review`, `the_model_viewer_zooms_at_the_pointer_and_fills_the_screen`, `the_context_menu_gives_this_page_its_own_copy_of_a_shared_form`, `every_theme_preset_keeps_the_page_white`.

## Housekeeping left open by the crate cuts

- Two self-checks, the display-settings guard and the glyph-catalog test, do not scan the OCR, sign or 3D feature crates.
- `PROJECT_PLAN.md`'s fold-in copy list names the `pdfcer-gui*` crates, `native-window` and `native-clipboard` only; the repository's other crates (`command-remote`, `egui-shell`, `native-gl`, `native-mesh`, `native-pipe`, `pdfcer-android`, `pdfcer-remote`) are not in it. Decide for each whether it folds in, then fix the list.
- **Engineering debt: five crates excluded from `check-ui-strings` carry untagged strings** (`egui-shell` 51, `command-remote` 49, `native-mesh` 23, `pdfcer-remote` 11, `pdfcer-android` 8), some visible to the operator, such as `command-remote`'s consent prompt. Undecided: tag them, or keep the exclusion with a reason per crate (`tools/gates/workspace.{py,sh}` carry the written reasons). Re-count with `bash tools/gates/check-ui-strings.sh` before acting.
- **Second-level crate splits (O482).** The survey proposes 32 splits making 38 crates, in batches 0 to 5; batches 0, 1 and 2 and part of batch 3 are committed and published in `v0.5.0-dev.20270101.2` (14 product crates and five `ui-verify` families, then `pdfcer-gui-fieldprops`, `-protect`, `-modelfile`, `-markuptools`, `-render`, `-dialoghost`, `-clipboard` and `-objectclip`); left are B6 trust, B7 colourpick, B8 acrobat and M2 of batch 3, then batch 4 (M1, A11, A10 comments, B3, A12) and batch 5 (B10). The ranked table, the batch order and the reason each other crate stays whole are in `DESIGNS.md` "Second-level survey". Open until Ken closes O482.
- **Keep new capability out of the core crate (O482).** Gates built (`check-crate-size.py` counts code only; `check-core-placement.py` refuses feature code in the core). Feature crates now hold the form-field model, placement, XFA preview windows and the form canvas layer with the widget-turn grip, the form-field clipboard and the placement ghost (`pdfcer-gui-forms`), the Layers panel and verbs (`pdfcer-gui-layers`), the Bookmarks panel and verbs (`pdfcer-gui-bookmarks`, with the tree-drop geometry in `pdfcer-gui-treedrop`), the Document properties panel (`pdfcer-gui-docprops`), the file pickers (`pdfcer-gui-files`), the annotation edit and creation commands with the Comments panel and the text-annotation window and the canvas markup gestures (`pdfcer-gui-annots`), the optimisation, scan (OCR), redaction, signature, page-structure and export dialogs (`pdfcer-gui-optimize`, `-ocrdialog`, `-redact`, `-signdialog`, `-pages`, `-export`), the Pages and Objects panels, measure tools and ce dimensions, the on-canvas text editor, the Properties text, layer and highlight sections (`pdfcer-gui-textedit`, `-layers`, `-annots`), the Settings window (`pdfcer-gui-settings`), the Print dialog with its prepress windows (`pdfcer-gui-printdialog`), Protect (`pdfcer-gui-protect`), font embedding (`pdfcer-gui-optimize`), Insert image and the page-geometry verbs (`pdfcer-gui-objects`), the text-edit appliers (`pdfcer-gui-textedit`), the form-page, reorder and button-icon appliers (`pdfcer-gui-forms`), the document-hygiene verbs (`pdfcer-gui-docprops`) and the 3D viewer (model files in `pdfcer-gui-modelfile`, the form-field rows of Properties in `pdfcer-gui-fieldprops`). `pdfcer-gui` is 14,923 code lines, under its 40,000 goal (`python tools/gates/check-crate-size.py`). The ce-dimension verbs are in `pdfcer-gui-measure`, the OCR-layer verbs in `pdfcer-gui-ocrdialog`, prepress and the preflight fix in `pdfcer-gui-printdialog`, merge and extract in `pdfcer-gui-pages`, deskew in `pdfcer-gui-ocrdialog`, the shared edit funnel in `pdfcer-gui-funnel`, the sign, hand-sign, evidence and archive verbs in `pdfcer_gui_signdialog::verbs`, and attachments, 3D-model verbs and Insert 3D model in `pdfcer-gui-attachments` (glTF conversion in `pdfcer_gui_modelfile::gltf`). Document properties are in `pdfcer-gui-docprops` and the file pickers in `pdfcer-gui-files`. Preflight and netprint are in `pdfcer-gui-printdialog`, the Signatures panel in `pdfcer-gui-signdialog` and Compare in `pdfcer-gui-compare`. Rulers and guides are in `pdfcer-gui-measure`, the Fonts panel in `pdfcer-gui-docprops`, the New-document window in `pdfcer-gui-pages`, the Add-link window in `pdfcer-gui-annots`, `PageFracs` in `pdfcer_gui_foundation::pagefracs`, the Tags panel in `pdfcer-gui-tags` and the mixed-kind move in `pdfcer-gui-moves`. Redaction and annots (stamps, links, comparemark) have moved, with Import text, the Remove-metadata, OCR-models and stamp-collection windows and the output-preview proof section. Cross-document page moves, Running and dropped-PDF are in `pdfcer-gui-pages`; the password, render-diagnostics and unsaved-changes windows, the status-bar render notes and the dirty checks in `pdfcer-gui-shelldialogs`; web and file links, trusted sites and the Acrobat hand-over in `pdfcer-gui-outward`; the window-to-window link in `pdfcer-gui-siblings`. `tools/ui-verify` is split into a harness core and 19 check-family crates (O488). The remaining crating is ranked in `DESIGNS.md` "Stage 4 end point" and the reason each module stays is in "What stays, and why" there; Ken has said to crate everything that should be crated (O482): a piece doubtful enough to ask him about gets crated. `pdfcer-gui-base` is at 34,596, under its 40,000 goal, once the single-feature modules and wording (annotation pop-up, redaction region, document hygiene and security notes, delete and place wording, paint wording, document tabs and dropped files, render diagnostics, image and keep-text export, and the whole Find bar with its query and draft note, attachments clipboard, signature and hand-sign wording, deskew, OCR management, batch and split dialogs, button actions, anomalies, embed and unembed, stroke style, link editing, layers wording and layer membership, dropped-file and outward wording) moved to their feature crates; `text::commands` (to `pdfcer-gui-textedit`), `commentmodel` (to `pdfcer-gui-annots`) and prefs (the new `pdfcer-gui-prefs`, below base) have since moved; left are `panelfooter` (3 users) and the shared wording (needs a crate below base). `text::model3d` and `text::cardstatus` stay in base because `pdfcer-gui-3d` is an optional dependency of attachments and settings. Round 6 also moved ribbon tabs, command registers, dock persistence and cursor to `pdfcer-gui-chrome`, the cross-cutting doc generator to `pdfcer-gui-xcut`, and the measure models (`measure::{circpick, kind, pick, place, scale}`, the `text::tool` measure instructions) to `pdfcer-gui-measure`. After that, a seam in text selection on the canvas (history, overlay and shapes are tied into the app or the canvas) and `app/dispatch` arms as per-tab functions. To do: one scheduled extraction per release in `DESIGNS.md` Stage 4 order, and for `app/actions` the slice order in `DESIGNS.md` "The app's `actions` module: where each group goes"; the destination crate named in every agent brief. Argument and figures: `OPERATOR_REQUESTS.md` O482 and the crate-split section of `DESIGNS.md`. The canvas (`pdfcer-gui-canvas`, 17,544 code lines), the panels (`pdfcer-gui-panels`, 3,316) and the status bar (`pdfcer-gui-statusbar`, 1,257) are crates, and the base modules only the app consumed went to canvas, chrome, statusbar and outward (`DESIGNS.md` "Stage 4 end point", items 1 to 6 done or closed with a reason; no clipboard crate, because the clipboard cluster is cyclic with base wording). Items 7 and 8 are built: `shell::manifest` and the View tab are in `pdfcer-gui-chrome` (2,834), the ribbon bands and tool status in `pdfcer-gui-bands` (1,127), the clipboard bodies (`ospaste`, `clipboard`, `snapshotclip`) in `pdfcer-gui-clipverbs` (964) and the format bodies (`textformat`, `format`) in `pdfcer-gui-formatverbs` (723); callers name the real crates, no forwarders. Not yet driven in the running program: the bands, the tool-status strip, the clipboard commands and the format commands must be driven through ui-verify before the next release (run `cargo build` after any `cargo test`, since `test-hooks` can leave an exe that reads the fake clipboard). Open under O482: whether a crate made so far divides again along a logical seam (Ken, 2026-12-31); the survey is running and nothing is decided. Harness debt, in progress: the five-crate `cargo test -p` command fails to compile in `pdfcer-gui-objects` `actions/picture.rs` because the `svg-import` feature reaches base by feature unification and objects' match arms do not cover it.

## The 3D viewer on the graphics card: what is still drawn in software

The card draws every pass the engine publishes: faces, lines and points, the
emissive repeat, the key light's map, lamp cube maps, extra directional
casters, see-through casters and ambient occlusion. It declines a frame
(`pdfcer_gui_3d::model3d::gpu::declined`) only for points wider than the driver
draws (`ProcessorReason::WidePoints`), which the processor draws and the
line under the picture says. No fixture carries such points, so that path is
not driven.

## How the order is chosen

Order by what the operator reaches for, never by what most recently arrived in
the engine channel. The engine's replies are an input to *how* a thing gets
built; they are never an input to *which* thing gets built next. Among items the
operator weights equally, cheapest first — a shipped small thing is worth more
than a scheduled large one.

Two consequences decide sequencing more often than cost does:

- **A capability's presence is expressed by registering its command.** A ribbon
  item naming an unregistered command is dropped from the merged manifest with a
  `CapabilityAbsent` skip; it is never drawn inert. "Build the surface now and
  wire it later" is therefore not an available ordering.
- **An unavailable capability renders nothing.** Greying is reserved for a
  *temporarily* unavailable capability and is always explained on hover. Several
  items below are blocked on a **consumer** rather than on a condition: flipping
  a manifest condition to reveal a control over a code path that does not exist
  is exactly what that rule prevents.

Three registers divide the work between them, and duplicating a row across two
of them is how they drift apart:

| Register | Holds |
|---|---|
| `RESUME.md` | which operator request is next, in the operator's order |
| `FEATURES.md` | row-level status for every shipped and planned capability |
| this document | what remains, grouped by what it waits for, and the open scope questions |

---

## A standing rule this investigation earned

**Every GUI change needs a verification that drives the running binary,
not only a test that passes.**

`docs/modules/ui-verify-core/lib.md` cites this section by name, because the rule is the
reason that crate exists. Two defects were invisible to a fully green test suite
and obvious within thirty seconds of using the application:

- **The Delete key.** The only test of the keyboard collector built a bare
  `egui::Context` with no widgets, so the focused-widget condition that breaks
  the real application could not occur in the harness.
- **Invisible headings.** Two theme tests sat adjacent to the bug and neither
  measured a rendered foreground/background pair. A screenshot audit separately
  found **two ribbon groups rendering with no caption at all** — caught by a
  screenshot, not by a test.

Those are the two findings that justified building the harness. It launches the
release binary, opens a fixture, drives a scripted sequence through the OS,
captures the window, and asserts on both the `PDFCER_DIAG` trace and the pixels.
The smallest useful set it started from, and which `delete_key` (`tools/ui-verify-objects`) and
`ribbon_captions` and `settings_headings` (`tools/ui-verify-shell`) still carry as
its founding three:

1. Click an object on the canvas, assert selection non-empty, press Delete,
   assert the object count dropped — through the real event loop.
2. Screenshot each ribbon tab and assert every group has a caption whose
   rendered contrast against its background exceeds a threshold.
3. Screenshot the Settings dialog and assert the same for every section
   heading.

The suite is far larger now; `tools/ui-verify/src/checks/roster.rs` is the list and
the additions are this same rule applied to each new surface as it lands. A
capability with no check that drives it is not done.

---

## The phase numbers the source cites

Module headers across both crates cite this document by phase number, and
several quote a row's own words. The work is built; the numbers are live
identifiers, so they are kept here with what they named.

| Cited as | What it named | State |
|---|---|---|
| Phase 1 | Make selection mean something — context menus first, then the selection model below | built |
| 1.2 | *"move and resize anything carrying a `/Rect`"* (`FEATURES.md:208`) — markup, form widgets, redaction marks, links and ce dimensions unblocked by one row | built, and extended to content-stream objects |
| 1.3 | *"Eight handles plus move, per the convention every drawing tool shares."* | built |
| Phase 2 | Rebuild the ribbon — seven tabs, specified in `RIBBON_IA.md`. Its rules stand: P1a (the quick-access toolbar and status bar are shortcut surfaces), P2 (the ribbon picks the activity, the sidebar holds its controls), **P3 (no placeholders)**, P4 (mandatory group captions), P5 (nothing floats over the canvas) | built |
| Phase 3 | Viewer conventions — cursor-anchored zoom, **3.2** a hand tool and space-to-pan, **3.3** an editable page-number box (*"Reaching page 37 of 42 currently means the thumbnail rail or 36 keystrokes."*), zoom to selection and to a marquee region, a recent-files list, a persisted dock layout, a thumbnail rail that reflows to a grid | built |
| Phase 4 | Page display modes — single stays the default; continuous, facing and facing-continuous are chosen on View and remembered per document. **4.3** is scroll-driven current-page tracking: greatest visible area wins, lowest index breaks a tie, and a press outranks the scroll | built |
| Phase 5 | Text editing — see *Text editing* below for what is left of it | partly built |

---

## Rules that decide what gets written next

These govern how the program behaves. They are here because an engineer who does
not know them writes something that compiles, passes, and is wrong.

### Index stability across edits

Two families of edit, two behaviours. Mixing them up corrupts a document
silently, because the next gesture edits a different object than the one on
screen.

| Family | Members | What it does to indices |
|---|---|---|
| `move_*` | `move_object`, `move_objects`, `move_subpath`, `move_node`, `move_nodes`, `move_handle` | Rewrites operator **operands** in place. Nothing renumbers, so a held index still names the same object afterwards. |
| `delete_*` | `delete_object`, `delete_objects`, `delete_subpath`, `delete_node`, `delete_text_run` | Excises byte **spans**. Everything after the excision renumbers, so every held index is stale the moment the call returns. |

After a delete, remap held indices through
`pdfcer_core::vector::remap_index_after_delete`. It answers `None` for *it is
gone* and never a different object's index, and it handles unsorted and
duplicated input. Carrying an index across a delete without it is the defect.

### Selection is identity, not position

The operator's requirement, in force: *"if I select a node or something for a
tool, I should be able to pan and zoom out without losing my first selection."*

> **Navigation is not an edit. Panning, zooming, changing fit mode, rotating the
> view, switching page-display mode and changing ribbon tab must never alter the
> selection.**

Selection is held as page, object index, sub-path and node — never as a point or
a rectangle. From that:

- **Navigation does not clear it.** A page change, a zoom, a scroll and a
  re-render all leave it intact.
- **A completed click on empty space clears it; a press does not.** A press that
  becomes a drag is a marquee or a move, and clearing on press makes both
  gestures begin by destroying their own operand.
- **Identity is re-resolved, not discarded, when the page is decomposed again**
  after an edit. Discarding it is what makes a selection appear to evaporate for
  no reason the operator can see.

### Coordinate spaces

PDF user space is y-**up**. Image space and screen space are y-**down**. Every
conversion between them is a place a sign error hides, and a sign error in a hit
test reads as *the click missed*.

Hit-test and snap `tolerance` is a radius in **page** space, not in pixels. It
has to be derived from a pixel slop at the current zoom, or deep zoom gets a
tolerance the size of a room.

### Whole-page rendering is the default, and tiling is refused

The canvas rasterises a whole page. A generation counter plus a settle debounce
abandons superseded renders mid-flight, so a rapid run of zoom steps starts a
generation per step and completes exactly one — the last — while the operator
sees the previous texture linearly scaled. That is why zoom and pan feel the way
they do; it is cheaper than a tile cache rather than a compromise against one.

Tiling is **cancelled**, on measurement rather than on taste: the cost of a
region render is almost entirely area-independent, so a one-point region costs
about what a hundred-thousand-pixel region costs, and a three-by-three ring is a
ninefold regression. Deep zoom is served instead by **one region per viewport**
— `pdfcer_render::render_page_region`, called from
`crates/pdfcer-gui-render/src/renderworker.rs` — with a whole-page-to-region
crossover. Tiling survives only as a way to bound memory on an enormous
viewport, never to save time.

The interpretation floor cannot be parallelised: a content stream is a state
machine where the save and restore operators, the transform, colour and clip all
accumulate, so an operator cannot be interpreted without the state every
operator before it left behind. Driving several region calls across cores
multiplies that floor instead of dividing it.

### Reflow stays operator-invoked

Automatic re-wrap on edit invents line breaks the file never stated. Reflow is
made *reachable*, never silent.

### Applied content renders exactly as saved content will render

Fuzzy, never sneaky. Nothing provisional is painted on the canvas; disclosure
lives off-canvas — the status line, a results panel, a report, a properties
field. A pre-commit affordance that is *the cursor* is welcome and is not an
exception to this.

### Never write a bare "dimension"

A *ce dimension* is one pdfcer authors. A *pdf dimension* is CAD-exported page
content pdfcer reads and must not silently alter. A sentence that says only
"dimension" is ambiguous in the one place the ambiguity is expensive.

### `egui-shell` never learns what a PDF is

The shell crate owns the ribbon, the dock, modes, layout persistence, the theme
and the command registry, and knows nothing about documents. Anything that has
to know what a page is belongs in `pdfcer-gui`.

---

## Text editing — the largest remaining block

Fixtures first, then the shell-side work, then the engine-blocked items: the
engine-blocked items cannot start, and the fixtures decide whether any of the
rest can be believed.

### Fixtures, before anything else here

The generated text fixtures are single-run by construction: one show operator
per line, real space glyphs, uniform font and uniform size
(`tools/gen-reflow-fixture.py`, `tools/gen-textedit-fixtures.py`). Every
condition that fails in the field is absent. Add a multi-run paragraph, mixed
sizes within one block, rotated text, and words separated by positioning rather
than by space glyphs — first, so the work below has something to fail against.

### Reflow reachability

Reflow re-wraps a block to the block's own extent, at an alignment inferred from
glyph positions, with leading taken from the block's own median baseline gap.
The engine's reflow request carries a wrap width, an alignment and a leading
override, and this shell passes none of the three — it supplies only the page
crop box, which is what buys the *your paragraph now ends below the bottom of
the sheet* disclosure. Exposing any of the three is shell-only work; whether to
is an open question below.

Two refusals remain, and both are the engine's:

| Refusal | What it takes to lift |
|---|---|
| A word boundary realised as a derived word space rather than as a real space glyph is not a break opportunity, so CAD output that positions words with text-positioning offsets presents one unbreakable word and nothing wraps | tokenisation in the engine's reflow planner |
| The font resource and the text matrix must be uniform across the block | relaxing the uniformity checks in the engine's reflow applier |

The shell's half is already done: every engine-side refusal is worded **after**
the attempt, from the engine's own discriminant, never forecast. A shell-side
pre-flight guard over the same model is refused on principle — two predicates
over one model is the shape that ships silent disagreement, and no test of
either can see them disagree.

### Cross-run editing — blocked on the engine

An edit request pins to one show-text operator, and a text array is one
operator, so a paragraph split across several runs must be edited run by run.
**This is not silently disabled**: a caret landing where two runs meet refuses
*in a sentence*, on the status bar, naming what to do instead.

Lifting it needs a multi-run edit request in the engine that groups runs into a
line or a block and re-emits them as a set. It is the correct end state and the
most expensive item in this document. How much of it to build is an open
question below.

---

## Measure — the takeoff set

The ce dimension group model — named groups carrying a shared scale and a drafting
standard — is the differentiator here, and nothing below should dilute it.

| Item | What it waits for |
|---|---|
| **Count tool and takeoff schedule** | X139: counted symbols in a group, a running total and a takeoff schedule of every group's quantities. The larger remaining takeoff item. |
| **Aligned** | Nothing. It is a *constraint* on a linear pick rather than a tool, so it belongs on a property control and not as another armable kind. |

---

## Rendering — what remains, in priority order

1. **A display list, built once and replayed at any scale** — engine side. A
   zoom change currently re-walks every operator on the page although only the
   transform moved; replaying a display list turns a zoom re-render into fill
   alone. It is a larger win than more cores, it applies at every zoom, and it
   composes with parallel fill.
2. **A reusable parsed handle** — engine side, and **deep zoom via per-viewport
   regions should not start before it is scheduled**. Without it, second and
   subsequent renders of a page pay full parse cost, and switching to regions
   trades the smooth pan the operator values for a gesture-length stall.
3. **A thread pool for thumbnails and adjacent-page prerender** — shell side,
   and it needs no interpreter change. Pages are independent; the render worker
   is single-slot by design and a pool is a different structure beside it.
   Adjacent-page prerender is cheap, independent of render strategy, and makes
   paging through a sheet set feel instant.
4. **Find off the dispatch path** — shell side. Find cancels the render worker
   and then runs the whole-document scan synchronously in dispatch
   (`crates/pdfcer-gui-find/src/lib.rs`). On a large document that is a visible
   stall, and it has nothing to do with rasterisation.
5. **A maximum zoom derived from measured performance** — not from `f32`
   numerics (the page mapping is `f64`, and region pictures are placed through
   the engine's `f64` geometry), and not from the pixmap allocation guard.
6. **Anchor decimation for ink annotations** — every point of every stroke is an
   anchor today, so a dense stroke makes node-grab the hot spot. It resurfaces
   as selection gets richer.

Two controls that were once proposed here now exist as preferences: a
raster-scale quality multiplier, and the zoom settle delay. Three others do not
exist and are not merely unbuilt — a render-strategy radio has no tiled path to
select, an antialias control has no engine knob to turn, and a floating-panel
setting has no floating mode in the dock.

Processes are not on this list. They buy crash isolation, not speed: this is one
binary, threads share memory for free, and processes would ship a
multi-megabyte pixmap across a pipe per render.

---

## Reached and not wired (engine v0.210.0 and after)

None is an operator request; each is a row in `ENGINE_BACKLOG.md`, in this order of reach:

1. **Supplying the password to a file that opened keyless** — shell side. `file.unlock` appears only when edit rights are withheld, so a file whose password protects only its attachments has no way to be unlocked after opening.
2. **Multi-page render** (Cargo feature `parallel`) — natural homes are image export, visual compare and remove-white-margins; memory grows with threads.
3. **Tolerant page-tree reading** — the loader half is reached; the page-tree half is not.

4. **A larger stack for the render workers** — so a page nested deeper than 2 MiB allows is drawn whole; measure the memory first.
5. **Page pictures reuse their memory** — the engine's picture pool belongs to the thread that renders; it needs a render thread that stays alive and a way to send pictures back to it (`pdfcer-gui-render`'s worker starts a thread per render).

## Reached at engine v0.209.0

Detail: `ENGINE_BACKLOG.md` "Engine arrivals at v0.209.0".

1. **A form field's opacity (G360).** `open/done_G360_CONSUMED.md` is written. `a_fields_opacity_row_writes_it` passes in the release sweep. A comment's or mark's opacity and a field's give their reasons in one shared sentence (`pdfcer_gui_foundation::text::opacitynote`).
2. **Deep-zoom pointer and overlay drift (X195, O490).** A region picture is placed through the engine's `f64` `RegionGeometry::device_to_page`; pointer, handle and overlay mapping stay on the shell's own `f64` `PageMapping`, because they must answer before any picture exists, and a test holds the two within half a pixel of each other. `a_handle_grabbed_off_centre_does_not_jump` passes in the sweep and `the_picture_stays_under_its_marks_at_deep_zoom` passes alone, where the engine v0.208.0 build fails it. `done_X195_CONSUMED.md` is written. Ken has not yet judged the drift on his own screen (O490 open). Known limits: a poster sheet with cut marks or a label rounds to the nearest whole pixel; the ce dimension preview, the vector outline preview and extracted glyph positions are still `f32` at the engine (G361, open).
3. **Render limits.** `a_low_page_limit_empties_the_page` passes. Settings ▸ Slow or incomplete pages: nine limits and a master switch, reaching the page, thumbnails, print, export and snapshot; the render notes name all nine, and a saved `off` is honoured everywhere (G362, consumed at v0.210.0).
4. **The UI thread declares its stack, and two load repairs have sentences.** Built, not driven.
5. **No shading at the page's edges (O491).** Built and published in `v0.5.0-dev.20270101.1`; `the_page_is_not_shaded_at_the_views_edges` passes on the packaged exe. Dialog lists keep the fade, where floating bars hide until hover. No full `--affected` sweep followed it. Only Ken closes the row.

## Explicitly not on this roadmap

Named so the omissions read as decisions rather than oversights.

| Not doing | Why |
|---|---|
| **A Home tab** | It would mirror commands across tabs. The quick-access toolbar and the status bar carry the shortcut role instead, which is where undo and redo live. |
| **Automatic reflow on edit** | Reflow would invent line breaks the file never stated. Make it reachable, not silent. |
| **Tiled rendering** | Cancelled on measurement: region cost is area-independent, so a tile ring is a regression rather than a win. |
| **JavaScript execution** | Standing refusal. Detection is a different thing and ships: a document that would reach outside itself says so on open, off-canvas. |
| **Provisional styling painted on the canvas** | The canvas shows what the saved file will show. Disclosure goes off-canvas. |
| **i18n and CJK chrome coverage** | English-only, no locale detection. A real ceiling on adoption, not a defect, and not this year's work. |

---

## Open questions

Each needs an operator ruling. Each names what it blocks.

**Should a reader-visible annotation opacity be painted over its appearance stream?** The engine offers `AnnotationOpacity::OverAppearanceStream`, which applies an annotation's `/CA` over the appearance stream. It departs from the standard: a reader that follows the standard ignores `/CA` there, so the page would look different in pdfcer than in that reader. The screen keeps the standard behaviour and the render notes say when an opacity is not applied. *Blocks:* a Settings control for `RenderOptions::annotation_opacity`, nothing else.

**Do you want "forget a trusted site" and "forget the 3D trust setting" in the trust settings?** `Trust::forget_site` and `Trust::forget_3d` were deleted as uncalled when prefs was crated, so no surface reached them. If you want either, it is new work (a Settings control plus the verb); it blocks nothing now.

**Is the OCR text-layer editor a fourth mode, or a state inside Edit?** He asked
for *"a mode to do this"* (O226), and the Read/Review/Edit selector is settled
in `MODES_AND_PANELS.md` — which is a document this project does not improvise
around. Two readings, and they build differently:

- **A state inside Edit**, entered from a command, which turns on the split, the
  slider and the overlay together. The settled selector is untouched; the
  product class supports this reading, since Acrobat reaches scanned-text
  correction from inside its editing posture rather than from a peer of it. My
  recommendation, and the cheaper build.
- **A fourth peer**, which is the literal reading of what he said and is
  defensible — the working posture really is different, and a peer gets its own
  ribbon tab rather than crowding Edit's.

*Blocks:* where the command is registered and whether `MODES_AND_PANELS.md` is
amended. **It does not block the design** — the split, the sync rule, the
overlay and merge/split are identical either way, and are argued in
`DESIGNS.md`. Build those first and place the entry point last.

**Document comparison — build it, or rule it out of scope?** Closed: **built**
(O326). Tools ▸ Compare ▸ Compare documents… compares the open document with
an older version through the engine, by text and by appearance, lists the
changes in the Compare panel, jumps to one on click and marks them as comments.
It is a panel, not a view mode.

**Phone panel row scrolling (O479).** The row of docked panels under the phone app bar does not scroll to reveal a panel opened from a menu when its label is off-screen. The sheet opens; only the row's highlight is out of sight.

**Android Print window (O480).** Built; awaiting Ken on a phone. Left to do: drive the Print window on the Android emulator and a phone.

**Android scroll feel (O481).** Published in `v0.5.0-dev.20261209.2` (`pdfcer-gui-touch`); flicks measured on the emulator at about 28 ms a frame. Awaiting Ken's close; he has tried it on a phone ("It works!"). Left to do: drive zoomed panning and pinch on a touch screen; the glide-length setting he asked for is O483.

**Phone scope: decided by Ken, 2026-12-12: the APK carries everything** (O487). It carries every decoder that draws page content (JPEG 2000, JPEG XL) and 3D models; OCR (`ocrs`, `ocrcer`, `paddle`, `ocr-vl`), signing, timestamp, model-download, `ipps`, `svg-import` and `jxl-write` are turned on in the APK build, and every single-file and folder pick on Android has an async route with a Cancel row (crate `pdfcer-gui-filedialog`); built, not yet released or driven on a phone. The cost is APK size and phone memory for the OCR models. *Blocks:* Ken driving it on a phone.

**How much of cross-run text editing?** Is *edit one run at a time, refused in a
sentence when the caret lands on a seam* an acceptable resting state for another
year, or is this the thing that has to be right? *Blocks:* whether a multi-run
edit request is filed with the engine and scheduled at all, and therefore
everything else about multi-run editing.

**Which scale does a ce-dimension tolerance apply to?** A dimension group carries
a shared scale and a drafting standard; a tolerance stated in drawing units and
one stated in page units differ by that scale, and the wrong choice prints a
plausible number. *Blocks:* tolerance authoring in the dimension-group editor.

**A float window carried home covers the compass it is being aimed with.** The
window follows the pointer, and the five-zone compass is drawn in the main
window underneath it, so the operator aims at a target they can see only at its
edges. The drop still resolves and still lands — this costs confidence, not
correctness. The product class answers it two ways: a translucent dragged
window, or an always-on-top guide overlay the dragged window cannot cover. The
second is the stronger offer and the larger build, because the compass then has
to be drawn into a viewport of its own rather than the one the dock is laid out
in. *Blocks:* nothing — the gesture ships without it; what it decides is
whether the shell grows a third window kind.
