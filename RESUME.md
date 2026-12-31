# RESUME

The first file a session reads: what this program is, how to measure its state,
what to build next, and the traps that cost a session if they are rediscovered.

## What this is

A replacement GUI for the `pdfcer` PDF engine. `crates/pdfcer-gui` is the app
wiring (command dispatch, the frame loop, windows); the feature crates
(`crates/pdfcer-gui-*`, among them `pdfcer-gui-canvas`, the page canvas with its
render cards) sit under it; `crates/pdfcer-gui-base` holds the modules beneath
them that reference nothing above them, so cargo's no-cycles rule is what keeps
them down there;
`crates/egui-shell` carries the ribbon, dock, modes and command registry and
never learns what a PDF is; two platform crates and the driving harness
`tools/ui-verify` (a wiring-only bin over `ui-verify-core`, `ui-verify-pixels` and 19 family crates) complete the workspace. The engine is a **branch** git
dependency on `D:\Dev\pdfcer`, linked statically, so the binary already carries
it and there is no integration step. **That tree is read-only from here**:
engine work is filed into `D:\Dev\FeatureRequests\pdfce_FeatureRequests\open\`
and lands there as its own Pass; the channel answers within the hour.

`DEVELOPING.md` holds layout, build, packaging, the standing rules R1-R9, the
documentation standard and an index of every document here; `FEATURES.md` says
what an operator can reach in a real build; `D:\Dev\pdfcer\docs\core-api\index.md`
says what to call and in what order; `D:/dev/rag/egui/` holds this codebase's
egui findings, read before touching the dock or the canvas rect.

## State, as measured

Every figure has a command; run it rather than quote this file. Never carry a
count across a commit that touched a `.rs`, and never carry a NAME without
grepping it — a count only goes stale, a name can be born false.

| What | Command | What the command alone will not tell you |
|---|---|---|
| Engine pin | `grep -m1 -oE 'pdfcer\?branch=main#[0-9a-f]+' Cargo.lock` | `92a14605` (engine tag `v0.209.0`; that tag is on the engine's `origin/main`, not its local `main`, so move the pin with `--precise` and package with `--no-update`: `DEVELOPING.md` §1). Every engine crate is a root `[workspace.dependencies]` entry on the same url and branch, so one sha covers all 63 lock entries. The engine removed every `pdfcer_core` re-export (G356) and, at `v0.207.0`, the `pdfcer_core::vector`, `::pageops` and `::formclip` facades; `python tools/gates/check-core-reexports.py` passes, and still refuses every path in `tools/gates/core-facades-going.txt` (X166: 0 uses of 383). `pdfcer_core::edit::region` is still private at `v0.207.0`, so `extract_region` goes through `pdfcer_region`. `check-engine-api-drift` reads the root manifest's workspace dependencies and every member's own manifest, and its snapshot (baseline `92a14605`) carries 381 written exemptions (`grep -c '^exempt ' tools/gates/engine-api-snapshot.txt`). Consumed at v0.207.0: G356 (ack), G357; wired the keyless-open and keyless-save notes (`pdfcer_gui_privacy::keyless`) and `Diagnostics::glyphs_missing_from_substitute`. Consumed at v0.208.0: G358 (`CjkFaces` attached in `pdfcer_gui_foundation::machine::lend`; the Fonts panel lists the report), G359 (one render-notes line), X193, the opacity outcome (`annotations_opacity_not_applied`, `AnnotOpacityChange::appearance`); X192 is engine-internal; X194 fixed in the GUI. `AnnotationOpacity::OverAppearanceStream` is not wired and awaits Ken. Built at v0.209.0, not driven: the nine render limits in Settings (`pdfcer_gui_foundation::renderlimits`), G360 (a field's opacity is drawn; `WidgetEditOutcome::opacity_appearance`), X195's engine half (`RegionGeometry::device_to_page` places region pictures; the raster scale stops at `MAX_GUARANTEED_REGION_SCALE`), the two new load repairs, and the UI thread's declared stack (`pdfcer_gui::declare_ui_thread_stack`). The whole-workspace test and `run-all.sh` results for this pin are in the state paragraph under *Do next*; no ui-verify result exists for it yet. Filed at this pin and open: G361 (three engine results are still `f32` at deep zoom) and G362 (a saved `render_limits = off` is undone by the CLI, and two limits leave no note). Wanted, not wired: the picture-edges choice (`ImageEdges`), `TextStrokeWidth` and larger worker stacks. |
| Engine HEAD | `git -C /d/Dev/pdfcer log --oneline -1 main` | The question is never whether the two shas MATCH — it is whether CODE has landed since the pin, because only that can falsify a sentence beginning *"the engine cannot"*. `git -C /d/Dev/pdfcer diff --stat <pin>..main -- '*.rs'` is the test; empty means such a sentence may be written. Read this log in the same breath as listing `open/`: a delivery has arrived here as a commit before it arrived as a reply three times |
| Engine version | `grep -A1 'name = "pdfcer-core"' Cargo.lock` | — |
| Last release | `git fetch --tags origin && gh api repos/KenM76/pdfcer-gui/releases/latest` | **Fetch first.** `gh release create` tags on the REMOTE, so `git describe` in an unfetched tree answers with an older tag and reports a commits-unreleased count wrong by a factor. Read every field back out of the API rather than inferring it from the flags passed in, and check the local zip's byte count against the asset's — agreement to the unit is the cheapest proof the upload is the file and not a truncation. The binary's own stamp and `published_at` sit twelve to twenty minutes apart on every release; label which clock |
| Which slot he runs | `grep -H '^Shell:' /c/Users/Ken/OneDrive/pdfcer-gui{1,2}/BUILD-INFO*.txt` | **The slot name carries no version and the rotation alternates**, so the newer slot is 1 on one release and 2 on the next. Never carry "the slot he runs" forward in prose — a paragraph about what a past release contained must say *first published in* and stop, because a sentence naming the live slot is true for one release and silently wrong for every one after. The older slot is the fallback by construction: `package-portable.py` replaces the older, so the previous build always survives |
| Driven checks | `ui-verify --list \| grep -cE '^  [a-z0-9_]+$'` | **Rebuild the harness first** — `--list` sits behind `refuse_if_self_is_stale`, and a stale harness prints nothing, which `grep -c` reports as zero and reads as a roster. The `$` is load-bearing: `--list` also prints a profiles table whose rows are two-space-indented lowercase words. It prints two lines per check, so a `wc -l` answers about double |
| Gates | `bash tools/gates/run-all.sh` | Three states, not two: `0` pass, `1` fail, `3` a gate was SKIPPED for an absent precondition. A skip is not a pass. **A GATE signals its own skip with `exit 2`, and the word SKIP in its output signals nothing** — the runner classifies by exit code alone, so a branch printing SKIP above an `exit 0` lands in the PASSED column and the SKIP-set diff cannot see it, because the name never enters the skip list. **Tally on the `RESULT:` line, never on a pipeline's exit code** — `run-all.sh \| tail` reports `tail`'s zero. **A background task is the worst host for that**, because the completion notification restates the pipe's status in the harness's own voice, beside the word *completed*, and a bare control (`exit 1` in the background) reports `1` correctly — so there is no wrapper bug to find and the only remaining explanation looks like a defect in `run-all.sh`, which exits `1`/`3`/`0` correctly. The tell is the output FILE: a 95-minute run that left 47 lines had a filter eat the detail and the status with it. Launch it `> "$OUT" 2>&1` and the notification reports the runner's own status. A stable pass-count across an engine pin bump proves nothing about whether the documents survived it; the tally moves only when a gate is added. **Run `cargo fmt --all` before starting one** — `cargo fmt` is the LAST gate, so a formatting slip in hand-written Rust is found forty minutes in and costs the entire run. **And start it `CARGO_BUILD_JOBS=2`**: clippy runs after fmt, `--all-targets` spawns a `clippy-driver` per TARGET, and by then the sweep has spent the session's handles on one `sed` per source file — several drivers then die together with `exit code: 0xc0000142, STATUS_DLL_INIT_FAILED` and no diagnostic at all, which reads as four crates breaking at once. It is process count, not memory, whatever a supervisor's kill reason says; the same command alone finishes green in seconds. **★ And `CARGO_BUILD_JOBS=2` is a mitigation, not a cure** — measured 2026-09-21 on the roster that landed `arm.rs`'s `canvas-tool` trace: started with it, the run still lost `clippy-driver`s to `0xc0000142` and printed `RESULT: FAIL — 1 gate(s) found a violation`, while `cargo clippy --workspace --all-targets -- -D warnings` alone finished green in 19 s on the same tree. ⇒ **a `cargo clippy` FAIL inside a roster run is not a verdict on the tree until clippy has been re-run alone**, and that second run is judged on its own `Finished` / `error:` line. The tell is the message itself: `STATUS_DLL_INIT_FAILED` with no diagnostic is process count, and a real lint prints a lint. A sweep killed before its SUMMARY has no verdict, and hand-summing the PASS lines cannot see a gate that never ran. **Every gate in `tools/gates/` carries `--self-test`, with no exception left** — census: `for f in tools/gates/check-*.sh; do grep -q -- --self-test "$f" \|\| echo "$f"; done` (the one hit has its self-test in a sibling `.py`, registered). The gates that fell outside the old *"a grep over source"* qualifier were the last unproven ones, which is backwards: a gate reading a manifest, a lockfile or a network has inputs that are least often present, so its skip and failure branches are the least exercised on a real run. **A self-test needs arms that demand a GREEN**, not only ones that demand a red — a rule that only ever produces red is a rule whose cost nobody has measured, and it trains everyone to edit the file it points at without reading it |
| Unit tests | `cargo test --workspace` | Summed over the `test result:` lines, then cross-counted by `cargo test --workspace -- --list \| grep -cE ': test$'`; passing plus ignored must equal the cross-count. Two methods, because a summed figure nobody cross-checks is how the last count drift got in. The cross-count is also how you know a new test RAN: three `#[test]` functions once compiled clean, reported nothing and executed zero times, because they were nested inside another function |
| Source files | `find crates -name '*.rs' \| wc -l` | **The command's scope is a claim.** `find crates tools` answers larger, because the `tools/ui-verify*` crates are Rust and are not under `crates/`. Neither figure is wrong; quoting one under the other's command is |
| Backlog register | `python tools/walk-engine-backlog.py` | Rewrite the five headings from the walker's own printed figures, never by arithmetic on the old ones. A row is a verdict plus one paragraph, capped at 1,200 characters and checked by `--check`; file the row and set the headings in one edit with `--write YYYY-MM-DD`. **`--check` prints "the headings do not agree with the walk" on ANY non-zero exit, including a pure over-cap failure** — read the section above the banner before re-writing headings that are already right |
| Backlog verdicts | `python tools/check-backlog-verdict-drift.py` | The walker counts a row by the section it SITS IN; this one asks whether an absence row is contradicted by `crates/pdfcer-gui/src`. Registered in `run-all.sh`, so it is normally green already — run it by hand after moving rows. It reads only the FIRST cell, so a symbol that shipped must leave that cell even when the row's narrowed remainder still cites it in the body. An exemption is per SYMBOL, `<!--namesake:IDENT-->`, never per row |
| Request channel | `ls /d/Dev/FeatureRequests/pdfce_FeatureRequests/open \| wc -l` | The invariant is *a session lists `open/` and nothing else, and empty means nothing is owed* — so a closed exchange left there mis-states the outstanding work by an order of magnitude. Closing is part of doing the work: archive both files AND write the `INDEX.md` row in the same sitting as the `done_*`. A move without a row is not a close, it is a deletion that leaves a file behind. **Nothing in that folder is in a git repository, so no gate can ever see this** — which is also why a sentence asserting an identifier's state (*can be closed*, *still open*, *we filed*) is grepped out of `INDEX.md` and `archive/` before it is written, never taken off the engine row that cites it: a row citing `E001` as filed outlived our own `done_` for it by three days |
| Registered commands | `grep -rn --include='*.rs' -E 'command\(' crates/pdfcer-gui/src/shell/commands/catalog/ \| grep -vE ':\s*(///\|//)' \| wc -l` | The obvious command is wrong, not merely its answer: a raw `grep -rhoE` over that directory counts one extra, a line of prose in `catalog/file.rs` that quotes the very pattern being searched for. The build's own `pdfcer-diag shell commands=` trace (`app/mod.rs:925`) is the tie-breaker |
| Dockable panels | `grep -n 'pub const ALL' crates/pdfcer-gui-base/src/panelid.rs` | — |

## Do next, in the operator's order

State at the last local commit, `16723713b` (not pushed, not in a published release; the published build is `v0.5.0-dev.20261231.1` on engine v0.208.0). Sizes are `measure()` in `tools/gates/check-crate-size.py`, which reports 97 workspace crates and 0 over the cap carried as DEBT; the baseline holds no entry. Production code lines: `pdfcer-gui` 14,923, under its 40,000 goal; `pdfcer-gui-base` 34,596; `pdfcer-gui-canvas` 17,544; `pdfcer-gui-3d` 15,410; `egui-shell` 12,279; `pdfcer-gui-textedit` 8,059; `pdfcer-gui-pagedialogs` 7,830; `pdfcer-gui-forms` 7,622; `pdfcer-gui-annots` 7,485; `pdfcer-gui-printdialog` 6,895; `pdfcer-gui-measure` 6,089; `pdfcer-gui-export` 5,126; `pdfcer-gui-properties` 4,837; `pdfcer-gui-prefs` 4,749; `pdfcer-gui-settings` 4,708; `pdfcer-gui-formdialogs` 4,208; `pdfcer-gui-signdialog` 4,082; `pdfcer-gui-fieldprops` 4,019. Second-level crates of batches 0 and 1: `-printlayout` 3,536, `-prepress` 3,224, `-objectverbs` 3,190, `-commandtext` 2,248, `-find` 1,239, `-textprops` 1,207, `-deskew` 1,073, `-privacy` 827, `-fontembed` 820, `-rulers` 612, `-decline` 402, `-pagescope` 257; of batch 2: `-fieldprops` (above), `-protect` 1,097, `-modelfile` 241. Harness: `ui-verify` 1,461 (wiring only), `ui-verify-core` 8,671, `ui-verify-pixels` 668 and 19 family crates (the largest `ui-verify-annots` 13,431, `-view` 12,428, `-objects` 12,195, `-forms` 11,772); `ui-verify --list` shows 824 checks (reported by an earlier session; not re-run here). Verification of this commit: the whole workspace test, 6,005 passed, 0 failed, 54 ignored; `run-all.sh` 100 passed and 1 failed (`check-texture-census`, caused by a test's upload); that was fixed and that gate reran clean, and `run-all.sh` as a whole was not repeated. A ui-verify sweep of this tree is running as this is written; no result of it is recorded here, so nothing below marked undriven has been driven. Run `cargo build` after any `cargo test` before a ui-verify run (`test-hooks` can leave an exe that reads the fake clipboard).

**Crate split (O482, `DESIGNS.md` Stage 4).** Feature code lives in its own crate and the app crate holds wiring. Each feature crate takes a `Host` of function pointers the app supplies once: forms `actions::Host` (including `put_tool_down`, which arms the Select tool after a placement commits; the app arm is `app::actions::forms`), annots (six fields; the canvas markup gestures take `markup::Host { armed, composing, text_drag }`, supplied by `HOST` in `crates/pdfcer-gui-canvas/src/markup.rs`), pages (`pick`), export, signdialog, optimize, ocrdialog (progress and word lists), redact (save picker), printdialog (page-scope picker through `pdfcer-gui-ocrdialog`), objects (`image_placement_pending`, supplied by `dialogs/objectshost.rs`; the page-geometry verbs take `actions::Host`, supplied by `app/actions/geometry.rs`); measure (ce-dimension verbs, taking the shared funnel); protect (`pdfcer-gui-protect`) takes a `PickSave` from the app, so it no longer reaches signdialog. **One shared edit funnel** (`pdfcer-gui-funnel`, below every feature crate): `Funnel<E>` is `Copy`, holds five required function pointers (edit, edit on a page, decline, undo-depth check, fold-or-say) and a run-once helper, with `inert()` for tests; the app fills all five from `app::actions::funnel::funnel::<E>()`. Measure, ocrdialog, printdialog, pages, forms, annots and textedit use it; `pdfcer_gui_measure::funnel` and `pdfcer_gui_ocrdialog::funnel` re-export it. Sign, hand-sign, evidence and archive-stamp verbs live in `pdfcer_gui_signdialog::verbs` (`verbs::Host`: funnels, draw layer, window host, evidence picker, `same_file`, `after_save`); attachments, the models verbs and Insert 3D model in `pdfcer-gui-attachments` (1,157 lines, above base and funnel, optional `3d` feature that brings in `pdfcer-gui-modelfile`). Layers moved: `pdfcer-gui-layers` holds the Layers panel and the `layers`, `layerassign` and `layerorder` verbs behind `Host { edit: Funnel<EditError> }`, filled by `app/actions/layering.rs`; `drawlayer` stays in the app, and the tree-drop geometry is `pdfcer-gui-treedrop` (64 lines), re-exported by layers as `pdfcer_gui_layers::treedrop`. Bookmarks moved: `pdfcer-gui-bookmarks` holds the panel and the add, edit, reorder, clipboard, destination and actions verbs; the Comments panel moved into `pdfcer-gui-annots`. Document properties moved: `pdfcer-gui-docprops` holds the panel (`body` returns `Action`s the app applies; `custom` is public); the file pickers moved to `pdfcer-gui-files` (`pick_save_path` and the rest). Preflight and netprint moved to `pdfcer-gui-printdialog`, the Signatures panel to `pdfcer-gui-signdialog`, Compare to `pdfcer-gui-compare`. Rulers moved to `pdfcer-gui-measure` (`pdfcer_gui_rulers::rulers`), the Tags panel to `pdfcer-gui-tags` and the mixed-kind move to `pdfcer-gui-moves`. Guides moved to `pdfcer_gui_rulers::guides` (the canvas crate keeps a thin `guides` adapter passing the page lookup, page list and ink colours), the Fonts panel to `pdfcer_gui_docprops::fonts`, the New-document window to `pdfcer-gui-pages` and the Add-link window to `pdfcer-gui-annots`. `PageFracs` is one definition, `pdfcer_gui_foundation::pagefracs`. `text/glyphs` stays in the app: its scanner reads egui's bundled fonts, whose features only the app enables. Properties text sections moved to `pdfcer-gui-textedit` (`pdfcer_gui_textprops::{text, textobject, refusedchar, installedletter, workaround}`, plus `operand` and `fontlook`; `props::text` takes `Host { restyle_or_runs }` from the app's `TEXT_HOST`), the layer section to `pdfcer_gui_layers::properties`, the tool-highlight section and annot node plan to `pdfcer-gui-annots`, and the Settings window to `pdfcer-gui-settings` (its optional 3D page is a crate feature the app forwards). Staying in the app: the properties geometry cluster (needs `panels::align` and `pdfcer_gui_canvas::resizing`), the tool and region sections (app canvas types), the properties adapter and the rest of `annotnodes`. Merge and extract live in `pdfcer-gui-pages`, deskew (it writes ocrdialog's run log) in `pdfcer-gui-ocrdialog`. The `app/actions` appliers moved: the page-geometry verbs (vector and its submodules, deleteparts, restack, runsplit, pagecontent, picture, group, groupform, xobject, strokestyle) to `pdfcer_gui_objectverbs::actions`; Replace, textcommit, reface, addtext and blocktext to `pdfcer_gui_textedit::actions` (wiring `app/actions/textedits.rs`); formpages, reorder, buttonicon and formfonts to `pdfcer_gui_formdialogs::actions`; the purge-passwords, metadata, structure, info-entry and font embed verbs to `pdfcer-gui-docprops`. Each reaches the app through a funnel `Host` or a `Funnel<E>` argument and the Action arms are unchanged. Staying in `app/actions`: apply, funnel, document and outward (they reach `PdfcerApp` or are the protocol), drawlayer (lent as a pointer) and textstyle (its tests need app fixtures). The window slot, guards and command dispatch stay in `pdfcer-gui`. Second-level batch 2 moved the form-field rows of Properties (`buttonicon`, `checkmark`, `choiceopts`, `drafts`, `fielddelete`, `fieldedit`, `fieldextras`, `fieldscripts`, `formfield`, `radiogroup`, `scriptdrafts`, `widgetdash`, `widgetedit`, `widgetturn`) to `pdfcer-gui-fieldprops`, the Protect window, job and wording (from base and signdialog) to `pdfcer-gui-protect` (`dialog`, `job`, `text::protect`; the security command wording is in `pdfcer-gui-commandtext`), and glTF conversion and model assembly to `pdfcer-gui-modelfile`; no forwarders. The next candidate comes from `python tools/module-graph.py`. The ownership map of `app/actions` is the table in `DESIGNS.md` "The app's `actions` module: where each group goes". Redaction (redact, redactsel, redactimg, the region verb, the rest of the redaction panel and its appearance section; `pdfcer_gui_redact::actions::Host` has three fields: two funnels and the ordinary delete) and annots (stamps, links, comparemark, the stamp-collection window; links and comparemark take a funnel argument, and their refusal wording and the links unit tests stay in the app) moved, with Import text (action and window) to `pdfcer-gui-pages`, the Remove-metadata window to `pdfcer-gui-docprops`, the OCR-models window to `pdfcer-gui-ocrdialog` (its model-download feature forwarded) and the output-preview proof section to `pdfcer-gui-printdialog`. Cross-document page moves, the Running window and the dropped-PDF window moved to `pdfcer-gui-pages` (`actions::crossdoc`); the password, render-diagnostics and unsaved-changes windows, the status-bar render notes (`status::notes`) and the has-unsaved-edits checks to the new `pdfcer-gui-shelldialogs`; web and file links, trusted sites and the hand-over to Acrobat to the new `pdfcer-gui-outward` (`links`, `handover`; the app keeps thin host adapters in `app/actions/{outward,acrobat}.rs` so edits stay behind its funnel and undo); the window-to-window link to the new `pdfcer-gui-siblings` (`wire`); the card-switches and default-app windows to `pdfcer-gui-settings`, Insert 3D model and model trust to `pdfcer-gui-attachments`, Redact outside to `pdfcer-gui-redact`, the RC4 edit permission to `pdfcer-gui-docprops`. Staying in the app: About (reads build stamps only the app's build script sets), the Open dialogs, close-3D, the attachments panel, output preview, and history (the app's undo step). **The canvas is a crate.** `pdfcer-gui-canvas` (flat layout: `src/lib.rs` is the old `canvas/mod.rs`; `card.rs` and `pressure.rs` are the render cards) sits above annots, measure, forms, textedit, objects, properties, chrome and outward, and takes no `Host`: the app items it used were pure or egui context-memory mailboxes and moved down. `MenuHost` is `pdfcer_gui_chrome::menuhost`; the selection-drop mailbox (`selection_released`, `Dropped`, `take_dropped`) is `pdfcer_gui_siblings::selectiondrop`; `dimdisplay::{circular, perimeter}` are in `pdfcer-gui-measure`; `shrinkable_images` is `pdfcer_gui_objectverbs::shrinkable`; `group_primary` is `pdfcer_gui_annots::groupprimary`; `leftout::{uncarried, by_drawing}` are `pdfcer_gui_moves::leftout`; the canvas menu ids are `menuids.rs` and the selection-box mailbox `selectionbox.rs` in the canvas crate. Canvas tests that need the app manifest stay in `crates/pdfcer-gui/src/shell/canvas_tests.rs`. Callers name `pdfcer_gui_canvas::<module>`; no alias or glob forwarder remains in the app. **The panels and the status bar are crates.** `pdfcer-gui-panels` (properties, align, attachments, output preview) and `pdfcer-gui-statusbar` (feature `test-fixtures`; it takes the remote-link item as a `remote_item` closure from the app's frame code) sit above canvas; `restyle_or_runs` stays in the app and is passed in as a host. Base modules moved: to canvas `runmenu`, `anchormarks`, `smartselect`, `inkaddress`, `textselbands`, `pickstore`, `pickdepth`, `overlayroles`, `rasterhalo`, `pasteboard`; to chrome `ribbonladder`, `shortcutsdialog`, `reachregister`, `text::{about, phone, toolstatus}`; to statusbar `statusfitting`; to `pdfcer-gui-outward` `reachout` and `text::reachout` (now `pdfcer_gui_outward::reachout`). `pdfcer-gui-canvas` has a `test-hooks` feature under which `clipshared::read` returns no clipboard; the app enables it in its dev-dependencies. **Base shrink: `pdfcer-gui-base` is at 35,376**, under its 40,000 goal. Its `icons` are the crate `pdfcer-gui-icons` (above base); `rail`, `railmanifest`, `recentfiles`, `menus_wiring` and `text::rail` are in `pdfcer-gui-chrome`; `formlookband` and `text::formlook` are in `pdfcer-gui-forms`. Round 6 moved ribbon tabs, command registers, dock persistence and cursor to the new `pdfcer-gui-chrome`, the cross-cutting doc generator to the new `pdfcer-gui-xcut` (`docs/cross-cutting.md` names it), and `measure::{circpick, kind, pick, place, scale}` with `text::tool::{measure_instruction, measure_point_origin}` to `pdfcer-gui-measure`. Round 5 moved `text::commands` (the command wording) to `pdfcer-gui-textedit` and `commentmodel` to `pdfcer_gui_annots::comments::model`, then crated prefs: `pdfcer-gui-prefs` sits below base and holds `prefs/` plus 21 plain modules (zoomlimit, viewchrome, exportoptions, fieldlook, formfieldkind, markupkind, fit, pagedisplay, redactreach, tabface, remotecontrol, keychord, pagebudget, renderquality, chromescale, wheelpaging, fontsearch, pastechords, tableexport, prefscache, openingfit). It depends on foundation, ocr, print and touch, never on base; base keeps no forwarders and 151 files import `pdfcer_gui_prefs` directly. `Prefs::parse` and `write_to_string` are helper chains in `prefs/fileread.rs` and `prefs/filewrite.rs`. Round 4 detail follows. Round 2 moved the settings pages and catalog tests (`settingspages`, `text::settings`) to `pdfcer-gui-settings`; `text::model3dshot` and the model panels to `pdfcer-gui-3d`; the comment filter, review state and markup, textannot and stamps wording to `pdfcer-gui-annots`; `text::forms` to `pdfcer-gui-forms`; the measure, objects, properties, tags, layers, moves, print, fonts and docprops panel wording to their crates; and the redact, pages, optimize, export, textedit, shelldialogs and outward text catalogs to theirs. **An estimate from `wc -l` overstates a move by about 3.5 times:** the gate counts production code only (the markup move was 3,622 raw lines and 977 production). Round 4 moved the annotation pop-up wording to `pdfcer-gui-annots`; `text::region` to `pdfcer-gui-redact` (the app re-exports it from `crates/pdfcer-gui/src/lib.rs`); metadata, structure, purge-passwords and security notes to `pdfcer-gui-docprops`; delete and place wording to `pdfcer-gui-objects`; paint wording to `pdfcer-gui-properties`; document-tab and dropped-file wording to `pdfcer-gui-pages`; render diagnostics to `pdfcer-gui-shelldialogs`; image and keep-text export wording to `pdfcer-gui-export`; and the top-level `find` module with `findquery`, `text::find` and `text::draftnote` to `pdfcer-gui-textedit` (feature `test-fixtures`, used by the app's dev-dependencies). Five functions over 80 lines were split. **Items 7 and 8:** the ribbon manifest (`pdfcer_gui_chrome::manifest`, `built_in(Parts)`, with the View tab in `ribbontabs/view.rs`) is in chrome; the app supplies its menus and the OCR-layer command and composes in `shell::built_in`. `markupband`, `fontband`, `toolstatus`, `ocrband` and `wordgapband` are in `pdfcer-gui-bands`; `clipboard`, `snapshotclip` and `ospaste` in `pdfcer-gui-clipverbs`; `format` and `textformat` in `pdfcer-gui-formatverbs`. No forwarders. `check-custom-kind-drawn.sh` ignores test code (one band's tests naming another band's kind counted as drawn). `pdfcer-gui-textedit`'s key tests need egui's `default_fonts`, now a dev-dependency feature, so the crate tests alone. Verification is in the state paragraph above.

**Checks not yet driven in the window** (in the `ui-verify` roster, not run since the crate split moved the dialogs and commands below out of `pdfcer-gui`; drive each with `ui-verify <name>` and cross it out here), by crate:
- document properties (`pdfcer-gui-docprops`, moved out of `pdfcer-gui`): `box_sizes`, `info_entries`, `page_boxes`, `pdfx_claim`, `properties_metadata`, `security_notes`, `security_passwords`, `stamp_collection`, `load_anomalies`, `recovery_losses`. The file pickers moved to `pdfcer-gui-files`; the checks that open a file dialog exercise them.
- signing windows (`pdfcer-gui-signdialog`): `digital_id`, `evidence_scripted`, `signature_save`, `signing`, `signing/adjusting`, `signing/archive`, `signing/hand_sign`, `signing/next_box`, `signing/picture_sign`, `signing/placement`, `signing/reopened`, `signing/sign_box`, `signing/sign_image`, `signing/timestamp`, `signing/typed_sign`, `protect`, `encrypted_edit`.
- sign verbs (`pdfcer_gui_signdialog::verbs`, behind `verbs::Host`; the app keeps the claims and apply arm): `signing`, `sign_image`, `typed_sign`, `picture_sign`, `hand_sign`, `adjusting`, `evidence_scripted`, `archive`, `timestamp`, `save_copy`, `save_in_place`.
- attachments and 3D (`pdfcer-gui-attachments`; the `3d` feature is forwarded by the app; glTF conversion is `pdfcer_gui_modelfile::gltf`): `attach_file`, `attachment_clip`, `attachments`, `models`, `new_document`, `model_*`.
- layers (`pdfcer-gui-layers`): `layers_search`, `layers_membership`, `layer_assign`, `layer_authoring`, `layer_combine`, `layer_folders`, `layer_hiding`, `reaching`, `bookmark_move`.
- bookmarks, links and comments (`pdfcer-gui-bookmarks`, `pdfcer-gui-annots`, `pdfcer-gui-layers`): `bookmark_add`, `bookmark_clipboard`, `bookmark_dest`, `bookmark_edit`, `bookmark_move`, `insert_outline`, `point_destination`, `links`, `link_follow`, `link_named`, `comment_note`, `comment_popup`, `comments_census`, `rich_comment`, `cross_window_comment`, `layer_folders`.
- page dialogs (`pdfcer-gui-pages`; `bates_batch` and `split_*` exercise the page `Host`'s `pick`): `bates_batch`, `bates_scripted`, `extract_pages_labels`, `insert_blank_pages`, `labels_scripted`, `page_crop_boxes`, `page_crop_even`, `page_crop_white`, `page_labels_follow`, `page_size`, `split_lines`, `split_pages`.
- export windows (`pdfcer-gui-export`): `export_dxf`, `export_dxf_options`, `export_image_emf`, `export_keep_text`, `export_remembered`, `export_tables_choices`, `export_tables_scripted`, `export_text`, `export_word_scripted`.
- annotation commands and the text annotation, stamp, caret, sound, screen and attachment windows (`pdfcer-gui-annots`): `annot_angle_typed`, `annot_delete_gate`, `annot_delete_many`, `annot_group_scale`, `annot_restyle`, `annot_rotate`, `attach_file`, `attach_sound`, `comment_note`, `compare_documents`, `custom_stamp`, `escape_finishes_a_run`, `freehand_arrowheads`, `freehand_detail`, `highlight_shapes`, `ink_stroke_edit`, `link_quads`, `links`, `markup_band`, `markup_move`, `markup_node_edit`, `markup_palette`, `markup_place`, `markup_reshape`, `markup_resize_preview`, `markup_shapes`, `point_click_delete`, `replace_text`, `rotated_text`, `save_copy`, `selection_clip`, `shift_snaps_direction`, `stamp_dialog_reopen`, `stamp_size`, `stamp_size_properties`, `text_annot`, `text_annot_focus`, `text_box`, `text_box_live`, `text_markup`, `text_tool`, `undo_redo`.
- form dialogs (`pdfcer-gui-forms`): `button_action`, `form_preview`, `form_preview_choices`, `form_selection` (`a_click_inside_a_form_selects_what_is_drawn_there`), `form_field` (places a field and clicks an existing one), and, from the canvas layer and widget-turn moves, `button_icon`, `checkbox_resize`, `field_clip_many`, `field_clipboard`, `field_delete_gate`, `field_delete_many`, `field_delete_panel`, `form_ghost`, `field_group_drag`, `field_menu`, `field_multiselect`, `field_scripts`, `field_shading`, `filter_rows`, `form_groups`, `forms_spotlight`, `forms_style`, `new_radio_mark`, `option_arrows`, `properties_pane`, `radio_group`, `roster`, `widget_move`, `widget_no_border`, `widget_turn`. The ones that most exercise the moved code are `widget_turn`, `field_multiselect`, `field_shading`, `forms_spotlight` and the signing checks (`signing/adjusting`, `signing/hand_sign`, `signing/next_box`, `signing/picture_sign`, `signing/reopened`, `signing/sign_box`, `signing/typed_sign`, listed under signing windows). **`form_field` is the check that exercises the `put_tool_down` seam**: it accepts the placement dialog through `PDFCER_DIAG_FORM_ACCEPT` and then reads the `form-field-selected` trace, so it fails if the Select tool is not armed after the placement.
- ce-dimension verbs (`pdfcer_gui_measure::actions`): 31 checks in the dimension, group, centre-line and measure families, listed by `ui-verify --list`; run each family and cross it out here.
- measure and the roster: `dimension_corner_count`, `form_text_reshape`, `measure_perimeter`, `scale_switch`.
- tags and moves (`pdfcer-gui-tags`, `pdfcer-gui-moves`): `tags_pick`, `alignmixed`, `annot_group_drag`, `annot_multiselect`, `annot_too_many`, `field_group_drag`, `field_multiselect`, `groupnudge`, `group_drag`.
- optimisation windows (`pdfcer-gui-optimize`): `compact_brotli`, `compact_classes`, `compact_closeness`, `compact_compare`, `compact_content`, `compact_fonts`, `compact_pictures`, `compact_profile`, `compact_profile_fonts`, `compact_reach`, `compact_round`, `compact_save`, `compact_target`, `compact_version`, `compact_web`, `shrink_pictures`, `embed_fonts`, `embed_bundled`, `unembed_fonts`.
- scan windows and OCR-layer verbs (`pdfcer-gui-ocrdialog`; the `ocr*`, `remove_ocr*` and `compact_*` checks also exercise `ocrlayers`): `enlarge_scans`, `straighten_codec`, `straighten_confidence`, `straighten_scans`, `ocr`, `ocr_extra_folder`, `ocr_live_search`, `ocr_program_addon`, `ocr_progress`, `ocr_scripted`, `ocr_word_lists`, `recognised_paragraph`, `remove_ocr`, `remove_ocr_pages`.
- print dialog prepress and preflight fix (`pdfcer-gui-printdialog`; `prepress::apply`, `preflightfix`): `prepress`, `ink_manager`, `print_ink`, `preflight_panel`.
- Not driven at the v0.208.0 pin: the CJK report in the Fonts panel on a real CJK file, the reduced-decode and opacity render notes, and the Ctrl+V decline with an attachment held. The three `annot_restyle` checks passed in the release sweep; `an_attachment_moves_between_two_open_documents` SKIPs under `--no-input` (a Ctrl+V step; egui-winit raises a paste only when the OS clipboard holds text, so a missing decline line may be the harness).
- Not driven at the v0.207.0 pin: the keyless-open and keyless-save notes (`pdfcer_gui_privacy::keyless`, no check exists) and the render-notes line for glyphs missing from the substitute face. The release's `--affected` sweep decides the rest; no result is recorded here.
- Not driven since second-level crating batches 0, 1 and 2 (the surfaces of the 17 new product crates, among them the form-field Properties rows, the Protect window and the model-file conversion, and the five new `ui-verify` families; the 39 split check functions; and, for O490, `a_handle_grabbed_off_centre_does_not_jump` and `the_picture_stays_under_its_marks_at_deep_zoom`, never run). Select with `tools/ui-verify/affected-checks.py`; drive off-screen with `--no-input`.
- Not driven since the prefs crating and the `text::commands` and `commentmodel` moves (nothing listed or driven; Ken has not been asked). Settings save and load is covered by unit tests only.
- Not driven since the base wording and module moves into their feature crates (58 checks, listed in `D:/scratch/crateactions31/affected-kept.txt`; matched on exact trace labels).
- Not driven since the crossdoc, shelldialogs, outward and siblings moves (18 checks, listed in `D:/scratch/crateactions30/affected-kept.txt`; matched on exact trace labels): `card_switches`, `default_app_offer`, `dropped_pdf`, `encrypted_edit`, `filelink_prompt`, `model_occlusion`, `model_options`, `model_trust`, `model_view_window`, `open_in_acrobat`, `page_drag_between_documents`, `password_prompt`, `print_shop`, `region_commands`, `render_diagnostics`, `trust`, `weblink_prompt`, `rc4_append`.
- Not driven since the redaction, annots, import-text and window moves (25 checks, listed in `D:/scratch/crateactions29/affected-kept.txt`; matched on exact trace labels): the link, import-text, compare-mark, OCR-models, redaction and redact-panel, output-preview, remove-metadata and stamp-collection checks.
- Not driven since the app/actions appliers moved (up to 115 checks, listed in `D:/scratch/crateactions28/affected-kept.txt`; over-includes, because it matches on trace-label substrings).
- Not driven since the move before it (63 checks, listed in `D:/scratch/crateactions27/affected-kept.txt`): `augment_subset`, `calibrated_cmyk_setting`, `caption_theme`, `card_switches`, `colour_clicked_text`, `font_file_face`, `font_group`, `font_group_real`, `form_text_reshape`, `highlight_shapes`, `ink_manager`, `ink_stroke_edit`, `installed_letter`, `layer_assign`, `layer_authoring`, `layer_combine`, `layer_folders`, `layer_hiding`, `layers_membership`, `layers_search`, `legibility`, `nodeshape`, `ocr_colour_setting`, `ocr_extra_folder`, `ocr_models_common`, `ocr_models_install`, `ocr_models_manage`, `ocr_models_unwritable`, `os_fonts_setting`, `overprint_default`, `preset_group_reachable`, `print_batch`, `print_dismissal`, `print_presets`, `properties_restyle_word`, `redaction_reach`, `refused_character_face`, `refused_keys`, `restyle_keeps_painting`, `restyle_text`, `run_width`, `scaled_text_size`, `scripteddrive`, `settings_headings`, `settings_minify`, `settings_nav`, `settings_sun_disc`, `settings_text_size`, `settings_theme`, `shortcut_change`, `small_text`, `snapshot_dpi`, `std14_face`, `style_donor`, `subset_glyph`, `system_theme`, `text_opacity_scripted`, `text_render_mode`, `text_spacing`, `theme_page`, `trust`, `trust_store`, `workaround_offer`.
- Not driven since an earlier move (34 checks, listed in `D:/scratch/crateactions26/affected-kept.txt`): the link checks (`a_link_is_drawn_and_given_an_address`, `a_named_destination_is_picked_for_a_new_link` and `_for_a_selected_link`, `a_selected_link_is_repointed_from_properties`, `a_review_click_follows_a_link_and_does_not_select_it`); `new_document_makes_a_page`, `new_document_sizes_the_page`; `insert_image_places_a_picture`; compare (`a_compare_row_shows_its_change`, `comparing_lists_every_change`, `marking_a_comparison_writes_comments`); the tags checks (`clicking_the_page_picks_its_tag`, `the_tags_panel_*`); preflight and prepress (`the_preflight_panel_*`, `the_prepress_commands_change_the_page_and_say_what_they_did`); `tab_moves_between_form_fields`, `fillable_fields_are_shaded_on_the_page`; signing and stamps (`a_document_can_be_signed_and_the_signature_is_in_the_file`, `a_visible_signature_carries_its_picture`, `a_stamp_collection_discloses_itself`, `stamp_collection_reaches_the_engine`); document properties (`properties_metadata_round_trips`, `load_anomalies_*`, `recovery_losses_are_listed_in_document_properties`, `rereading_under_the_other_value_is_offered`); and `an_encrypted_document_can_be_opened_with_its_password`, `read_mode_says_how_to_get_back_out`, `the_inspector_is_one_tab_bar`, `the_title_bar_carries_the_build_time`.
- Preflight panel, netprint, Signatures panel, Compare (`pdfcer-gui-printdialog`, `pdfcer-gui-signdialog`, `pdfcer-gui-compare`; moved out of `pdfcer-gui`, not driven since): `preflight_panel`, `preflight_files`, `prepress`, `split_lines`, `roster`, `compare_documents`, `protect`, `settings_nav`, `archive`, `trust_store`, `netprint_scripted`, `print_direct`, `print_direct_compose`, `from_the_text_rung`.
- insert image and drawing (`pdfcer-gui-objects`): `insert_image`, `insert_image_place`, `insert_drawing`.
- redaction windows (`pdfcer-gui-redact`): `redaction`, `redaction_reach`, `redact_preview`, `off_page_blank_overhang`, `off_page_ceiling`, `off_page_census`, `off_page_toggle`, `off_page_wall`.
- shared edit funnel (`pdfcer-gui-funnel`; about 82 checks reach it): merge and extract (`extract_pages_labels`, `extract_ce_dimensions`, `bates_batch`, `bates_scripted`, `split_pages`), deskew and scan upscaling (`straighten_scans`, `straighten_codec`, `straighten_confidence`, `enlarge_scans`, `ocr_upscale`, `smooth_pictures`), and the forms, annots, text-style, ce-dimension and prepress families. Drive a family and cross it out.
**`v0.5.0-dev.20261231.1`** is published (Latest), tag = origin/main at commit ea76cb41e (local commits follow it), engine `b585e28a` (v0.208.0). Assets: `pdfcergui-20261231-0239-b585e28-ea76cb41e.zip` 75,792,021 bytes, `pdfcer-android-v0.5.0-dev.20261231.1.apk` 75,869,498, `ocrcer-model.zip` 3,790,168; GitHub digests match the local files. OneDrive: `pdfcer-gui1` holds this build, `pdfcer-gui2` holds `v0.5.0-dev.20261230.1`; APK and model zip in `pdfTests`. The packaged exe is byte-identical to the swept exe; the packaged copy was smoke-launched off-screen, rc=0. The APK was not run on a device or emulator. Tests 5,943 passed; `run-all.sh` 100 passed, 0 failed, 0 skipped (both from pin commit 76895c7ce; later commits are `.md` only). Driven: `sweep-full.sh --no-input --affected`, 581 of 822 checks, passed 437, failed 2, skipped 142 (`D:/scratch/pin-208/sweep-transcript.log`, `D:/scratch/pin-208/skips.txt`). Failures: `the_3d_viewer_keeps_its_eye_height_and_saves_a_scene_on_a_double_tap` (two gimbal-centre taps traced no `model-gimbal-snapshot` in the sweep; passes alone on this and the previous build; cause not found) and `the_3d_viewer_measures_between_surfaces` (fails identically alone on this build and on the previous release: all 23 picks have normal +Z, so there is no parallel-apart or square pair; a harness defect: a grid click pressed the viewer's full-screen button; the corrected check passes on this build). `a_document_moves_between_windows` passes alone here and failed on the previous release (fix a76bd79b5). The three `annot_restyle` checks (`a_text_box_another_program_drew_is_restyled_on_request`, `a_stamps_opacity_and_words_change`, `a_markers_icon_is_recoloured_on_request`) pass in the sweep; read the check source before ticking any row on that basis. Still undriven: the Ctrl+V decline (`an_attachment_moves_between_two_open_documents` SKIPs under `--no-input`), the CJK faces report and the new render notes. Of 11 skips naming a missing surface, rerun alone on both builds: `export_dxf_writes_one_file_per_page`, `export_image_draws_the_chosen_background_and_standard`, `save_writes_over_the_file_you_opened` pass on both; the other eight SKIP on both and verify nothing on either build (harness debt): `print_draws_sharp_edges_at_print_resolution` (no `print.edges` region), `print_shop` (no `ribbon.item.view.skip_tiny_details` region), `remove_metadata_writes_a_copy_without_the_items_ticked`, `removing_embedded_fonts_reaches_the_document`, `a_copied_picture_pastes_as_a_stamp_in_review`, `the_model_viewer_zooms_at_the_pointer_and_fills_the_screen`, `the_context_menu_gives_this_page_its_own_copy_of_a_shared_form`, `every_theme_preset_keeps_the_page_white`. Crating items 7 and 8 (O482) have started with pre-steps; O482 stays OPEN.

**`v0.5.0-dev.20261230.1`** (previous release) is the tag at shell 0320c64be on engine `f7ed5a1` (v0.207.0). Assets read back from the API: `pdfcergui-20261230-1632-f7ed5a1-0320c64be.zip` 75,738,617 bytes, `pdfcer-android-v0.5.0-dev.20261230.1.apk` 75,820,346, `ocrcer-model.zip` 3,790,168. OneDrive: `pdfcer-gui2` holds this build, `pdfcer-gui1` holds `v0.5.0-dev.20261229.1`; APK and `ocrcer-model.zip` in `pdfTests`. Before the pin commit 5147cd23a: `cargo test --workspace --no-fail-fast` 5,935 passed, 0 failed; `bash tools/gates/run-all.sh` 100 passed, 0 failed, 0 skipped (not re-run on the records commit). Driven: `sweep-full.sh --no-input --affected`, 696 of 822 checks, passed 492, failed 12, skipped 192. Of the 12 failures, 11 pass re-run alone on the same exe (in-chunk state loss, harness debt); `a_document_moves_between_windows` failed alone on this build from a stale trace region, fixed in `reset_change_gates` (see Next). Skips: 134 need input, 17 need OCR; of 52 others re-run alone 21 pass and 30 still skip. Unvetted skips (reason read, legitimacy not judged; 11 skip with the same reason on the previous release): `a_copied_picture_pastes_as_a_stamp_in_review`, `a_save_that_would_produce_blank_pages_is_refused`, `every_theme_preset_keeps_the_page_white`, `print_composites_an_oversized_sheet_in_ink`, `print_dialog_body_does_not_deadlock_its_scrollbars`, `print_draws_sharp_edges_at_print_resolution`, `print_shop`, `remove_metadata_writes_a_copy_without_the_items_ticked`, `removing_embedded_fonts_reaches_the_document`, `the_context_menu_gives_this_page_its_own_copy_of_a_shared_form`, `the_model_viewer_zooms_at_the_pointer_and_fills_the_screen`. Harness debt: the sweep overwrites `target/scratch/sweep-offscreen.log`, so a release must save its own skip list (this run's: `D:/scratch/pin-207/{fails,skips,skips-other}.txt`). Packaged with `package-portable.py --no-build --no-update` the exe the sweep drove (84,642,304 bytes); smoke on the packaged copy passed 4 checks. `target/release/pdfcer-gui.exe` was rebuilt after packaging by something not found; it is not the packaged file.


**Built, published in `v0.5.0-dev.20261209.2`, awaiting Ken (O481, O482):** O481, Android finger scrolling. The `pdfcer-gui-touch` crate (322 code lines) gives fling momentum on the Android OverScroller spline, timed by the clock and stopped by touch-down, wheel or mouse press; an axis lock after touch slop; free pan clamped to the page edges; pages that fit the width held horizontally centred; pinch zoom kept. Core wiring only: `crates/pdfcer-gui-canvas/src/offset.rs` (a `fling` arm in the offset decision, trace `canvas-place src=fling`), `crates/pdfcer-gui-canvas/src/input.rs`, `deep.rs`, and `pointerscripted.rs` in the base. Verify: `./target/release/ui-verify.exe --exe <copy> --no-input --check a_finger_flings_the_pages_and_keeps_them_centred` (a scripted one-finger swipe on `fixtures/labelled-pages.pdf`: 8 pan and 2 fling lines, x held at 738, comes to rest `src=none` short of the end; it FAILS with the fling arm disabled). **Limit:** off-screen, frames arrive about every 115 ms whatever the app requests, so the driven fling covers its travel in two frames, and the trace shows a gap of about 1 s after the lift. That gap is the scripted pointer's (it holds input time to 1/60 s a frame, then hands back the real clock), not the app's. On the Android emulator, flicks of 50, 80 and 120 ms (`adb shell input swipe`) coast to rest at about 28 ms a frame, the first fling step one frame after the last pan, with x constant. Zoomed panning and pinch were not driven on a touch screen, and no phone has run it (O481 awaits Ken on a phone). O482, placement: `tools/gates/check-crate-size.py` counts code lines only (comments and blank lines excluded, `tools/gates/rustlines.py`), ceilings in `tools/gates/crate-size-baseline.txt` (`pdfcer-gui` 125300, `pdfcer-gui-base` 74701, `ui-verify` 164579; growth fails, the writer only lowers); `tools/gates/check-core-placement.py` (`--self-test`, `--since-release`) refuses net production code added to `pdfcer-gui` or `pdfcer-gui-base` outside the wiring list `tools/gates/core-placement-wiring.txt`. Measured with `bash tools/gates/run-all.sh`: 96 passed, 0 failed, 0 skipped; the touch crate's own tests, 23, pass (`cargo test -p pdfcer-gui-touch`). Harness helpers were de-duplicated to fit the `ui-verify` ceiling; after that, with `--no-input`, `wheel_flips_pages`, `a_coloured_3d_model_draws_in_its_own_colours`, `an_object_off_the_page_is_actually_drawn` and `the_off_page_toggle_is_per_mode_and_remembered` PASS; five checks that need real input SKIP and the print checks were not driven.

**Built, published in `v0.5.0-dev.20261209.1`, awaiting Ken (O480):** on Android File ▸ Print opens the full Print window with one device, *Print service* (`pdfcer_print::service`; GUI `printspooler::service`, `pdfcer_gui_printdialog::print::handed`); pdfcer lays out the sheets and hands one PDF to Android's print service. The raster-only options go through `compose::raster_sheets` (G352); `service::raster_pdf` places each page bitmap on its sheet with `RasterSheet::placed` (G353). Imposition (Booklet, Multiple, Poster saved as a PDF) is on every platform. Driven on the desktop by `print_service_hands_a_booklet_pdf`; not yet on a phone. Only Ken closes O480.

**Built, published in `v0.5.0-dev.20261225.1`, open (O487):** every Android file and folder pick has an async route in the new crate `pdfcer-gui-filedialog` (module `keyed`, answers stored under the seam env-var key, the asker re-run; `waiting::show` draws a Cancel row; folder picks copied into the cache and changed files copied back by `mirror::copy_back`). `pdfcer-android` builds with every desktop feature. Driven on the Android emulator (release APK): insert image (system picker, Insert image dialog, picture placed and selected), an abandoned picker counts as cancelled and the next pick opens normally, folder pick (Settings > Fonts > Add a folder), and Cancel during an 800 MB folder copy closes the row, drops the late folder and stops the Java copy (`MainActivity.copyTree`), with `folderPicked` deleting the partial copy. Not yet driven on a phone; `GUI_ROADMAP.md` *Phone scope*.

**Next, in this order:** (1) O488, the `tools/ui-verify` split, is built: `ui-verify` is a wiring-only bin over `ui-verify-core`, `ui-verify-pixels` and 19 family crates (sizes above); `--list` shows 824 checks (reported, not re-run here); release `ui-verify.exe` is 17.31 MB. `affected-checks.py` selects every check when `ui-verify-core`, `ui-verify-pixels` or the bin changes; open: the per-check notes in `docs/modules/ui-verify/checks/mod.md` are being updated; the plan's full driven sweep (`D:/scratch/uiverify-split/PLAN.md`, about 1 h) needs Ken's go, and the row stays OPEN until he closes it. (1a) Trace fix, local and not pushed (goes out with the next release): `reset_change_gates` in `pdfcer-gui-foundation` `diag.rs` clears only the de-duplication slots and leaves the frame census (`UI_RECTS_THIS_FRAME`, `UI_RECTS_LAST_FRAME`), so `end_ui_frame` retires a region the next frame does not draw. Before it, a region declared in a collapsed popup (`ribbon.item.view.move_to_window`) was never retired after a tear-off closed a tab, the check clicked the stale rectangle, hit the pasteboard and reported "drew no window-pick choice"; a trace defect, the published app is unaffected. Driven off-screen (`--no-input`) on the rebuilt release exe: `a_document_moves_between_windows` and 11 neighbours pass; `cargo test --workspace --no-fail-fast` 5,935 passed, 0 failed; `run-all.sh` 100 passed, 0 failed, 0 skipped. Limit: every driven check reads this trace and only 12 were driven; the rest are confirmed at the next release sweep. Unexplained: why the check passed in earlier full sweeps. Untested hypothesis: the 11 sweep-only in-chunk state losses of the last release sweep share this cause (a stale declared region after a document close). (1b) Crating (O482 extension): items 1 to 8 are done (Ken: crate everything that should be crated; a piece doubtful enough to ask about gets crated); the reason every other module stays is in `DESIGNS.md` "What stays, and why", and the ranked list is in "Stage 4 end point". Items 7 and 8 are committed locally, not pushed, and their surfaces are undriven (see the state paragraph). Ken's follow-up of 2026-12-31, whether a crate made so far divides again along a logical seam, is OPEN: the survey proposes 32 splits making 38 crates in batches 0 to 5. Batches 0, 1 and 2 are committed, not pushed. Batch 2 is built and committed (`pdfcer-gui-fieldprops`, `-protect`, `-modelfile`). Left: lane A10 (annots `markuptools`), then batches 3, 4 and 5. The plan is `DESIGNS.md` "Second-level survey" and `D:/scratch/crate-survey/second-level-plan.md`. The ranked table and the crates kept whole, with reasons, are in `DESIGNS.md` "Second-level survey". The row stays OPEN until he closes it. Next: drive the moved surfaces, then the release. Harness debt, fixed and committed, not yet confirmed by a run of the tools: `tools/verb-coverage.py` now reads the pinned engine's session and handle types and measures 470 verbs (380 named in the shell, 90 not; it measured 0 before, and an empty verb list is now a failure of the gate); `check-design-pointers.py` scans every crate (1,696 pointers), and 33 notes moved out of `docs/modules/pdfcer-gui-base` into the chrome, icons, measure and forms folders; `security-coverage.py` encodes its output; the settings-test hand list is gone; the `svg-import` compile failure in `pdfcer-gui-objects` `actions/picture.rs` is fixed. Debt remaining: the `--affected` sweep loses about 70 checks to in-chunk state; `tools/compare-mockup-ribbon.py` still says `/CA` is unwritten, which is false at this pin; the stale-binary guard blocks previous-release controls; 8 comment mentions of `crate::canvas` are ambiguous. `keyscripted` stays in base on purpose: moving it would make the app depend on `ui-verify-shell`. The app crate is under goal; later, text selection on the canvas and `app/dispatch` arms as per-tab functions. (2) E075 item 2, imposed print jobs still go to a driver as images (`ENGINE_BACKLOG.md`); (3) the phone panel row does not scroll to a panel opened from a menu whose label is off-screen (O479, `GUI_ROADMAP.md`); (4) the harness blind spot behind `title_bars_follow_the_theme` failing off-screen (`GUI_ROADMAP.md`, *Harness*).

**Owed at engine v0.209.0:** `a_fields_opacity_row_writes_it`, `a_handle_grabbed_off_centre_does_not_jump` and `the_picture_stays_under_its_marks_at_deep_zoom` are undriven; a sweep is running and its result is not recorded. `open/done_G360_CONSUMED.md` is written in the channel; `done_X195_CONSUMED.md` is held until the two drift checks have run. O490 and O482 stay open until Ken closes them. See `GUI_ROADMAP.md` "Reached at engine v0.209.0".

**Operator hold (2026-11-28):** only open `X###` requests and their dependencies; everything else is held by operator 2026-11-28 until Ken lifts it with a channel note (see `GUI_ROADMAP.md`). Open X work for the GUI: none after X077 part 5, which is built, driven and unreleased. The undo-button names (`the_undo_button_names_the_step`) were committed after the hold note arrived; they are not X work, and Ken has been told.

**Release work resumed (operator):** pin to engine tag `pre-editsession-reshape-1`, apply the O471 drafts in `D:/scratch/o471/` (rows O474–O476 to append to OPERATOR_REQUESTS.md), then the tool-audit plan in `D:/scratch/audit/gui_plan.md`, WP1 first. Newest PaddleOCR: G346–G348 filed.

**Shipped by the engine, in the pin, not wired** (triage of `open/`, each re-checked by grepping `crates/` for the symbol; 65 replies marked `done_*_CONSUMED`, these carry no marker): banded replay `DisplayList::replay_rows` (704_0); `merge_print_presets`/`decorate_for_print` (G238, retire our presets); `VisualCompareReport::region_marks`/`summary_note` (G239, delete our copies); `pdfcer_print::ipp::{query_printer, send_ipp}` (G240); `emf::print_metafile` (G241); `free_text_note_preview` (G282 ask 4); `is_group_form` (G280 ask 4); `NumberFormat::fractional` (G283); `printer_detail` (X013); XFA `OddRotate`/`DashLengths`/`DashCaps`/`ArcCircle`/`ArcFill` (X027); `ClipboardSink`, `open_with_wait` (X037); `family_as_named` (X042); `parse_with_limits` (X043); `DisplayCounts` (X069); `with_need_appearances` (X070); `SignatureAppearanceBuilder` (X071); `with_patch_approximations` (X073); `mesh_shading::{decode_mesh, reexpress_mesh, write_free_form_mesh}` (X086); `CardPart::Bounce` and Effects switches (E065); `AssembleError::PlacedTooLarge` unmatched (X030); the new spot counters (X075); caret/draft OCR still on plain `recognize` (G080). Undecided, no marker: X011, X012, X016, X028, X031, X035, X039, X044, X061, G284, discard_object's `smooth_tolerance`.

**Open items carried, one line each** (arguments and verification are in `OPERATOR_REQUESTS.md` under the O number; only Ken closes a row):
- Awaiting Ken, built and driven: O208 (print page moved on the sheet), O209 (six of seven form-field defects; the editable combo, `/Ff` bit 19, is built and not driven; a sweep is owed), O213/O214 (visual line addressed everywhere), O263 (Align and Distribute), O269 (hand signatures), O270 (Word-like editing; plan steps 1 to 6, 8 and 9, step 7 half), O279 (paste from another program; P8 and P9 wait on G093 and G094, P11 on Ken), O310, O326 (not yet driven on one of his drawings), O365, O375 to O377, O358 and O359, O231 (white-out at deep zoom, guarded by `zooming_at_wheel_speed_never_blanks_the_detail_under_the_cursor`).
- Owed drives: print (O233 fixed line width, poster marks and labels, the print-resolution field reappearing; pause the ET-16600 queue and ask Ken first); the OCR re-run replacing the layer, Remove OCR text and SVG/EMF *Keep text as text* (FEATURES rows stay unticked until the drive passes); O201 to O204 (render-ahead, form-field colours, placement ghost, Tab ring; the forms panel's tab-order view numbers rows from `/Annots` order while the ring uses the engine's sequence, so a page with `/Tabs /R` or `/C` disagrees); `escape_commits_text` (O223, registered, never run); the O209 editable combo; the Ask banner in the remote link; the Android items on a phone; a zoom series for O220 and O221; the fixture where `/V` names no option; a non-unit ui scale for the tear-out and float-drag window-origin conversions (measured at `ppp = 1.0` only, O212); row 26's radio half, which shares the focus-lock defect.
- Flaky or undiagnosed checks: `the_3d_viewer_keeps_its_eye_height_and_saves_a_scene_on_a_double_tap` (fails in the sweep, passes alone); `a_view_carried_off_the_sheet_comes_back`; `navigating_on_the_graphics_card_never_holds_the_window_longer_than_the_processor` (timing; limit 100 ms; on the v0.206.0 build the longest held frame was 110 in the sweep and 132, 68, 60 in three alone runs, so it failed 2 of 4 runs alone; whether v0.206.0 made it worse is unmeasured, because `ui-verify` refuses the previous release's exe), `the_strip_never_orders_a_raster_it_cannot_fill`, `a_compacted_copy_can_cut_fonts_down` (skips, `compact.fonts` undeclared), `a_freehand_line_can_end_in_an_arrowhead` (failed once in seven runs), `a_form_without_drawn_values_draws_and_clicks`, `ocr_models_download_into_the_models_folder` (HTTP 403, G354 open).
- Engine-owned: E075 item 2 (imposed print jobs go to a driver as images), G032 (table rows weld into one line), G029 (`move_objects` refuses text objects), G033 (SVG and EMF writers), G057 (waits on Ken opening a DXF), G070 (forms saved earlier with an inline `/Helv`). `EditSession::split_text_object` and `text_object_split_plan` are in the pin and uncalled (O198/O188; the row in `ENGINE_BACKLOG.md` lists the five refusals that want operator sentences).
- GUI owes: G034's add-text half (a render mode for newly inserted text); a reader for `Annotation::border_dash`; an off-canvas notice for `FillOutcome::exceeds_max_len`; `add_named_destination`; a print disclosure for the `strokes_width_fixed` counter; the Settings Trust page and an editor for trusted 3D documents; an audit of every per-object command against the canvas menu, tree menu and a multi-selection (O319 part 3); O322 parts 1 and 3; an Acrobat print-dialog parity table; a status line a phone can read (notes sit in a sideways scroller); `cargo test --workspace` beyond `--lib` in the foreground with `CARGO_BUILD_JOBS=1`.
- Smaller rows: O181 installed fonts in Add Text and the dead Format ribbon controls; O189 bookmarks surviving a cross-document page drag; O183 the nine-part ce-dimension paragraph, part 7 first; O178 multi-window tab dragging; O182 white seams between image tiles of a colour rendering; O194 steps 1, 4 and 5 (about 30 surfaces in `UNIT_SURFACES.md` with no unit control, and `ui_text` abbreviations; `src/units.rs` is the only place a document length is converted or rounded, and `check-unit-conversion.sh` fails on a fresh `25.4`); O195 smart select in Review (`textsel::takes_the_press` consumes the plain Select press as a text sweep, so the smart rung never sees it; flipping the manifest condition alone would ship an inert control, which R9 forbids); O176 (at fit zoom a form field is about 28 px wide and its corner grips eat it; the fix is a grip that yields the body below some size, his verdict); wiring `EditSession::page_objects` (measure first with the engine's `tools/render-profile`; the blocker is trusting the session revision for every invalidation our panels drive themselves, since `OpenDoc::page_objects` is cached by `app::cache`); a full driven sweep (about ninety-five minutes on the real cursor and keyboard, only while he is away, with `target/scratch/toast-watchdog.ps1` alongside; read the SKIP set by name against the last baseline before the tally); D64, the Set-scale window never appears (`scale-open` and `scale-seeded` fire, then no `viewport-inner` and no `dialog:set-scale`; settle by adding a trace line immediately before the `scale` call in `dialogs::show`).
- Android: phone layout (O337, O479) draws only if every command its manifests name is registered on that target; a command under `#[cfg(not(target_os = "android"))]` must carry `.provided_by("<capability>")` in `ribbontabs` and `capability:` in `built_in.ron` (`tools/gates/check-conditional-commands.py`). Stage A status is in `MOBILE_DESIGN.md` section 9; build with `bash tools/android/build-apk.sh --emulator`.
- Unverified defect (check source before acting): in a continuous mode, when a page shorter than half the viewport sits at the top, the acting page is the one below it, so "go to page 2" does nothing.
- Unverified defect: the ink picker's probe holds a strong `Arc` while it renders, so an edit during a probe is refused.
- Housekeeping: `tools/gates/crate-size-baseline.txt` holds no entry (`python tools/gates/check-crate-size.py` reports the figures to quote). Doc debt from the crate moves, to fix when touched: six "Design and rationale" pointers under `crates/` dangle (base `regionaction.rs` and `stripcache.rs`, the three `printpresets.rs` files, redact `text/region.rs`; `check-design-pointers.py` does not scan `crates/`, so the figure is a manual scan), and some moved comments name app-crate paths such as `crate::app::...` or `crate::canvas::...`.

## Traps

- **A plain `cargo update` downgrades the engine.** The engine repository's local `main` is at `v0.184.0`; the tags we pin are on its `origin/main`. Pin with `cargo update -p pdfcer-core --precise <hash>`, build `--locked`, package with `--no-update` (`DEVELOPING.md` §1). RAG: `D:/dev/rag/rust/a_plain_cargo_update_moves_a_git_branch_dependency_to_the_engines_local_main_which_can_lag_its_tags.md`.

- **A feature crate must name the engine features it needs.** `pdfcer-gui-3d` compiled only because another crate enabled `pdfcer-threed/3d`, and only the no-OCR clippy gate saw it. After any crate move, read the new crate's own `Cargo.toml` against the engine crates it imports. RAG: `D:/dev/rag/rust/a_feature_crate_that_needs_an_engine_feature_must_name_it_because_feature_unification_hides_the_gap_until_a_build_that_leaves_the_other_crate_out.md`.

- **Adding a workspace crate means regenerating `THIRD_PARTY_LICENSES.md`, never hand-adding a line.** Run `cargo about generate about.hbs -o THIRD_PARTY_LICENSES.md`; `check-third-party-licences` compares the generated body, and a hand-added line failed it.
- **`check-core-reexports`' second PASS line (*re-exports no engine crate*) reads only `lib.rs`'s top level.** The engine's `pdfcer_core::vector`, `::pageops` and `::formclip` facade modules are deleted at v0.207.0, so the 383-path list in `tools/gates/core-facades-going.txt` (the first PASS line) is what keeps a path from returning; the second line says nothing about them.
- **sccache's server times out at startup, so a build run plain stalls.** Start cargo with `CARGO_BUILD_RUSTC_WRAPPER=` (empty) to bypass the shared wrapper from `D:\Dev\.cargo\config.toml`; builds then compile uncached.
- **Rewriting a `pdfcer_core` re-export to its owning crate binds the crate's name, not the old module name.** `use pdfcer_core::forms::{self, …}` becomes `use pdfcer_forms::forms::{self, …}` to keep `forms::` paths valid; `use pdfcer_forms::{self, …}` binds `pdfcer_forms` and breaks them.
- **Under full CPU load, every smoke check failing at startup is starvation.**
  The first smoke run of the v0.5.0-dev.20261227.1 release failed all checks the same way: the app
  never got past startup while other work held the machine at 100% CPU. A uniform failure across
  checks is the machine, not the build; re-run when the load drops (it then passed 3 of 3).

- **A full test run can crash rustc at the 20 GB floor.** rustc exited
  0xffffffff on the app crate at 20.4 GB free; an identical re-run passed. The
  20 GB floor is marginal: free more before a whole-workspace test run. D: is at 27 GB free, under the floor.
- **A citation sweep after a move includes `tools/gates/*.list`.**
  `conventions.list` held the old path and failed `check-conventions`.

- **Never duplicate a gate run a subagent already started.** Two `run-all`
  runs writing one log corrupt both, and run-all's child subshells carry
  "run-all.sh" in their command line, so killing "the newer run-all" by
  command line can kill a check inside your own run. Identify a run by its
  top-level PID and parent.

- **Editing any `.rs` or `.toml` during a sweep aborts it.** `ui-verify`
  refuses to run when a source file is newer than its binary (`STALE BINARY`,
  rc=2), and `sweep-full.sh` stops at the next chunk. While a sweep runs, edit
  documents only.

- **33 request rows were cut to three lines or fewer by a documentation trim,
  and about 21 of them are still open** (among them O9, O10, O15, O19, O33,
  O48, O49, O68, O72, O73, O104, O106, O121, O133, O156, O160, O171, O181,
  O182, O189, O195). A short row may have lost its cause, its fix and what is
  still open. Before working one, read its full text with
  `git show 7ad3ec1d:OPERATOR_REQUESTS.md` and restore what is still true, in
  the present tense. O174 has been restored.

- **A window raster that lands in the wrong place passes a pixel check.** The
  canvas keeps the older whole-page picture under the window, so the right
  content still shows at the probe. Read the landed window from `canvas-pos
  region=` and check it covers the probe, as `turned_region` does.

- **Nothing may keep a `Weak` to the session.** Every edit, Find and
  recognition reaches `OpenDoc::session` through `Arc::get_mut`, which fails
  while any other `Arc` OR `Weak` exists, and the refusal is traced as
  `session-borrowed` in the open document only: a saved and reopened file is
  unaffected, so a check reading the saved file stays green. A cache that must
  name its document keys on `OpenDoc::serial`.

- **Two rectangles arrive at the raster path under the name "region" and
  behave OPPOSITELY as zoom rises.** The visible-rect tier's region is a
  multiple of the **window**, so its device size is constant and it never nears
  `MAX_PIXMAP_EDGE`. The off-page halo union is fixed in the **page's** own
  coordinates, grows with zoom exactly as the sheet does, and being *larger
  than the sheet* strikes the limit **first** — on `fixtures/off-page-object.pdf`
  the union is 1.80× the sheet, so the halo wall lands at raster scale ≈ 45.5
  against the page's ≈ 81.9; on a dense site plan ≈ 6.87. Any fit question must
  be asked about **the rectangle actually being sent**
  (`pdfcer_gui_base::rasterstrategy::region_raster_fits`), never about the page. ⚠ The
  assertion that stays green over this defect is *"the page still draws"* — it
  does. ⚠ And the harness cannot import `MAX_PIXMAP_EDGE` (`ui-verify` has one
  dependency), so every control here is **relational**, never numeric — which
  is also correct, because the number is per-fixture.

- **A seed trace is a one-shot start-up statement, not current state.**
  `off-page-seed mode=… on=…` is emitted while the document opens, *before*
  `PDFCER_DIAG_INVOKE` fires. Grepping it to answer *"is off-page display on
  now?"* reports the start-up default forever and makes a working run look
  inert. The authoritative reading is the per-frame `canvas-halo … offpage=`
  field. ⚠ Beside it: `ui-verify` gives every check its **own** profile
  (`.ui-verify-profiles/<check>/`), so a warm hand-run and a cold harness run
  are different experiments — compare persisted preferences before comparing
  source.

- **A modifier read from the frame instead of the keystroke drops the chord
  exactly when the frame is long — and a test helper hides it.** `egui` keeps
  the modifier state twice: `InputState::modifiers` is the state at the END of
  the frame, and each `Event::Key` carries the state at the KEYSTROKE. One long
  frame — a dense sheet rasterizing — delivers press and release together, so
  the snapshot says `Ctrl` is up while the event says it was down. `app::
  keyboard::commands` has carried a written argument for matching per event for
  some time; **its sibling `collect` in the same file was still on the snapshot,
  for `Ctrl` `+` and `Ctrl` `-`** — so the dropped keystroke was the one that
  relieves a long frame, during the long frame. Now fixed and falsified on both
  arms. ⚠ **18 tests in that module were green over it**, because `key_press`
  writes one `Modifiers` value into the event *and* into `RawInput`, which
  makes the two clocks agree by construction. Any new test about a chord must
  set them apart, in both directions. Grep tell: one expression reading both
  `i.modifiers` and `i.key_pressed`.

- **A census of what the program EMITS cannot be completed, so no check may be
  built on one.** Trace names reach the diagnostic channel by at least four
  routes: a `format!` first token, a bare `"...".to_owned()` literal, an
  `eprintln!` inside `diag`, and helpers like `diag::ui_rect(name)` whose
  argument is a **runtime string no static scan can enumerate at all**. The
  first cut of `check-trace-names`'s mechanism 5 compared documented names
  against a `format!`-only census and immediately accused `ui-rect`, which is
  live. An incomplete census does not merely miss cases — **it blames correct
  code**, and a gate that fails on correct code is a gate somebody switches
  off. The sound shape is the negative one: a plain substring search asking
  only whether a name appears anywhere outside a comment, so the errors are
  missed defects rather than accusations. Loose in the safe direction beats
  precise in the unsafe one.

- **A rung that publishes nothing is a rung no driven check can see, and the
  Escape ladder had one.** Every claimant on `canvas::keys`'s Escape ladder
  emits `canvas-escape outcome=…` — except, until now, the text draft, which
  is the one rung that WRITES what it retires. `text-edit-abandon` is not a
  substitute: its own contract says it is not evidence that anything was lost,
  and it fires whatever ended the draft. The structural cause was a shadowed
  binding (`let vertex_abandoned = vertex_abandoned || …`) that left no named
  result in scope where the outcome arms are written; the rung-scoped name
  `rung_3a_spent` replaces it. ⚠ Renaming that binding is **not** a rename —
  five downstream reads bound to the *un-shadowed* original and the compiler
  says nothing. Grep every use first, and assert the count in the patch.

- **A panel body owns its own scrolling; the dock only styles the bar.** The
  dock's helper sets `ScrollStyle::solid()` and nothing else — it creates no
  `ScrollArea`, so a body taller than its slot lays its remainder out past the
  bottom of the pane and, in a side dock, past the bottom of the **window**.
  Nothing clips and nothing errors. The redaction marking panel shipped with
  its search field, its find-and-mark button, its match-mode pair and its hint
  off screen at 1,100x800, leaving *Mark whole page* — the widest redaction
  offered — as the only reachable way to mark anything. The oracle is one
  comparison, `child.max.y > window_inner.max.y`; no unit test and no gate can
  see it. **A control a driven check will CLICK is published with
  `ui_rect_visible`, never plain `ui_rect`** — then an absent rect means *not
  reachable*, which is the truth and is actionable. And treat any comment
  saying *the host already wraps this* as a claim to grep, not a fact: that
  sentence is what kept the missing area alive through every later read.

- **A harness helper that takes a bare `Rect` cannot be made viewport-aware —
  the signature is the defect.** A rect is in the coordinate space of the
  viewport that drew it, and the apply dialogs are real OS child viewports with
  their own origins. Converting one against `session.frame()` yields a
  plausible desktop point several hundred points away: no error, no
  missed-click report, just an acknowledgement that never takes. Because the
  dialog declares its confirm region only when armed, it presents as *"the
  application declared no `redact-apply-confirm` region"* — a **SKIP**. Both
  redaction checks, one of them the only cover on the most irreversible
  operation the program has, had exercised nothing since the dialogs became
  viewports. `click_region` now takes the region **name**, re-reads the trace
  (it is a change log, so a rect fetched before an intervening click may name
  where the control *was*) and converts through `driving::frame_of`. The
  correct twin was already sitting in `checks/ocr.rs` and was never swept: a
  fix that lives in one copy of a duplicated helper is not a fix.

- **`PDFCER_DIAG_VIEWPORT`'s height is silently clamped to the monitor's work
  area, so a control below the fold CANNOT be revealed by asking for a taller
  window.** Measured 2026-09-16: heights of 2000, 2200 and 2600 all produced the
  **byte-identical** clip rect `[[846.0 821.8] - [1200.0 1406.0]]`, because both
  monitors here are 3440x1440 with a 3440x1392 work area. Nothing is reported
  back — the request simply does not happen. The tell was available at the
  second rung and was nearly read past: **a result uniform at every rung of a
  sweep is a measurement of the probe, not the subject.** A check that asserts
  on a rect it cannot bring into view fails identically on a correct build and a
  broken one, which manufactures an investigation that ends at the harness. So:
  assert the traced **state** for every row (`diag::ui_control` publishes
  `enabled=` whether or not the rect was published), and assert **reachability**
  for at least one row, never for all — *"some row is in the viewport"* catches
  the shipped-unreachable defect, *"all three are"* is a claim about the monitor.
  Full workings in `D:/dev/rag/egui/`. Width was never swept, and a figure quoted
  for the wrong axis is wrong by the aspect ratio.

- **A SKIP is not a FAIL, and nearly every FAIL is a defect in the CHECK — a
  prior, never a verdict.** Load alone removes coverage with nothing turning
  red, so diff skips by NAME and run one; and a session that reads the first
  harness fault as proof of a harness bug stops where a program defect once sat.
- **Anything appended to the print dialog is a SIZE claim, on both axes, and
  there is now a gate for half of it.** A plain `ui.horizontal` lays out past
  the end of its column and reports a `min_rect` that wide, which becomes the
  body's content size and a scrollbar the operator cannot dismiss — he has
  reported that in the same seven words twice. `check-scroll-row-wrapping.sh`
  now fails any non-wrapped row under `pdfcer-gui-printdialog/src/print/` that does not carry
  `// scroll-row-exempt: <reason>`; two rows legitimately do. The vertical half
  has no gate and cannot easily have one: `allocate_ui_with_layout` sizes the
  options column at a **floor**, so a group or a wrapped tab-strip row that
  grows past it overflows silently, and the fitting case reads back the
  allocation rather than the children's real height — there is no trace value
  for the remaining slack. **Smoke-launch off-screen and read `print-body`'s
  `egui_content` against `egui_view` after any edit there, including a
  reworded tab label**: a label's width is the strip's height.

- **A stuck notification toast voids a whole sweep and reports it as SKIP.**
  Windows refuses `SetForegroundWindow` to a background process while anything
  else owns the desktop, so a single `Windows.UI.Core.CoreWindow` belonging to
  `ShellExperienceHost` that takes the foreground and never yields turns every
  check that clicks or types into a skip. It cost 128 of 230 checks in one run,
  from about chunk 121 to the end, and `WM_CLOSE` does not dismiss it. The
  harness names the holder and its pid in **every** refusal — but a `grep` for
  that sentence finds a fraction of them, because the log’s own line-wrapper
  splits the phrase across two lines. Unwrap before counting
  (`' '.join(text.split())`). `target/scratch/toast-watchdog.ps1` dismisses such a
  toast during a run, matched on window class plus the host’s full executable
  path and never on image name.
- **While a sweep runs, no `.rs` and no `.toml` may change, `Cargo.lock`
  included.** `staleness_complaint` (`tools/ui-verify-core/src/launch.rs`, walked over every `tools/ui-verify*` crate by `harness_source_roots`) scans
  those two extensions and aborts every remaining chunk on a binary older than
  its source; a comment-only edit has cost sixty-one checks. Markdown, `.sh` and
  `.py` are not scanned. `tools/ui-verify/sweep-full.sh` drives a copy under
  `target/scratch/drive/`, so a harness-only rebuild may resume; re-derive chunk
  boundaries from `target/scratch/checks.txt`, never a fresh `--list`, which
  renumbers.
- **A commit does not invalidate the build stamp, and the inputs `build.rs`
  declares are why.** It declares `src`, `Cargo.toml`, `../../Cargo.lock`, the
  two icon assets, and `.git/HEAD`, `.git/refs/tags`, `.git/packed-refs`. A
  commit rewrites **`.git/refs/heads/<branch>`** and `.git/logs/HEAD`, and
  neither is declared; `.git/HEAD` itself holds `ref: refs/heads/main` and is
  not touched by a commit at all (measured: its mtime was twelve days older than
  HEAD's commit time). So the rebuild between the release commit and packaging
  is a no-op that ships the pre-commit, dirty stamp; `touch
  crates/pdfcer-gui/build.rs` forces it. A sweep therefore
  never drives the binary that ships — committing relinks it — so the honest
  claim is *against these sources, from this commit's tree*.
- **A symbol that stops being PRODUCED is invisible to every signature-based
  drift gate**: `check-engine-api-drift` and `check-ui-toolkit-drift` compare
  signatures, and a variant whose last constructor was deleted changes nothing
  public. `check-unreachable-refusals` is the cover — it diffs the engine at the
  locked revision against the symbols each `UNREACHABLE-FROM:` marker cites, in
  `tools/gates/unreachable-refusals.txt`. **Read that diff before an `--update`.**
- **Patch a document through a file, never a heredoc, and put no backslash in
  the payload.** The shell mangles non-ASCII prose and backslashes; an escaped
  newline in a non-raw Python triple-quoted string becomes a real newline in an
  f-string; an escaped NUL becomes a real NUL byte. Build the byte with
  `chr(10)`, `assert` the match count, `ast.parse` before running, and anchor on
  a line PREFIX — this prose uses em dashes, and a typed hyphen matches nothing.
- **Cite engine source by symbol name, or pair the line with the pin.** Line
  numbers rot monotonically because `edit.rs` grows at the head, and a rotted
  citation protects its claim: the reader who checks finds plausible code, stops.
- **A doc comment in this repo can be a GATE'S DATA, not narration.**
  `check-conventions.sh` reads `// conventions: <class>` blocks and scores each
  numbered row of the gesture class as answered or not; `check-unreachable-refusals`
  reads `UNREACHABLE-FROM:` markers; `check-verb-coverage` scores a verb
  "consumed" on prose. A comment sweep that looks purely cosmetic took the
  answer rows out of nine surfaces and turned one gate red with no code change.
  Before deleting comments in bulk, grep `tools/gates/` for what parses them.
  The same sweep also took **833 lines carrying the operator's own words**
  out of 351 files — his sentence is why a module is shaped the way it is,
  and no gate watches for it. The oracle is a count, not a diff: comment
  lines carrying the `*"` quote marker, before and after. Measure it with
  `grep -rn '^\s*//.*\*"' --include='*.rs' crates/ tools/ | wc -l`, which reads
  **7,375** over the tree of 2026-09-20. If a comment pass lowers that
  number, it removed evidence, whatever else it removed.
  Those restored paragraphs carry 662 dated lines, 220 star markers and 170
  history phrasings, every one of them inside a block that holds one of his
  quotes. The global rule against dates, decoration and history is about
  narration a reader does not need; it is not a licence to take his sentence
  back out. Judge a comment by whether it carries the `*"` marker first.
- **Ten root documents were deleted on 2026-09-15** — `CONTINUE.md`,
  `DOC_DRIFT.md`, `GLYPH_ADOPTION.md`, `HANDOFF.md`, `HOW_IT_SHOULD_WORK.md`,
  `HOW_IT_WORKS_TODAY.md`, `INTERACTION_GAP.md`, `REVIEW_TRIAGE.md`,
  `SHELL_LAYOUT_PROPOSAL.md`, `SWEEP_REPAIRS.md`. Their conclusions live in the
  documents that remain; what is gone is the argument and the history. Three
  citations of the dead names survive **inside string literals** and were left
  alone because they are code, not comment: `crates/egui-shell/src/theme/contrast.rs:989`
  and `tools/ui-verify-measure/src/checks/dimension_groups.rs:284,316`. Do not go
  looking for the files; `mockups/` cites three more in generated HTML and says
  so in its generator's header.
- **The shared sweep fixture is a compromise.** `fixtures/a1-titleblock.pdf` has
  one page, no AcroForm, no optional content, no transparency, no removable
  font, and its tallest text is about 2.4 px at fit zoom. Each absence is some
  check's unwritten precondition, so a text failure on it is that until measured
  otherwise; give a check its own `const FIXTURE`.
- **A line citation into the engine rots into something that still READS
  correct.** The lock takes pdfcer by branch with no `rev`, so the source moves
  with no command run here. Upstream insertion shifts a file uniformly rather
  than scrambling it, so a drifted number still lands inside readable prose
  about a real function in the right file — `edit.rs` line 48704, written against
  the `/AA` removal, now lands inside `add_image`. **A repair keyed on *does
  this line exist* passes every one of them**; 66 of 92 measured had drifted
  and none dangled. `check-engine-citation.sh` is registered and green, but it
  is a shape checker with a stated blind spot: a bare citation into a SMALL
  engine file — `forms.rs`, `form_script/mod.rs`, `dimension/length_parse.rs`
  — carries a line number a local file could plausibly hold, so nothing sees
  it. Cite by symbol; that is what R5 says and it is the only form that
  survives. The same argument covers `D:\Dev\pdfce\crates\pdfce-gui`: a frozen
  tree is not a frozen-correct one, because its citations kept drifting right
  up to the freeze, so what froze was the error.

- **Three source files sit within fifty lines of the hard limit**, led by
  `crates/pdfcer-gui/src/app/dispatch.rs` and
  `crates/pdfcer-gui-base/src/appaction.rs`, tied at 1,470 against
  `check-file-size.sh`'s 1,500, the third at 1,452. Adding
  one ordinary function to any of them turns a green gate red mid-task, and the remedy R2 requires is
  *find the seam*, never *raise the limit* — which is a refactor, not an edit,
  and it will arrive at the worst moment unless it is done first. The seam for
  each is argued in `DESIGNS.md`, including the ones that have none — and
  knowing which file has no derived seam is what stops a cut being chosen to hit
  a line count.
  Each family crate's `checks/mod.rs` grows by about a dozen lines per driven check registered; re-measure it before adding a check to a family near the cap.
  Re-measure before quoting these:
  `find crates tools -name '*.rs' -not -path '*/target/*' -print0 | xargs -0 wc -l | grep -v ' total$' | sort -rn | head`
  — the `grep -v` is load-bearing, because `xargs` batches and emits one
  `total` line per batch.

- **`check-engine-api-drift` sees only the crates our manifests name,** not
  the crates `pdfcer-core` re-exports. Widening it to those was tried and
  reverted: it pulled in about 14k internal symbols. The list of manifests it reads is typed by hand in `tools/gates/check-engine-api-drift.py`; the lookups moved from base to foundation without it, and the gate stayed silent until the list was fixed by hand.

- **Do not weaken `region_misses_view`**: the O231 guard works from the trace only.
- **`Context::text_edit_focused()` cannot guard Escape**: egui clears focus in `begin_pass`.
- **`diag::trace_changed` emits only on change**, so a plant on a plural arm reddens through the absence arm.
- **`set_focus_lock_filter` must be called every frame**, or it fails silently.
- **The `/Tx` editor lives in base `formtextbox.rs`**; do not fold it back into the forms crate.
- **`Inherited` runs make `WouldMoveNextRun` and `NoPositionOfItsOwn` unreachable at line level** except for rotated text.
- **Ctrl chords are paced at 20 frames per chord**; a check must read `status ... zoom=` keyed on `index=`.
- **Do not apply the repaint-at-dispatch fix for D64.**
- **`drag_observed` is a gesture/harness fact**: a drag counts only when the harness saw the pointer move while down.
- **rustc dies with exit `0xffffffff` under memory pressure or full parallelism.** Keep `CARGO_BUILD_JOBS` at 1-2; after a crash delete `target/release/incremental`.
- **Run the ui-verify sweep without `nice`.** At nice 19 beside another build the app is starved and checks false-FAIL or skip.
- **Never call `capture::window_to_png` in an off-screen drive**: it raises the window and grabs the desktop.
- **Icon colour indices are paint order in the SVG asset**; an edited asset needs its row re-checked, and no test catches it.
- **A new crate is also added to the hand-written clippy `-p` list in `tools/gates/run-all.sh`.** Before designing a Host, list what the moved code reaches; if it is all in base, no Host is needed.

## Do not

- **Do not write to `D:\Dev\pdfcer`.** Read-only until fold-in.
- **Do not order work by what arrived in the engine channel**; order it by what the operator reaches for.
- **Do not run `ui-verify` while the operator is at the machine.** It takes the
  real cursor and keyboard.
- **Do not kill `pdfcer-gui.exe` by image name** — it is his daily PDF reader.
  Kill by PID, verified against its path.
- **Do not drive the published build.** Copy the exe to `target/scratch/drive/`
  and his drawing to `target/scratch/docs/`; a run opens, types and saves.
- **Do not revert an experiment through git.** A reverting verb inside a chained
  command discards uncommitted work in the same file, and a hook refuses it:
  keep a copy, restore from the copy.
- **Do not append to the agent-memory index.** `check-memory-index.sh` caps
  `.claude/agent-memory/pdfcer-gui-engineer/MEMORY.md` at 24,000 bytes and the
  harness truncates from the **end**, dropping the newest rows — the ones a cold
  session most needs. Fold a new lesson into the entry of the same shape, and
  assert the byte count before writing.
- **Do not build S6 deep zoom or tiling.** Measured as a 9x regression.

## Release discipline

1. **Re-measure `FEATURES.md` against the build before packaging.** It is the
   file he reads to know what he has, so a stale row is not an inconvenience,
   it is a report he cannot act on. Every row carries the command that produces
   its figure rather than the figure itself; run those commands, and read the
   three that still carry a bare number — the engine version, the panel count
   and its line citation, and the ribbon's captioned-group count. A row that
   turns out to have been a *claim* rather than a stale figure is corrected in
   place and keeps what it got wrong.
2. **Update the engine first**: `cargo update -p pdfcer-core --precise <full
   hash of the engine tag>`, never without `--precise`: the engine's local
   `main` can be older than its newest tag. `package-portable.py` updates to
   that `main` as its own first step unless told not to: commit `Cargo.lock`,
   then package `--no-update`. A stale
   pin has cost eighteen missing images on his own file.
3. **The order:** commit, `touch crates/pdfcer-gui/build.rs`, rebuild, re-drive
   the checks that read the build stamp against the shipped exe, off-screen smoke
   launch, `package-portable --no-build --no-update`, `tools/android/build-apk.sh`,
   push, `gh release create` with the zip AND the APK as
   `pdfcer-android-<tag>.apk`. Every release carries the APK, phone changes or
   not: he installs from the release page and a release without one reads as a
   stale phone build.
   **Never pass `--prerelease`** — GitHub hides one from `releases/latest`.
4. **Smoke-launch off-screen before every release.** Ninety seconds, and it has
   beaten four thousand unit tests and the whole gate suite to a live defect: a
   geometry change moves where a document OPENS, not only where it can be dragged.
5. **Publish every build worth keeping.** `package-portable.py` rotates the two
   OneDrive slots itself, replacing the older so the previous build survives;
   pass `--slot` only to RETRACT. Read `BUILD-INFO-GUI.txt` back out of **both**
   slots afterwards — a tool's own report is not evidence about its own effect —
   and say which slot holds which build, because the slot name carries no
   version. His install at `C:\Users\Ken\OneDrive\pdfcer\` is never touched, and
   the packager's argument against a release with nothing visible is overruled.
6. **A test that proves WHICH mechanism ran must assert what the WRONG mechanism
   cannot produce.** Falsify it by putting the old call back, never by breaking
   the input.
