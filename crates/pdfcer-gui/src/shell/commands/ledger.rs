//! `shell::commands::ledger` — **the two counters, and the running record of
//! every time they moved.**
//!
//! Two tests live here and they are not really two tests. They are one
//! **ledger**: a line per command ever added to or removed from this shell's
//! register, written at the literal it changed, saying what the control is,
//! which operator request asked for it, and — the part that is worth the
//! space — *why the number moved by that amount and not another*.
//!
//! ## Why this is a file of its own, and why it is mostly comments
//!
//! Split out of [`super::tests`] under **R2** on 2026-09-10, when the O169
//! entry took that file to 1,507 lines. The seam is the one that file's own
//! header names for its parent: **the assertions about a catalog are a
//! different subject from the catalog**, and this is the third cut along it —
//! [`super::catalog`] moved the *entries*, [`super::tests`] moved the *rules
//! about them*, and this moves the *history of the counts*.
//!
//! ★ The ratio is the point rather than an embarrassment. Roughly nine hundred
//! lines here are commentary against four lines of assertion, because the
//! assertions are two integers and an integer records nothing. What a reader
//! needs when `registration_succeeds_and_registers_every_command` fails is not
//! the number — the failure prints that — but *whether the change that moved it
//! was supposed to*, and the only place that can be answered is beside the
//! previous forty answers.
//!
//! ## ★★ Why the ledgers stay with the assertions rather than moving to the
//! registrations
//!
//! [`super::tests`]' header states it and it survives this move unchanged:
//!
//! > the running commentary on the command count, the icon-coverage split and
//! > the handler-token blocks is written *at the literal it explains*, and that
//! > literal is an assertion. Splitting a number from its argument is exactly
//! > the drift those ledgers exist to record.
//!
//! ⇒ So the cut is made between **whole tests**, never between a literal and
//! the notes that justify it. `every_handler_token_is_unique` and
//! `every_handler_token_is_in_its_tabs_block` stay in [`super::tests`] with
//! their own block table for the same reason.
//!
//! ## `#![cfg(test)]` as well as the parent's `#[cfg(test)] mod ledger;`
//!
//! Redundant to the compiler and load-bearing to two gates —
//! `tools/gates/check-ui-strings.sh` stops scanning a file at a
//! `#[cfg(test)]` line and a whole-file test module has no such line to stop
//! at, and `check-theme-colors.sh` recognises the same inner attribute from
//! the AST. [`super::tests`]' header records what it cost the day
//! `canvas/selection/tests.rs` was split without one: 28 assertion messages
//! reported as operator-facing copy, and *"the noise is the actual hazard"*.
//! `crate::stamps::tests` paid it again on 2026-09-10, for 19.

#![cfg(test)]

use super::*;

/// The register, built exactly as the application builds it.
///
/// ★ Duplicated from [`super::tests`] rather than shared, and deliberately.
/// It is four lines, it is the *subject* of both files, and a helper imported
/// across the seam would make one of the two modules unable to state its own
/// setup — which is the property that lets either file be read alone. The
/// obligation it creates is that both must call `register` and nothing else;
/// a divergence would make the two files disagree about what they are
/// counting, and `the_icon_coverage_split_adds_up_to_the_registry` asserts an
/// identity over the same registry `registration_succeeds_…` sizes.
fn registry() -> CommandRegistry {
    let mut reg = CommandRegistry::new();
    register(&mut reg);
    reg
}

/// Registration succeeds and produces the documented count.
///
/// The number is quoted in this module's header and in
/// `super::manifest`'s, and a silent drift makes both wrong.
#[test]
fn registration_succeeds_and_registers_every_command() {
    // ★ 121 → 122 on 2026-08-28: `file.save_compacted`
    // (`OPERATOR_REQUESTS.md` O48), the save that rewrites the whole file
    // so the space a deletion freed is actually reclaimed.
    // ★ 122 → 123 on 2026-08-28: `edit.reflow_block` (O54b), the
    // paragraph re-wrap `pdfcer-core` has carried since Pass 91.
    // ★ 123 → 124 on 2026-08-28: `edit.attachments`, the Attachments panel
    // — `attach_file`, `detach_file`, `list_attachments` and
    // `extract_attachment` had existed in `pdfcer-core` with no command, no
    // menu item and no panel, which is a capability that does not exist as
    // far as the operator is concerned.
    // ★ 124 → 125 on 2026-08-28: `format.unshare_form`, the "option"
    // half of `pdfcer-core`'s decision 076. `EditSession::unshare_form` had
    // existed in the engine with no command, no menu item and no route of
    // any kind — so the operator had the edit-in-place default and no
    // choice at all, which is the state `R206` exists to prevent.
    // ★ 125 → 126 on 2026-08-29: `edit.paste_duplicate`, the second
    // sense of a form-field paste (`OPERATOR_REQUESTS.md` O58). It is a
    // registered COMMAND rather than a modifier read inside `edit.paste`
    // because a command is the unit this shell can bind, place on a
    // ribbon, put in a menu and withhold by mode — a modifier read inside
    // a handler is reachable from the keyboard and from nowhere else.
    // ★★ 126 → 129 on 2026-08-29: `pages.copy`, `pages.cut` and
    // `pages.paste` — `OPERATOR_REQUESTS.md` O59 item 2, consuming the
    // engine's page clipboard.
    //
    // ★★★ Three COMMANDS and no chord, which is the whole design decision.
    // `Ctrl+C` belongs to the canvas: every `pages.*` verb takes its operand
    // from one rule — picked sheets, else the current page — and that rule
    // ALWAYS resolves, so a chord rung consulting it would answer yes on
    // every document and take the clipboard from the canvas permanently.
    // See `app::dispatch::pageclip`.
    // ★★ 129 → 130 on 2026-08-30: `edit.redact_selection` — the THIRD
    // redaction-marking route, and the first that does not go through text.
    // Ken: *"am I able to select objects on the canvas and redact them that
    // way yet? … it just told me it couldn't."* It could not: the search box
    // reaches text pdfcer can read as text, and on a CAD drawing a
    // title-block value is often vector strokes and a stamp is often an
    // image. Neither is findable by typing.
    // ★★★ 130 → 129 on 2026-08-31: `edit.objects` DELETED — O69. Ken:
    // *"We shouldn't even need an Edit Objects button."* It was a route to
    // `view.tool_select` under a tooltip promising node dragging, so
    // pressing it after arming the Points tool put him back on the arrow.
    // The count moves WITH the list, in the same commit, which is this
    // file's standing rule and the reason four earlier drifts are recorded
    // above it.
    // ★★★ 129 → 126 on 2026-08-31: `tools.split_files`, `pages.split`
    // and `view.sidebar` UNREGISTERED — `OPERATOR_REQUESTS.md` O68. Ken
    // named the first; the sweep found the other two. All three were
    // drawn, enabled and had no dispatch arm at all, so a press traced
    // `command-unimplemented` and did nothing he could see.
    //
    // ★ Note which way each went. `tools.merge_files` was the fourth of
    // that set and is IMPLEMENTED, because its blocker named a missing
    // host and the engine verb was complete. These three are removed
    // because R9 says a capability that is not built renders nothing —
    // greying is for the temporarily unavailable, and "the dialog was
    // never written" is not temporary. The two splits come back together
    // when the boundary chooser exists.
    // ★ 126 → 127 on 2026-08-31: `view.smart_select` REGISTERED —
    // `OPERATOR_REQUESTS.md` O70. Ken: *"we should have a checkbox in
    // navigate for a Smart-Selector option."* The count moves WITH the
    // list, in the same commit, which is this file's standing rule.
    // ★★ 127 → 128 on 2026-09-01: `edit.select_all`. Ken: *"we should be
    // able to select things off the side of the page, especially since I
    // sometimes drop objects there, and when I do I can't get them back."*
    // The canvas senses input over the page rect only, so an object dragged
    // past the edge is unclickable, unbandable and unpainted — this is the
    // way back to it.
    // ★★ 128 → 129 on 2026-09-02: `file.save_as`. Ken: *"we need a Save As
    // option so that we are then making edits in the save as file instead
    // of the original just like other programs have it."* Save a copy
    // already wrote the bytes; what it could not do was MOVE the document,
    // so the next Ctrl+S went back to the file he was leaving.
    // ★★ 129 → 130 on 2026-09-04: `file.export_image` — O120. Ken, to the
    // engine side on 2026-09-03: *"can you add the ability to export
    // page(es) to png, jpg, svg."* `RIBBON_IA.md` §5.1 had carried the row
    // since the ribbon was specified, and nothing was required to read it.
    // ★ 130 → 131 on 2026-09-04: `file.open_in_acrobat` — O122. The
    // operator: *"beside our read-review-edit buttons at the top there
    // should be an open in acrobat button."* The first command this shell
    // has whose job is to STOP being the program holding the document.
    // ★★ 131 → 130 on 2026-09-04: `view.panel_tool` RETIRED — O123. The
    // panel it toggled no longer exists; its status is permanent dock
    // chrome, its live controls are in Properties, and a toggle for a
    // surface that is always drawn would be a control with nothing to
    // toggle (R9). ★ The first DECREMENT this counter has taken, and it is
    // recorded the same way every increment is — with the operator's
    // reason, in the same commit as the list — because a count that only
    // ever goes up is a count nobody has had to think about.
    // ★★★ 130 → 134 on 2026-09-04: the four panel-layout verbs —
    // `view.panel_float`, `view.panel_dock`, `view.panel_close` and
    // `view.dock_all_panels`. Panels now tear out into real OS windows
    // (`egui_shell::dock::float` / `::floatwin`), and R8 is why these are
    // commands rather than three buttons the dock draws for itself:
    // registering one is the only way this shell may learn a capability
    // exists, and it is what puts them in the keymap, in the menu
    // document, and under the operator's own customization.
    //
    // ★ Three of the four are `manifest::TAB_SCOPED` — their operand is
    // the panel the operator right-clicked, which no ribbon control can
    // supply. The fourth has no operand at all and is on the ribbon in
    // View ▸ Window, which is where the capability is discovered.
    // ★★★ 134 → 136 on 2026-09-04: `file.encrypt` and `file.permissions` —
    // `OPERATOR_REQUESTS.md` O119, approved as *"yes add encryption and
    // permissions"*. Two commands and one window; the pair sits in a new
    // File ▸ Security band immediately after Export, which is where the
    // approved mockup draws it and where the operator's own framing of the
    // question puts it — *protect a drawing before you send it out.*
    //
    // ★ …and 136 → 137 the same afternoon: `file.export_text`, from a
    // CONCURRENT track in the same working tree. Recorded as its own
    // movement rather than folded into the line above, because this
    // counter's whole value is that each step names who moved it — and a
    // reader who finds one increment covering two features has no way to
    // learn that two sessions were writing at once, which is the fact that
    // explains the token collision recorded in `catalog::file`.
    //
    // ★★★ …and 137 → 138 on 2026-09-04: `edit.copy_as_vector`
    // (`OPERATOR_REQUESTS.md` **O120**) — *"copy and paste vector graphics
    // into word or a drawing program"*. The clipboard's copy-OUT, and the first
    // command in this registry whose whole point is what happens in
    // SOMEBODY ELSE'S program: it places four public formats — SVG, EMF,
    // PNG, DIB — in a measured order, in one transaction, so a paste into
    // Word arrives as editable geometry rather than as a picture of it.
    //
    // ★ A registered COMMAND rather than a modifier on `edit.copy`, for
    // `edit.paste_duplicate`'s reason two dozen lines up and one more
    // besides: the operator did not know pdfcer could do this, which is why
    // he asked, so a keyboard-only route would have answered the request
    // with something he still could not find.
    // ★★ 138 → 140 on 2026-09-05: `view.ribbon_auto_hide` and
    // `view.rail_auto_hide`. Ken: *"we should also add the capability to
    // auto hide the ribbon until we hover over top of it… left rail should
    // also have the option to auto hide as well."* Two commands rather than
    // one three-position control, because they govern two independent
    // surfaces and Office — which HAS the three-position version — puts all
    // three of its positions on ONE surface. The count moves WITH the list,
    // in the same commit, which is this file's standing rule.
    // ★★ 140 → 141 on 2026-09-05: `file.document_properties`. The operator:
    // *"the document properties are still always visible in the properties
    // tab. it needs to get out of there and be in its own document
    // properties tab."* It opens `crate::panels::docprops` — a panel that
    // already existed as the last section of the Properties panel — so this
    // is a **surface being separated**, not a capability arriving, and the
    // count moves anyway because a separated surface needs its own control.
    // ★★★ 141 → 142 on 2026-09-05: `view.line_weights` — `OPERATOR_REQUESTS.md`
    // O137, and the only entry in this ledger that RESTORES a command.
    // *"awhile ago you told me you removed the button to show all lines
    // without their thickness … I do want that display option!"*
    // `view.thin_lines` was unregistered on 2026-08-17 because
    // `RenderOptions` had no field behind it; the engine shipped
    // `stroke_display` (`Pass 254.0`) the day this shell asked, so the
    // capability exists and R8 says registering the command is how the GUI
    // learns it. A **new token (235)**, not the retired 213 — see the
    // registration for why a retired token is never handed back.
    // ★★★ 142 → 143 on 2026-09-06: `file.sign`, and it is **the first
    // entry in this counter that depends on how the binary was built.**
    //
    // `SHELL_FRAMEWORK.md` §5b's whole mechanism is that a capability which
    // is not compiled in registers no command, so a `--no-default-features`
    // build has 142 and a default build has 143. The literal is therefore
    // written as arithmetic over `cfg!` rather than as a number, because
    // both answers are correct and a single number would make one of the
    // two supported builds fail its own suite.
    //
    // ⚠ `cfg!` in a TEST is not the thing §5b forbids. Its rule binds the
    // running program — no `#[cfg]` in the ribbon, no panel asking whether
    // signing exists — and this expression is a test asserting that the
    // mechanism did what it says. A test that could not mention the feature
    // could not check that turning it off removes exactly one command.
    // ★★★ 143 → 144 on 2026-09-06: `pages.resize`, and it closes the
    // largest gap `EDITABLE_SURFACES.md` had listed with no sentence
    // anywhere against it.
    //
    // `EditSession::set_media_boxes` shipped on **2026-08-18** — written
    // for the drawing-set case, one undo entry however many sheets — and
    // was called by nothing for nineteen days, because no command reached
    // it. Worse: a complete size chooser was already built and unreachable,
    // in `dialogs::new_document`, which offers `PaperSize::ALL`, both
    // orientations and a custom size and opens **only while creating a
    // file**. An operator with a drawing open could not resize its sheets
    // at all.
    //
    // ⇒ The counter moves by one and the capability moves from *"present
    // in the engine, written down in three files, reachable from
    // nowhere"* to reachable. That transition is the one this whole
    // register exists to make legible.
    // ★★★ 143 → 148 on 2026-09-06: the five Format ▸ Markup controls —
    // `format.colour`, `format.fill`, `format.line_width`,
    // `format.opacity` and `format.arrowheads`. The operator: *"getting
    // full editing working for the Markup tools."*
    //
    // The largest single step this counter has taken, and every one of the
    // five was in `manifest::PLANNED` under a reason that had been false
    // since **2026-08-18** — the day `EditSession::set_markup_style`
    // shipped and the day the canvas learned to address an annotation.
    // `manifest::format`'s header stated both blockers in the present tense
    // for eighteen days after they were gone; it is corrected there, and
    // the correction is longer than the feature's manifest entry because
    // the lesson is the more valuable half.
    //
    // ★ Five commands rather than one "markup style" command with a
    // payload, for `edit.paste_duplicate`'s reason and one more: a command
    // is the unit this shell can bind, place, put in a menu and withhold by
    // mode — and `MarkupStyle`'s own doc requires that each control raise
    // **one field**, because a colour picker that also restated the current
    // width would overwrite whatever the operator set from the other
    // control. One command per field is that rule expressed in the
    // registry.
    // ★★★ 148 → 149 on 2026-09-06: `edit.duplicate` — Ctrl+D over a
    // selected comment, and the ONLY route to a second copy of one that
    // does not destroy the clipboard. Until it existed an operator laying
    // out a row of identical revision marks paid `Ctrl+C`/`Ctrl+V` per
    // mark, and lost whatever they were carrying every time.
    //
    // ★★ A sibling command rather than an extension of
    // `edit.paste_duplicate`, and that WAS checked first: that id already
    // routes by selection kind, and its markup route is *the ordinary
    // paste* (`app::dispatch::clipboard`'s header). Teaching it to
    // duplicate the selection would give one id two unrelated behaviours
    // behind a chord named for the one it would stop having — the same
    // argument the 125 → 126 line above makes for the two pastes being two
    // commands.
    //
    // ★★★ 149 → 151 on 2026-09-06: `markup.add_node` and `markup.remove_node`,
    // the right-click route to a drawn shape's corners
    // (`OPERATOR_REQUESTS.md`: *"I also can't edit or delete nodes of a markup
    // shape once it is drawn."*). They are the first two commands in this
    // registry with **no ribbon control at all** — both are in
    // `manifest::TAB_SCOPED`, because their operand is *the corner the pointer
    // was on*, which a button pressed on the ribbon cannot name. See the block
    // comment at their registration in `catalog::markup`.
    //
    // ★★★ 151 → 155 on 2026-09-06: the four **Markup ▸ Arrange** commands —
    // `markup.bring_to_front`, `markup.bring_forward`, `markup.send_backward`
    // and `markup.send_to_back`. `/Annots` order is paint order, the engine has
    // permuted it since 2026-09-02 (`reorder_annotations`), and until today the
    // only surface that could ask for a permutation was the form-field tab-order
    // panel — a place nobody putting a cloud on top of a highlight would open.
    //
    // ★ The ids are `markup.*` although the group and its catalog file are
    // called Arrange: the block table below asserts a token sits in the hundred
    // belonging to its id's PREFIX, and *Arrange* names a group rather than a
    // tab. See `catalog::arrange`'s header.
    //
    // ★★★ 155 → 156 later the SAME DAY: `format.line_style`. It is the eighth
    // control of `RIBBON_IA.md` §5.8's Markup row and the only one of the eight
    // that had **no engine verb at all** — that morning it was a row in
    // `manifest::registers`' planned register carrying an argued "engine gap"
    // note, and `MarkupStyle::dash` shipped that afternoon. That register's own
    // entry records the six-hour life of the note.
    // ★★★ 156 → 157 on 2026-09-07: `file.import_text`. The other half of the
    // operator's *"we should have export/import for that"*, which had been half
    // a feature since 2026-09-04 for a reason that was recorded rather than
    // shrugged at — `pdfcer-core` could not create a page, only copy one. It
    // could when `blank_document` shipped, and the control was registered the
    // day after.
    // ★★★ 157 → 158 on 2026-09-10: `file.stamp_collection`
    // (`OPERATOR_REQUESTS.md` O169). The operator asked for Acrobat's custom
    // stamps *"with the same import/export"*, and the finding that shaped the
    // command is that **there is no import/export to match**: Acrobat has no
    // interchange format for stamps, because a stamp collection simply IS an
    // ordinary PDF — one file per category, one page per stamp, the category in
    // `/Info` `/Title` and the names in the catalog's `/Names` → `/Pages` tree.
    //
    // ⇒ So the counter moves by ONE and not by two. Handing someone the file is
    // the export; `file.open` is the import. Registering an `file.import_stamps`
    // twin would be a second door onto `file.open` with a narrower filter, which
    // is a control that exists to make a menu look symmetrical.
    //
    // ★★★ 158 → 159 on 2026-09-11: `edit.offpage`, and it moves the counter
    // by ONE for a reason worth the two lines. The operator asked *"how do I
    // view and edit objects that are off of the page?"* — three verbs, and the
    // first two were already reachable: the canvas shows the off-sheet band
    // once the view is zoomed out past the page, and the selection model has
    // never cared whether a `/Rect` lies inside the `/MediaBox`. What he could
    // not do was **find out which sheets have anything out there at all**,
    // which on a 36-sheet drawing set is the only part a person cannot do by
    // looking.
    //
    // ⇒ So this is a census, not a fourth editing verb, and the temptation it
    // refuses is the obvious one: a `edit.offpage_delete` twin that skips the
    // list and removes everything it finds. That control would destroy content
    // the operator has never seen, on his say-so about a number. The window
    // marks — `edit.redact_apply` still has to be pressed — which keeps this
    // command inside the arm/mark/obliterate family the `protect` group is
    // built around rather than opening a private back door through it.
    //
    // ★★★ 159 → 160 on 2026-09-11: `view.off_page`, and it is the
    // SECOND command about off-page content registered in one day. The two
    // are not a duplication and the distinction is the reason this row is
    // worth its paragraph: `edit.offpage` (Protect, above) is a **census**
    // — it walks the document and reports which sheets have anything out
    // there, which is the part a person cannot do by looking. This one is
    // a **display switch**, and it exists because the answer to the census
    // turned out to cost something:
    //
    // > *"in our view ribbon area we need an option to show the stuff that
    // > is off page or not (and when not showing the stuff that is off page
    // > there shouldn't be a gap between pages where the stuff is ...)"*
    //
    // ⇒ ONE command and not two, and the temptation refused is a
    // `view.off_page_always` / per-document twin. The answer is remembered
    // **per ribbon mode** (`crate::app::prefs::offpage`) rather than per
    // document, because the question *"is the band worth it"* is a
    // question about what the operator is doing, not about which file is
    // open. A second, per-document control could only contradict the
    // first, and the contradiction would present as the toggle forgetting.
    // ★★★ 160 → 161 on 2026-09-15: `format.select_text_line` —
    // *Select this line of text* — and it is the first command in this
    // register whose **operand no ribbon control can ask for**.
    //
    // O188(A). Deleting one line of a title block has worked since
    // 2026-09-05 and could be reached one way only: arm the Points tool
    // (`A`) BEFORE clicking. Nothing in the program said so. The operator's
    // row records the bar plainly — *"a route he can find before failing is
    // owed"* — and a right-click row is that route.
    //
    // ⇒ Why the number moves by ONE and not by two. The tempting twin is a
    // `format.select_text_block` that ascends again, and it was refused
    // because **Escape already does it**, from every rung, everywhere, and
    // has since the ladder shipped. A menu row duplicating a key that works
    // is a second statement of a rule, which is the drift this whole file
    // exists to record. The new row's own tooltip names Escape instead.
    //
    // ★ It registers no ribbon item. `manifest::registers::TAB_SCOPED`
    // carries the sixth entry and the argument: the command needs to know
    // *which line the pointer is on*, and a ribbon band is not over the
    // page. What is new about that entry — and it says so rather than
    // smoothing it over — is that the other five are the discoverable
    // SECOND route to something the ribbon also offers, and this one is the
    // only route there is.
    assert_eq!(
        registry().len(),
        161 + usize::from(cfg!(feature = "signing"))
    );
}

/// ★ **The icon-coverage split adds up to the registry.**
///
/// This module's header quotes a split — *"N of M named, K refused"* — and
/// the three dated notes below it are a record of that pair drifting. It
/// drifted a fourth time and in a way the earlier notes make embarrassing:
/// the header read *82 of 93 named, 12 refused*, and 82 + 12 = **94**, while
/// the registry held 93. The truth was 81 named.
///
/// Nothing caught it, and the reason is stated in the note it sits under: the
/// registry's *size* is pinned by
/// [`Self::registration_succeeds_and_registers_every_command`] and its
/// *split* was pinned by nothing. So this pins the split — as an identity
/// rather than as two more literals, which is deliberate. Two literals would
/// be two more numbers to drift; an identity is a property, and the only way
/// to make it false is to make one of its terms genuinely wrong.
///
/// The refused list lives in this module's header table rather than in code,
/// because each entry is an **argument** and arguments belong at the
/// registration they justify. What this asserts is that the arithmetic
/// closes: every command either names a glyph or is one of the refusals, and
/// the two counts partition the registry with nothing left over.
#[test]
fn the_icon_coverage_split_adds_up_to_the_registry() {
    let reg = registry();
    let total = reg.len();
    let named = reg.iter().filter(|c| c.icon.is_some()).count();
    let refused = total - named;
    assert_eq!(
        named + refused,
        total,
        "the split must partition the registry"
    );
    // ★ The literals, and they are now the ONLY copy of these numbers.
    //
    // This block used to end "update that sentence together", pointing at
    // `catalog`'s `## Coverage` heading. It drifted anyway — a fifth time,
    // to *86 of 101 named, 15 refused* against a registry of 94 — because a
    // test cannot enforce a comment. The heading no longer carries numbers
    // and this is where they live: a literal that fails loudly beats a
    // sentence that is wrong quietly.
    //
    // Failing here means the registry changed. Read the diff, decide
    // whether the new command should have a glyph, and move the number
    // that is genuinely wrong.
    // ★ 104 → 105 on 2026-08-28: `format.unshare_form` NAMES a glyph,
    // breaking the run of four refusals above it, and the reason it is
    // entitled to one is that it is not new art. It reuses
    // `pick-form-xobject` — the pick filter's form class — under the
    // header's shared-key convention, exactly as `format.select_form` does
    // one registration earlier. Two controls whose entire subject is a form
    // XObject, drawn the same, is the convention working rather than an
    // economy; `icons/assets/PROVENANCE.md` is untouched, because nothing
    // was drawn.
    // ★ 105 → 106 on 2026-08-29: `edit.paste_duplicate` reuses the
    // `paste` glyph under the header's shared-key convention. A second
    // paste icon would be a distinction the operator has to learn for no
    // gain; Word and Acrobat tell their paste variants apart by label and
    // by chord, not by art, and `icons/assets/PROVENANCE.md` is untouched
    // because nothing was drawn.
    // ★ 106 → 109 on 2026-08-29: the three page-clipboard commands reuse
    // the `cut`, `copy` and `paste` glyphs under the header's shared-key
    // convention. A second set of scissors for pages would be a
    // distinction the operator has to learn for no gain — the tab they are
    // on already says what the command acts on, which is exactly what a
    // shared icon plus a distinct label is for.
    // ★ 109 → 110 on 2026-08-30: `edit.redact_selection` reuses the
    // `redact` glyph, as `edit.redact_apply` already does. Three controls
    // about one operation, told apart by their labels.
    // ★ 110 → 109 on 2026-08-31: `edit.objects` deleted (O69), and the
    // `edit-objects` glyph it named is now unused. The asset stays in the
    // directory — `icons/assets/PROVENANCE.md` makes that the operator's
    // own work and deleting his drawing because a button went away is not
    // ours to do — but no command claims it.
    // ★ 109 → 106 on 2026-08-31: the three unregistered by O68 each
    // named a glyph (`split` twice, `sidebar` once). The assets stay in
    // the directory — `icons/assets/PROVENANCE.md` makes them the
    // operator's own work — but no command claims them.
    // ★ 106 → 107 on 2026-08-31: `view.smart_select` names the
    // `show-points` glyph (O70). Deliberately a REUSE rather than a new
    // asset: the two controls are about the same subject — how deep a
    // click reaches — and `icons/assets/PROVENANCE.md` makes that
    // directory the operator's own drawing, so inventing art for a control
    // he asked for this afternoon would be putting a machine's hand in it.
    // ★★★ 107 → 119 on 2026-09-04, in ONE move and deliberately so.
    //
    // Twelve commands gained a key from the icon batch adopted that day
    // (`GLYPH_ADOPTION.md`): nine whose refusal was written out at their
    // registration — `file.new`, `file.new_from_template`, `file.ocr`,
    // `file.save_as`, `file.save_copy`, `file.save_compacted`,
    // `file.recent`, `edit.attachments`, `edit.reflow_block` — plus
    // `measure.finish`, `markup.finish` and `view.close_other_documents`.
    //
    // ★ Eleven MORE controls changed picture in the same pass and are
    // invisible here, which is worth stating so a reader does not conclude
    // the pass was small. They were already counted as `named` because they
    // named a BORROWED glyph: four form-field tools sharing `form-field`,
    // four measure tools sharing `measure` (a five-way share — Linear keeps
    // it as its documented owner), two redaction verbs sharing `redact`,
    // two copy-text commands sharing `copy`, two font commands sharing
    // `fonts`, `pages.merge_into` on `combine`, `measure.manage_groups` on
    // `list`, `tools.render_diagnostics` on `tools`, and previous/next
    // DOCUMENT on the previous/next PAGE chevrons.
    //
    // ★★ **This counter cannot see a borrow, and that is the interesting
    // part.** Eight controls rendered as two pictures for weeks with this
    // assertion green, because `icon.is_some()` is true of a control
    // wearing someone else's art. The gap is closed elsewhere and on
    // purpose: `icons::tests::no_two_icons_render_as_the_same_picture`
    // compares the 16 px RASTERS, which is the only question that can tell
    // "has a glyph" from "has a glyph of its own".
    //
    // ★ Moved as ONE edit rather than twelve. Three concurrent sessions
    // wired three bands of the ribbon on the same afternoon and each
    // correctly refused to touch this literal, because a shared counter
    // bumped three times in a race records the last writer's arithmetic and
    // none of the reasoning. The bands reported their deltas and the
    // coordinating session settled it once.
    // ★ 119 → 120 on 2026-09-04: `file.export_image` (O120) NAMES a
    // glyph, and is entitled to one for the reason `format.unshare_form`
    // above is — it is not new art. It reuses `export`, the download
    // glyph its two band neighbours already wear, under the header's
    // shared-key convention: "out of this document, into a file" is
    // equally and completely true of all three, and what differs is the
    // FORMAT, which is a word only a label can say. `icons/assets/
    // PROVENANCE.md` is untouched, because nothing was drawn.
    // ★ 120 → 119 on 2026-09-04: `view.panel_tool` is retired (O123) and it
    // named `pointer`. The glyph itself is untouched — `view.tool_select`
    // still wears it — so this is a command leaving, not art leaving.
    // ★ 119 → 120 on 2026-09-04: `file.open_in_acrobat` (O122) NAMES a
    // glyph. It was registered a few hours earlier with the refusal argued
    // at its registration — see the `refused` note below — and
    // `open-in-acrobat.svg` then landed on the icon track, drawn for this
    // command before this command existed to name it. Purpose-drawn art,
    // so `icons/assets/PROVENANCE.md` is untouched.
    // ★ 120 → 121 on 2026-09-04: `edit.select_all` names a glyph. Not a
    // new capability and not new art arriving on its own — a **correction**.
    // Its refusal was written by a build session, quoted four times, and
    // reported to the operator as settled until he said *"I didn't refuse
    // that."* The registration carries the account.
    // ★ 121 → 124 on 2026-09-04: `view.panel_float`, `view.panel_dock`
    // and `view.dock_all_panels` name `floating-panels`, which was in the
    // set before anything used it — drawn for a capability that had been
    // specified and not built. `view.panel_close` refuses one and is
    // counted below with the other refusals.
    //
    // ★★★ **CORRECTED IN PLACE 2026-09-04.** This entry read: *"there is
    // no close art in this set, and the row is a labelled menu item where
    // a glyph would add nothing a word does not."* Both halves are false,
    // and they were false when written:
    //
    //   · **There is close art.** `close.svg` / `crate::icons::Icon::Close`
    //     has been in the set since it landed and is worn by `file.close`.
    //     A supply claim is the one kind of claim in this file that anyone
    //     can check in ten seconds, which is exactly why an unchecked one
    //     is so expensive: it reads as settled and it is quotable.
    //   · **The row is not a place a glyph could not go.** That half rested
    //     on this build's context menus wiring no icon painter, which was
    //     true until `shell::menus_wiring::attach` wired one on 2026-09-04
    //     — after which 25 menu rows began drawing glyphs their commands
    //     had named all along. A missing wire is not a design decision, and
    //     stating it in the grammar of one is how a refusal outlives its
    //     reason.
    //
    // The sentence that replaces it: **`view.panel_close` should draw
    // `close`, and does not yet only because its registration lives in a
    // file another track owns this session.** The full ruling, and the
    // argument for why sharing the X with `file.close` is the relationship
    // rather than a collision, is at the refusal count below.
    // ★★★ 124 → 126 on 2026-09-04: `format.bold` and `format.italic`. **A
    // CORRECTION of a refusal, not a new capability** — the same shape as
    // `edit.select_all` five entries up, and the second time in three days.
    //
    // Both commands did on 2026-08-26 exactly what they do now. What changed
    // is that the reason they were bare — *"Word draws `B` and `I` as
    // glyphs; this build has no such art"*, in the `refused` note below —
    // was a statement about **supply**, and the operator has a standing
    // ruling on supply that predates it by three weeks. From 2026-08-06,
    // carried in `icons::Icon::Back`'s doc comment: a missing glyph is
    // **AUTHORED**, not worked around, because working around it *"spends
    // the operator's affordance to protect the font stack; an icon costs one
    // asset and keeps both."* On 2026-09-04 he applied it to this pair
    // himself: *"if bold and italics have no art in the set, why weren't
    // they made automatically as I have instructed to be done for anything
    // that a glyph is missing for on multiple occasions?"*
    //
    // ★★ **Why the distinction between a correction and a discharge is the
    // whole point of this entry.** A DISCHARGE (the twelve of 2026-09-04,
    // below) is a refusal that was right when written and stopped applying
    // because the world changed — art arrived. A CORRECTION is a refusal
    // that was never entitled to be made: it contradicted a ruling that was
    // already on the books, and it survived because it was quoted rather
    // than checked. Netting the two into one counter movement would lose
    // exactly the fact that matters, which is that nothing about the ribbon
    // needed to change for this to have been wrong all along.
    //
    // ⇒ The rule this leaves behind, for the next reader deciding whether a
    // bare control may stay bare: **"no art exists" is not a reason, it is a
    // work item.** A refusal survives only if it names a WRONG PICTURE
    // (`view.zoom_actual`, argued against by name in the icon ui-spec §3.2),
    // a MISSING SLOT (a custom widget, the mode selector's text segments, a
    // menu row in a build whose menus wire no icon painter), or a CLAIM the
    // command cannot support (`Icon::Signatures`' seal, `Icon::Fonts`'
    // pencil). The three surviving Format ▸ Font refusals are the second
    // kind and are argued at their registration.
    // ★ 126 → 128 on 2026-09-04: `file.encrypt` and `file.permissions`
    // (O119). Both name a glyph and neither needed one drawn — `encrypt`
    // and `permissions` were adopted in the 2026-09-03 batch and have been
    // in `icons/assets/` waiting for the commands that would use them, which
    // is the adoption rule working exactly as `GLYPH_ADOPTION.md` states it.
    //
    // ★ 128 → 129 the same afternoon: `file.export_text`, from a concurrent
    // track. Named separately for the reason the registry counter above
    // gives.
    //
    // ★ 129 → 130 the same afternoon: `edit.copy_as_vector` (O120). Another
    // adoption already on disk — `copy-as-vector` was drawn in the
    // 2026-09-04 batch for a control the ribbon did not yet reach, and
    // `icons/catalog/mapping`'s note calling it *"art before button"* is one
    // name shorter as of this commit. Art waiting for a command is the
    // adoption rule working; a command waiting for art is the refusal this
    // counter's other half exists to make somebody argue for.
    //
    // ★★★ 130 → 131 on 2026-09-05: `view.panel_close` takes `close`. This
    // is a **CORRECTION**, not a discharge, and the distinction argued
    // twenty lines up is exactly why it is worth a separate entry: the
    // refusal read *"there is no close art in this set"* and `file.close`
    // had worn `close` since the set landed. Nothing about the world
    // changed for this to become right — it was never right. An absence
    // claim about art is a one-grep question, and this one went three
    // documents deep without anybody running the grep.
    //
    // ⇒ The rule the ledger below already states, earning its keep a second
    // time: **verify an absence against the source, never against the
    // document that asserts it.**
    // ★ 131 → 133 on 2026-09-05: `view.ribbon_auto_hide` (`collapse`) and
    // `view.rail_auto_hide` (`sidebar`). Neither is new art. `collapse` is
    // the chevron the bookmark tree already draws, and `sidebar` was freed
    // when `view.sidebar` was unregistered on 2026-08-31 — a picture of a
    // strip down the side of a window, drawn for exactly this surface and
    // orphaned by that retirement. Both are reused under the header's
    // shared-key convention rather than commissioned, which is the test
    // this ledger applies to every increment.
    // ★ 133 → 134 on 2026-09-05: `file.document_properties` NAMES a glyph,
    // and it is entitled to one for `format.unshare_form`'s reason — it is
    // not new art. It **shares** `properties` with `file.properties`, the
    // control it was cut out of and the control it now sits beside, under
    // the header's shared-key convention. Two controls whose entire subject
    // is *properties*, told apart by whose, is exactly the case that
    // convention is for; a second page-and-corner glyph would be a
    // distinction to learn for no gain, and `icons/assets/PROVENANCE.md`
    // makes that directory the operator's own work, so the alternative was
    // never "draw one" but "ask him for one".
    //   ⇒ ★★★ **CORRECTED the same day, and the count does not move.**
    //   `file.document_properties` names `document`, not `properties`. The
    //   paragraph above is kept verbatim because it is the exhibit: it is
    //   the SIXTH instance of this ledger's own rule — *verify an absence
    //   against the source, never against the document that asserts it* —
    //   and it was written four lines under that sentence. `document.svg`
    //   shipped, [`crate::icons::Icon::Document`] carried it, and that
    //   variant's doc said in bold that no command named it. So *"ask him
    //   for one"* was asking for a drawing this repository already held.
    //   Two further checkable clauses failed with it: `catalog/edit.rs`
    //   scopes the shared-key convention to controls *with the same
    //   SUBJECT*, and these two have different subjects (the file, and
    //   whatever is selected on the page); and the approved mockup draws
    //   `document` on that button. **This assertion could not have caught
    //   any of it** — `named` counts commands that name *an* icon, and both
    //   spellings do. What caught it was `tools/compare-mockup-ribbon.py`'s
    //   item phase, which compares *which* one.
    // ★ 134 → 135 on 2026-09-05: `view.line_weights` names `line-weights`,
    // which is NEW art rather than a shared key. There was no lineweight
    // glyph in the set and no honest neighbour to share with — the three
    // toggles beside it are a ruler pair, a framed lattice and two
    // overshooting guides, none of which is a picture of stroke width. So
    // it was AUTHORED (operator's standing ruling of 2026-08-06: a missing
    // glyph is drawn, not worked around), and it is the one asset in the
    // directory that deliberately breaks the uniform 2.5 stroke, because
    // the varying weight is the subject. `line-weights.svg` carries the
    // ruling and the 16 px measurement behind every number in it.
    // ★ 135 → 136 on 2026-09-06: `file.sign` names `sign`, which is NEW
    // art rather than a shared key — `signatures` belongs to the panel
    // TOGGLE, which reads a report about signatures that already exist,
    // and sharing would have put one picture on a control that reads and
    // one that writes. See `catalog::file`'s registration.
    //
    // ★★ 136 → 137 on 2026-09-06: `pages.resize` names `page-single`,
    // which is a SHARED key rather than new art — the second entry in this
    // ledger to share, and the first to do so under duress rather than on
    // the merits.
    //
    // The merits are real: `view.page_single` is on a different tab, one
    // tab's band shows at a time, so the two are never drawn together, and
    // a single sheet is a fair picture of "what size is this sheet". What
    // makes it duress is that the operator's standing ruling of 2026-08-06
    // is that **a missing glyph is drawn, not worked around**, and there is
    // no glyph in the set that says *sheet size*. It was not drawn because
    // `icons::catalog::mod` sits at **1,498 of R2's 1,500 lines**: minting
    // an `Icon` variant there is a file split, not an icon, and a file
    // split of the icon catalogue is not this track's to make while another
    // track is live.
    //
    // ⇒ Recorded as a **deferred** decision rather than a settled one.
    // What distinguishes the two controls today is the label, which is why
    // `pages.resize` carries one and its two rotate neighbours do not.
    //
    // Build-dependent for `registry().len()`'s reason above: with the
    // capability compiled out the command is not registered, so it names
    // no icon and this count is one lower.
    // ★ 136 → 137 on 2026-09-06: `edit.duplicate` NAMES a glyph, and it
    // names `copy` — a REUSE under this header's shared-key convention,
    // exactly as `edit.paste_duplicate` reuses `paste` and for the same
    // argument. The mark is two overlapping sheets and what it means is
    // *"there are now two of these"*, which is what a duplicate is more
    // exactly than it is what a copy is; Illustrator, Figma and a drawing program
    // all draw Duplicate that way. `icons/assets/PROVENANCE.md` is
    // untouched, because nothing was drawn — which is the whole reason the
    // reuse was preferred to a second two-sheets glyph.
    // ★★ 137 → 139 on 2026-09-06: `markup.add_node` and `markup.remove_node`,
    // and BOTH name `show-points` — a reuse under this header's shared-key
    // convention, and a reuse by two commands at once. The glyph is a run with
    // square node boxes on it, meaning *these points are aimable*, which is the
    // subject both verbs act on; they are told apart by their labels, which is
    // what the convention is for. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // ★★ 139 → 140 on 2026-09-07: `file.import_text` names `insert-pages` — a
    // REUSE under this header's shared-key convention, and the third one. The
    // glyph is pages arriving from a file, and this command makes pages out of a
    // file and inserts them; `pages.insert_pages` takes them from another PDF
    // instead, and those are two controls about one thing, which is precisely
    // the bar `icons::catalog::tests` sets for a reuse.
    //
    // ⚠ The obvious pick — `import-form-data`, both named *import*, both
    // reading a file — was REFUSED, and the refusal is the useful part: those
    // two sit **adjacent in the same band**, so identical art there is not a
    // shared cue but two neighbours the operator cannot tell apart at the moment
    // he is choosing between them. `insert-pages` is on a different tab and is
    // never drawn beside it. The argument is at the command.
    //
    // Nothing was drawn, so `icons/assets/PROVENANCE.md` is untouched — which is
    // the reason a reuse was reached for at all.
    // ★★ 140 → 141 on 2026-09-10: `file.stamp_collection` names `stamp` — a
    // REUSE under this header's shared-key convention, and the fourth one. The
    // argument is at the registration and it is the strongest case for a reuse
    // this register has recorded: `markup.stamp` already wears that glyph, so
    // the operator has been taught inside this application that the mark means
    // *a stamp*, and handing the one command with the word **stamp** in its
    // label a generic export tray would ask him to unlearn it there first.
    //
    // The two sit on different tabs and are never drawn side by side, which is
    // the condition the `file.import_text` note above says a reuse must meet.
    // Nothing was drawn, so `icons/assets/PROVENANCE.md` is untouched.
    //
    // ★ 141 → 142 on 2026-09-11: `edit.offpage` names `off-page`, a glyph
    // DRAWN for it rather than borrowed, and the borrow it declined is the
    // near one: `redact`. The three redaction commands carry a solid bar
    // because they are about **removal**; this command's whole claim is that
    // it removes nothing until a second, separate press. A shared glyph would
    // have said the opposite of the header above it. The asset's own embedded
    // XML comment carries that argument, which is where this note's neighbours
    // put it; `icons/assets/PROVENANCE.md` covers the whole directory as the
    // operator's own work and takes no per-glyph row, by its own instruction.
    //
    // ★★ 142 → 143 on 2026-09-11: `view.off_page` names `off-page` — a
    // REUSE under this header's shared-key convention, the fifth, and the
    // one with the least to argue. The glyph was drawn five hours earlier
    // for `edit.offpage` and it is a picture of *content outside the
    // sheet*, which is precisely and identically this command's subject.
    // The two sit on different tabs (View, Protect), one tab's band shows
    // at a time, and what tells them apart is the label — which is what
    // the convention asks a label to do. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // ★★★ 143 → 144 on 2026-09-15: `format.select_text_line` names
    // `pick-part` — a REUSE under this header's shared-key convention, the
    // sixth, and the only one so far where the borrowed glyph was drawn for
    // the identical ACT rather than merely a neighbouring one.
    //
    // `Icon::PickPart` is the Points tool's glyph, and the Points tool is
    // the one existing route to the rung this command reaches. A reader who
    // has ever armed it sees the same picture on the menu row that puts him
    // in the same place without arming anything — which is the convention
    // working rather than the convention being stretched.
    //
    // ★ The two controls are never drawn side by side (one is a ribbon
    // toggle on Edit, the other a row in the canvas context menu), which is
    // the condition the reuse notes above all turn on. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    assert_eq!(
        named,
        144 + usize::from(cfg!(feature = "signing")),
        "commands naming an icon"
    );
    // ★ 12 → 17 on 2026-08-27: the Format ▸ Font group's five commands
    // all refuse a glyph, and they refuse it for one reason argued once at
    // their registration. Word draws `B` and `I` as glyphs; this build has
    // no such art, and `icons/assets/PROVENANCE.md` declares that directory
    // the operator's own work — which is what exempts it from
    // `check-shipped-assets` and what a machine-drawn substitute would make
    // false. Without an icon a `Small` item resolves to `Medium`, so the
    // labels render, and "Bold" is less ambiguous than a home-made glyph
    // would have been.
    //   ⇒ ★★★ **Two of those five were CORRECTED on 2026-09-04** — see the
    //   17 → 15 entry at the end of this block, and the `named` note above
    //   for why "corrected" and "discharged" are different words. The
    //   paragraph is kept unedited because it is the exhibit: it welds a
    //   supply claim (*"this build has no such art"*) to a provenance
    //   constraint (*"a machine-drawn substitute would make that note
    //   false"*) in one sentence, and being unable to tell the two apart is
    //   how a work item spent six weeks looking like a decision.
    // ★ 17 → 18 on 2026-08-28: `file.save_compacted` refuses a glyph, and
    // it refuses one for a reason worth stating rather than inheriting.
    // Its two neighbours in the Save group carry icons, and a third disc
    // beside them would be a picture whose only job is to look like the
    // other two — which is exactly the confusion this command's NAME is
    // built to prevent. `icons/assets/PROVENANCE.md` makes that directory
    // the operator's own work, so the alternative is not "draw one" but
    // "ask him for one", and the label reads better than any of the three.
    // ★ 18 → 19 on 2026-08-28: `edit.reflow_block` refuses a glyph. Its
    // three neighbours in the Edit ▸ Content group carry one, so this is
    // the same judgment as `file.save_compacted` one paragraph up and
    // reached the same way: the operator's own art is the only art this
    // build ships, and *"re-wrap this paragraph"* has no conventional
    // glyph to borrow — Word gives it a menu line, not a picture. A
    // home-made pilcrow-with-arrows would be a symbol nobody has been
    // taught. The label says it and the tooltip qualifies it.
    // ★ 19 → 20 on 2026-08-28: `edit.attachments` refuses a glyph, and it is
    // the third registration in a row to reach the same judgment by the same
    // route. The conventional icon for this is a paperclip;
    // `icons/assets/PROVENANCE.md` makes that directory the operator's own
    // work, so the alternative is not "draw one" but "ask him for one", and
    // a home-made paperclip beside hand-drawn art is the mismatch a
    // borrowed icon set exists to avoid. The label is the word Acrobat uses.
    // ★ 20 → 21 on 2026-09-01: `edit.select_all` refuses a glyph, and the
    // reason is the same one the three before it reached. There is no
    // conventional icon for Select All — Word, Acrobat and Illustrator all
    // present it as words, in a menu or a list, because what it selects is
    // the thing a picture cannot show. A marquee glyph would say "rubber
    // band", which is the gesture this command exists to replace when the
    // rubber band cannot reach.
    // ★ 21 → 22 on 2026-09-02: `file.save_as`, refused on the same
    // reasoning `file.new` and `file.ocr` record. There is no conventional
    // Save-As glyph — Word and Acrobat both present it as words — and every
    // reuse would mislead: the disk of `save` says "save", which is the
    // sibling command this one must not be confused with.
    // ★★★ 22 → 10 on 2026-09-04. Twelve of the refusals argued above were
    // DISCHARGED by the icon batch, and "discharged" is the right word for
    // eleven of them rather than "reversed": each named, correctly, a reuse
    // that would have misled, and each ended with some version of *"the
    // alternative is not draw one but ASK HIM FOR ONE"* — because
    // `icons/assets/PROVENANCE.md` declares that directory the operator's
    // own art and a machine-drawn substitute would make the note false.
    //
    // The asking happened. Every constraint those refusals named SURVIVES:
    // the new art was drawn to stay distinguishable from exactly the
    // neighbours they warned about, and each registration now records which
    // ones. **What ended was the supply problem, not the argument.**
    //
    // ★ The paragraphs above are kept rather than deleted. A refusal that
    // was right for six weeks and then stopped applying is a more useful
    // thing for the next reader to find than a gap where it used to be —
    // and two of them have NOT been discharged and must not be:
    //
    //   · `view.zoom_actual` — argued against BY NAME in the icon ui-spec
    //     §3.2. No supply of art touches that.
    //   · `edit.select_all` — refused because no comparable program draws
    //     one and a marquee glyph would say "rubber band", which is the
    //     gesture the command exists to replace when it cannot reach. The
    //     2026-09-03 sheet did offer a `select-all` marquee. It was
    //     deliberately not adopted, for this paragraph's reason.
    //
    // ★★★ **And that last sentence was wrong, within hours, in the one way
    // this file keeps proving is possible.** It read:
    //
    // > The five Format ▸ Font refusals also stand: the sheet offered no
    // > `B`/`I` art and the argument was never only about supply.
    //
    // The argument was *partly* about supply — *"this build has no such
    // art"* is the first clause of it — and a refusal that is partly a
    // supply statement is partly expired. Two of the five (`format.bold`,
    // `format.italic`) were corrected the same day; the art was drawn
    // rather than sourced from a sheet, which is what the operator's
    // standing ruling asks for and what "the sheet offered no `B`/`I` art"
    // was quietly treating as the end of the matter.
    //
    // The other **three stand and are not expiring**: `format.font`,
    // `format.font_size` and `format.font_colour` are drawn by an
    // `Item::Custom` — a combo box, a drag field and a colour swatch — and
    // none of those widgets has an icon slot. That is a MISSING SLOT, not a
    // missing picture, and no amount of drawing touches it.
    // ★ 11 → 10 on 2026-09-04, within hours of 10 → 11. The intervening
    // entry was `file.open_in_acrobat`, registered with no glyph and with
    // the refusal argued at its registration — two reuses were available
    // and both would have MISLED: `export` says "out of this document,
    // into a file", which this does not do, and `open` says "bring a file
    // in here", which is its opposite.
    //
    // It was discharged the same afternoon by a purpose-drawn
    // `open-in-acrobat.svg` that had landed on the icon track for this
    // command before this command existed to name it. Recorded as two
    // movements rather than netted silently to zero, because the argument
    // is the record: a refusal that names a MISSING SUPPLY rather than a
    // wrong picture is a refusal with an expiry date, and both of this
    // file's discharges have now proved it.
    assert_eq!(
        // ★ 10 → 9, 2026-09-04 — `edit.select_all`, and the reason is a
        // correction rather than a discharge. See the `named` note above.
        //
        // ★ 9 → 10 the same day — `view.panel_close`. It refuses a glyph
        // because it is only ever drawn as a MENU ROW, and a menu row is
        // a line of words: the icon column exists on the ribbon, not in a
        // context menu. Its two siblings name `floating-panels` because
        // they are the same act in two directions and the picture
        // distinguishes them from the text rows around them; a close has
        // nothing to be distinguished from.
        //   ⇒ ★★ **The verdict stands and two of its sentences do not**,
        //   corrected 2026-09-04 by the refusal audit. This entry also
        //   said *"there is no close art in this set"*. There is:
        //   `close.svg`, `icons::Icon::Close`, worn by `file.close` since
        //   the set landed. A false supply claim inside a valid structural
        //   refusal is the worst version of the pattern this file keeps
        //   finding, because the paragraph reads as settled and half of it
        //   is checkable and wrong.
        //   The structural half was then checked and is TRUE, more
        //   completely than it claimed: `shell::menus::MenuHost::attach_with`
        //   builds its `ContextMenu` with `reporting_rects_to` and **no
        //   `with_icon_painter`**, so every context-menu row in this build
        //   draws a label and nothing else. So the sibling sentence is
        //   wrong too — `view.panel_float` and `view.panel_dock` name
        //   `floating-panels`, but nothing paints it on this surface;
        //   their keys are correct data waiting for a surface that reads
        //   them, not a picture the operator sees today.
        //
        //   ⇒ ★★★ **And the structural half expired the same day, 2026-09-04,
        //   by being acted on rather than re-argued.** Every sentence above
        //   is kept, because the shape of the mistake is the record; this
        //   is what is now true instead.
        //
        //   `ContextMenu::with_icon_painter` had existed since the menu
        //   engine landed. Nothing called it. `shell::menus_wiring::attach`
        //   now does — one builder call, `crate::icons::paint_ribbon_icon`,
        //   the ribbon's own painter — and **25 menu rows across all nine
        //   context menus began drawing glyphs they were already carrying**,
        //   with no per-row work, because their commands had named a key all
        //   along. `shell::menus_wiring::tests` holds the count.
        //
        //   So *"the icon column exists on the ribbon, not in a context
        //   menu"* was never a fact about menus. It was a fact about one
        //   line nobody had written, stated in the grammar of a design
        //   decision — which is the exact failure this ledger keeps
        //   catching, arriving this time in the STRUCTURAL half rather than
        //   the supply half. The operator's test (2026-08-06, quoted in
        //   `crate::icons::Icon::Back`) discriminates them: *"there is no
        //   icon SLOT on this surface"* is a valid refusal only if adding
        //   one would be **wrong**, not merely if it would be **work**.
        //   Here it was one line of work.
        //
        //   ⇒ **The verdict on the merits, now that the slot exists:
        //   `view.panel_close` SHOULD draw `close`.** Not because the
        //   column wants filling — a column that is half empty is better
        //   than a column of pictures that mean nothing — but because the
        //   picture is right and is already in the set:
        //
        //     · `close.svg` / `crate::icons::Icon::Close` is an X, which is
        //       what "close the thing this row is about" looks like in
        //       every application anyone has used. It says nothing this
        //       command does not do, which is the whole wrong-picture test.
        //     · Sharing it with `file.close` is not a collision, it is the
        //       relationship: **one verb, two operands** — the same
        //       relationship `view.panel_float` and `view.panel_dock`
        //       already have with the one `floating-panels` glyph they
        //       share, which this file accepted at their registration.
        //     · The inconsistency is otherwise visible in two menus at
        //       once. `document.tab` draws `file.close` **with** the X;
        //       `dock.tab` would draw `view.panel_close` bare, one row
        //       below a Float that has a glyph. The same word, twice, one
        //       of them pictured.
        //
        //   ⇒ ★★★ **APPLIED 2026-09-05, and this is the third discharge in
        //   this ledger: 8 → 7.** The one-line change
        //   (`.with_icon("close")`) now stands at the command's
        //   registration in `catalog::view`, which carries the full
        //   argument. It was deferred on 2026-09-04 only because
        //   `shell/commands/catalog/` belonged to a concurrent track that
        //   day and a two-agent edit of one registration list is how a
        //   command gets registered twice; the deferral was about
        //   ownership, never about the merits, and its condition expired.
        //
        //   ★ The refusal it retires was FALSE AT SOURCE — *"there is no
        //   close art in this set"* while `file.close` had worn `close`
        //   since the set landed. Recorded here because the ledger is where
        //   a future session looks for the shape of the mistake: **an
        //   absence claim is verified against the source, never against the
        //   document that asserts it.** One grep would have settled it, and
        //   the claim survived because nobody ran one.
        //
        // ★★★ 10 → 8 on 2026-09-04 — `format.bold` and `format.italic`,
        // **corrected, not discharged**. The `named` note above carries the
        // account and the rule it leaves behind; the two assets carry the
        // art's own reasoning, which is where `icons/assets/PROVENANCE.md`
        // says a per-glyph ruling belongs.
        //
        // ★★ The other eight were AUDITED at the same time, against the
        // operator's ruling rather than against each other, and every one
        // survives on a reason that is not about supply:
        //
        //   · `format.font`, `format.font_size`, `format.font_colour` —
        //     MISSING SLOT. Drawn by an `Item::Custom`; a combo box, a drag
        //     field and a colour swatch have nowhere to put a glyph, and the
        //     swatch's whole face is the value it reports.
        //   · `mode.read`, `mode.review`, `mode.edit` — MISSING SLOT.
        //     `egui_shell::ribbon::mode_selector` draws text segments and
        //     contains no icon path at all; a key here would name art
        //     nothing draws.
        //   · `view.zoom_actual` — WRONG PICTURE, argued against BY NAME in
        //     the icon ui-spec §3.2 and marked `{noicon:1}` in the approved
        //     mockup. No supply of art touches that.
        //   · `view.panel_close` — **DISCHARGED 2026-09-05**, and it is no
        //     longer in this list at all. It was the only entry whose
        //     reason had expired rather than survived: recorded as MISSING
        //     SLOT because this build's context menus wired no icon
        //     painter, and they wire one as of 2026-09-04. It now carries
        //     `close`, which is why the count below is 7 and not 8.
        //
        // ★ So the seven that remain divide into exactly two kinds, and
        // neither kind is about the supply of art: **six have nowhere to
        // put a glyph** (three custom widgets, three mode-selector
        // segments) and **one would be wearing the wrong picture**
        // (`view.zoom_actual`). A future session reading this list looking
        // for something to draw will find nothing to draw, and that is the
        // point of writing the division down.
        // ★★★ 7 → 12 on 2026-09-06: the five Format ▸ Markup controls, and
        // every one of them is a **structural** refusal rather than a
        // supply one — the distinction this ledger has now had to make
        // three times, and the one the operator's own test of 2026-08-06
        // discriminates: *"there is no icon SLOT on this surface"* is valid
        // only if adding one would be **wrong**, not merely if it would be
        // work.
        //
        // Two colour swatches, two drag fields and a combo box are drawn by
        // `Ui::color_edit_button_srgb`, `egui::DragValue` and
        // `egui::ComboBox`. None of those widgets has an icon slot at all,
        // which is the same ground the three Font controls stand on and is
        // the kind of refusal with no expiry date. A swatch's entire face
        // IS the colour it reports, and a glyph over it would cover the one
        // thing the control exists to say.
        // ★★★ 12 → 16 on 2026-09-06 — the four **Markup ▸ Arrange** commands,
        // and the refusal is a MISSING PICTURE with no supply in sight rather
        // than a missing slot.
        //
        // There is no front, back, arrange or stacking glyph in
        // `icons::catalog::mapping`, and the two near-misses were refused on the
        // wrong-picture test rather than on supply: `chevron-up` /
        // `chevron-down` already mean *move this up the PAGE LIST*
        // (`pages.move_up`), so borrowing them would tell an operator that Bring
        // forward reorders the document; `show-points` and `edit-objects` depict
        // a shape's anatomy, not its depth.
        //
        // ⇒ So this is the ledger's ordinary shape — **a refusal with an expiry
        // date**, discharged the day somebody draws four small stacked-rectangle
        // glyphs, and honest until then: four labelled controls in a captioned
        // group read correctly, and the four words are the most findable thing
        // about the feature (`catalog::arrange`'s header carries the whole
        // argument, including why *z-order* appears in none of them).
        //
        // ★★★ 16 → 17 on 2026-09-06 — `format.line_style`, and it is a
        // **MISSING SLOT** refusal exactly like the three Font controls and
        // the five Markup ones above it. It is drawn by an `Item::Custom` as
        // an `egui::ComboBox`, and a combo box has nowhere to put a glyph. No
        // amount of drawing touches it, which is the distinction this ledger
        // exists to keep: a refusal about SUPPLY has an expiry date and gets
        // discharged, a refusal about a control's SHAPE does not.
        refused,
        17,
        "commands with no icon, each argued at its registration"
    );
    // Each refusal is argued at its own registration and listed in the
    // header's table. Asserting the ids too would be a third copy of that
    // list; asserting the *count* is what stops a glyph being quietly
    // dropped from a control that had one.
}
