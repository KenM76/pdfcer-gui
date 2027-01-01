# UI toolkit pins

Which egui this shell is built against, why each pin stands, and what moving one
costs. `tools/gates/check-ui-toolkit-drift.sh` reads the register table; the
prose is for whoever is deciding whether to bump.

This file never argues for upgrading. Being a release behind is normal and often
correct; being a release behind *without knowing* is the defect, and it is the
one this file and its gate make impossible.

## Why the pins cannot move on their own

`egui = { version = "0.35", … }` is `^0.35` in semver: `>=0.35.0, <0.36.0`. So
`cargo update` resolves the newest `0.35.x` and reports everything current —
truthfully, about a question nobody meant to ask. It cannot reach 0.36, ever,
and no amount of updating will report that 0.36 exists.

`pdfcer-core`, `pdfcer-render` and `pdfcer-print` are the opposite case: **path**
dependencies onto `D:\Dev\pdfcer\`, which move whenever that repository does and
need a drift gate because they change under you. egui needs one because it
changes only when somebody edits this file, and otherwise nothing watches
whether anybody should.

Ask of every dependency: *what would tell me it moved?* For a path dependency, a
diff. For a git pin, a hash. For a caret version requirement, nothing at all —
which is the one that needs an instrument.

## The register

Pinned is what `Cargo.lock` resolved; published is `MAJOR.MINOR` from
`cargo search <crate> --limit 1`.

| crate | pinned | published | status |
|---|---|---|---|
| `egui` | 0.35.0 | 0.38 | deliberately behind — see the 0.37 migration below; 0.38 measured published, its changes not yet surveyed, not adopted |
| `eframe` | 0.35.0 | 0.38 | deliberately behind — one decision with `egui`, never bumped apart; 0.38 measured published, not adopted |
| `egui_tiles` | 0.16.0 | 0.18 | pinned but unused — no consumer, absent from `Cargo.lock` |

### The row shape is the contract

The gate greps these rows, not the prose around them: an argument in a paragraph
that happens to contain the right version number is a gate discharged by
narrative.

- **Cell 1** is the crate, bare or in backticks.
- **Cell 3** carries the published `MAJOR.MINOR` whenever crates.io is ahead of
  the lock. That is the assertion.
- **A pin that resolves to nothing** must carry `unused`, `not used` or
  `no consumer` somewhere in its row.
- Never widen a row past the header's four cells. `check-doc-markup.py` fails
  the build on that, because an unescaped `|` truncates a row silently.

### What the gate checks, and what it refuses to decide

```sh
bash tools/gates/check-ui-toolkit-drift.sh
```

It prints the versions `Cargo.lock` actually resolved, so read its output rather
than trusting the `pinned` column: the manifest states a **requirement**, the
lock states a **fact**, and they answer different questions.

| Part | Network | Asserts |
|---|---|---|
| A0 | no | every egui-family pin in `[workspace.dependencies]` resolves in `Cargo.lock`, or its row declares it unused |
| A | no | a document that names a crate version names the one the lock resolved |
| B | yes | crates.io's newest release is either the pinned one or has a register row |

The crate list is derived by scanning `[workspace.dependencies]` for names
beginning `egui` or `eframe` without a `path =`, never hard-coded — so adopting
`egui_extras` or `egui_plot` brings it under the gate with no edit to the gate,
and it will then demand a row here.

Three behaviours worth knowing before the gate surprises you:

- **It never fails for being behind.** It fails for being behind *unrecorded*.
- **It matches on `MAJOR.MINOR`.** egui publishes patches often, and a gate that
  went red on every patch would train everybody to edit this file without
  reading it. A new minor is the event that deserves a decision.
- **crates.io unreachable prints SKIP and exits 2, not 0.** A check that
  quietly downgrades to the half it could do is how a gate stops running
  unnoticed — and `run-all.sh` classifies on the exit code alone, so the word
  alone bought nothing. An offline run therefore makes the whole roster exit 3,
  which is what "an incomplete run" is supposed to look like.

Falsify it with `bash tools/gates/check-ui-toolkit-drift.sh --self-test`:
twelve arms against synthetic roots and a stub crates.io, needing no network
and reading none of this repository. Two of them assert the behaviours above
by demanding a **green** — a document naming no version at all, and a new
patch release — because a rule that only ever produces red is a rule nobody
has measured the cost of.

Part A binds one document today: `MODES_AND_PANELS.md` names the toolkit its
capability verdicts were measured against, and a bump that leaves that heading
behind turns a measured verdict into an unsourced one. Moving a pin means moving
that heading in the same commit.

## `egui_tiles` — pinned, and not in the build at all

No crate in this workspace depends on it, so Cargo never resolves it and it does
not reach `Cargo.lock`. A published `egui_tiles` 0.18 is therefore of no
consequence to this binary, and its register row is what stops the gate making
it look like one.

The dock is hand-built on `egui` directly, in `crates/egui-shell/src/dock/`. The
reason it had to be: a dock layout here is a plain value that round-trips to a
file, and `egui_tiles`' arena handles are not stable identities across a
restart, so a floating panel that must survive one could not be one of its tiles.
`dock/float.rs` carries the consequence — a float's home is an **address**, four
`usize`s, rebuilt rather than resolved when it goes stale.

Any feasibility verdict elsewhere in the documentation that turns on what
`egui_tiles` can do is a verdict about a library this shell never links.

**The pin stays**: deleting it erases the record of a considered choice, and the
next person reaches for `egui_tiles` again. If it is still unused at fold-in,
delete it then, with a line in `PROJECT_PLAN.md` saying so.

## The 0.37 migration

Re-derive the cost rather than trusting a figure: bump `egui`/`eframe` to 0.37
in `Cargo.toml` on a scratch copy and read `cargo check --workspace --all-targets`
and `cargo clippy -- -D warnings` there. Clippy matters: 0.37 deprecates names
this tree uses hundreds of times, and the gates run clippy at `-D warnings`.

Rust 1.95 is required; the toolchain pin is above it. `egui-wgpu` is not
reached (eframe builds with `glow`), and `egui_tiles` is not linked.

### Silent losses — no compile error marks them

- **`links`**: eframe 0.36 stops enabling it. `ui.hyperlink` in the About
  dialog stops opening a browser.
- **`clipboard`**: eframe 0.37 makes it optional. Without it `Event::Copy`,
  `Event::Paste` and `Event::Cut` never arrive and the OS clipboard is
  unreachable from every text field.

Both go into the eframe feature list in the root `Cargo.toml` in the same
commit as the bump.

### Breaks that reach shipped code

| Change | Where |
|---|---|
| `RawInput::modifiers` removed; modifiers arrive as `Event::ModifiersChanged` and stay set until changed | the test builders below, and `pdfcer-gui-dialoghost::pointerscripted`, which must also send `ModifiersChanged(NONE)` when a step ends or a modifier stays held |
| `DroppedFile` is a trait; `dropped_files` holds `Arc<dyn DroppedFile>`; `path()` returns `&Path` | `pdfcer-gui-base::filedrag` reads it; `pointerscripted` builds one and needs its own type implementing the trait |
| `ViewportCommand::Screenshot` takes a callback; `Event::Screenshot` and `UserData` are gone | `pointerscripted`'s shot path: a restructure through `request_screenshot` and a channel |
| `Event::MouseWheel` gains `source` | `pointerscripted` |
| `scroll_area::State::offset` is private; `clamped_offset()` / `unclamped_offset()` | `canvas::present` — rubber-band overshoot makes the two differ, so this is a canvas-scroll risk |
| `TextEdit::{horizontal,vertical}_align` → `.align(Align2)` | the page box, `formtextbox` |
| `WidgetType` → `Role`; `WidgetInfo` takes a `Role`; `.typ` → `.role`; `SelectableLabel` and `Other` have no `Role` of that name | `egui-shell` dock, menu, ribbon, tab strip, and `panels::align` — ui-verify reads roles, so the choice of `Role::Tab` versus `Role::Button` is visible to checks |
| `Panel::{left,right,top,bottom}` take a salt; the id becomes the parent's `scope_id().with_salt(..)` | five callers pass an `Id::new(..)`; panel sizes reset once |
| `Atom::custom` and `WidgetAtomResponse::rect` take an `IdSalt`; `AtomLayoutResponse` → `WidgetAtomResponse` | `egui-shell` tab icon, ribbon tabs and controls, menu render |
| `Id::new` → `Id::unique` (same hash); `Ui::id()` → `scope_id()` | mechanical, about 280 sites |

`RawInput::modifiers` test builders: `app::keyboard`, `pdfcer_gui_statusbar`,
`canvas::textedit::keys`, `canvas::textsel::clipboard`, `canvas::dimdrag` tests,
`canvas::moving::nudge` tests, `settingspages::keys`.

Behaviour changes with no API mark: a press that leaves a widget counts as a
drag; buttons are roomier with larger corner radii, so the ribbon and the dock
move; scrolling is kinetic with rubber-banding; `Cmd+X/C/V` fire only with no
other modifier; a missing glyph draws as tofu; the window caption follows the
egui theme (`Options::sync_window_theme`), which `native-window::caption` also
sets.

### Why the keyboard change is the risky one

The keyboard harness is the hazard.

`app::keyboard::commands` matches each chord against the modifiers carried by its
own `Event::Key`, never against `InputState::modifiers`. Those are different
clocks: the frame-level state is as of the **end of the frame**, an event carries
the state as of the **keystroke**, and they disagree whenever the modifier is
released inside a long frame — the operator taps `Ctrl+Z` in fifty milliseconds
while the application is rasterizing a dense CAD sheet, and the chord matches
nothing. Reading the frame snapshot there is a defect this project has already
shipped, and it presented as harness flakiness rather than as a bug.

The regression test that pins the fix constructs exactly that disagreeing frame:
a `Ctrl+Z` key event carrying `Modifiers::COMMAND`, then `RawInput::modifiers`
set empty before the frame ends. **0.36 removes the field that test needs**,
which is upstream enforcing the same rule — and it means the bump rewrites the
harnesses that prove the keyboard path right at the same moment it changes the
platform beneath them. A green `cargo check` is not a report of working software
here; R1 applies with unusual force.

### The decision, and what would change it

**Stay on 0.35 until the bump can be verified by driving the binary.** The
operator uses `pdfcer-gui.exe` daily as his PDF reader; an unverified keyboard
change ships a dead Delete key to his working machine.

What the bump needs, when the machine is free:

1. The mechanical fixes the scratch `cargo check` above enumerates.
2. The full `tools/ui-verify` sweep — `chords`, and every modifier-bearing
   gesture: `Ctrl`-drag and `Ctrl`+`Shift`-drag on markup nodes, `Shift`-extended
   selection and marquee, `Alt` on measure and vertex routing, `Shift` on page
   drag, and the clipboard chords.
3. A driven check on dropping a file onto the window, on OS copy and paste
   in a text field, and on the About link.
4. A screenshot comparison of the dock and the ribbon, because a minor egui
   release moves layout and a layout defect has exactly one oracle.
5. Before any of that is trusted: one known-red check run through the
   rewritten off-screen driver, because the driver itself changed.

The edit is about a day and the verification rather more, which is the
correct ratio for this change.
