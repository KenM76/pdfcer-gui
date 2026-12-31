//! `shell::commands::ledger` — **the two counters, and the running record of
//! every time they moved.**
//!
//! Design and rationale: `docs/modules/pdfcer-gui/shell/commands/ledger.md`.

#![cfg(test)]

use super::*;

/// The register, built exactly as the application builds it.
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
    // 121 → 122: `file.save_compacted`
    // (`OPERATOR_REQUESTS.md` O48), the save that rewrites the whole file
    // so the space a deletion freed is actually reclaimed.
    // 122 → 123: `edit.reflow_block` (O54b), the
    // paragraph re-wrap `pdfcer-core` had carried, unreachable, for months.
    // 123 → 124: `edit.attachments`, the Attachments panel
    // — `attach_file`, `detach_file`, `list_attachments` and
    // `extract_attachment` had existed in `pdfcer-core` with no command, no
    // menu item and no panel, which is a capability that does not exist as
    // far as the operator is concerned.
    // 124 → 125: `format.unshare_form`, the "option"
    // half of `pdfcer-core`'s decision 076. `EditSession::unshare_form` had
    // existed in the engine with no command, no menu item and no route of
    // any kind — so the operator had the edit-in-place default and no
    // choice at all, which is the state `R206` exists to prevent.
    // 125 → 126: `edit.paste_duplicate`, the second
    // sense of a form-field paste (`OPERATOR_REQUESTS.md` O58). It is a
    // registered COMMAND rather than a modifier read inside `edit.paste`
    // because a command is the unit this shell can bind, place on a
    // ribbon, put in a menu and withhold by mode — a modifier read inside
    // a handler is reachable from the keyboard and from nowhere else.
    // 126 → 129: `pages.copy`, `pages.cut` and
    // `pages.paste` — `OPERATOR_REQUESTS.md` O59 item 2, consuming the
    // engine's page clipboard.
    //
    // Three COMMANDS and no chord, which is the whole design decision.
    // `Ctrl+C` belongs to the canvas: every `pages.*` verb takes its operand
    // from one rule — picked sheets, else the current page — and that rule
    // ALWAYS resolves, so a chord rung consulting it would answer yes on
    // every document and take the clipboard from the canvas permanently.
    // See `app::dispatch::pageclip`.
    // 129 → 130: `edit.redact_selection` — the THIRD
    // redaction-marking route, and the first that does not go through text.
    // Ken: *"am I able to select objects on the canvas and redact them that
    // way yet? … it just told me it couldn't."* It could not: the search box
    // reaches text pdfcer can read as text, and on a CAD drawing a
    // title-block value is often vector strokes and a stamp is often an
    // image. Neither is findable by typing.
    // 130 → 129: `edit.objects` DELETED — O69. Ken:
    // *"We shouldn't even need an Edit Objects button."* It was a route to
    // `view.tool_select` under a tooltip promising node dragging, so
    // pressing it after arming the Points tool put him back on the arrow.
    // The count moves WITH the list, in the same commit, which is this
    // file's standing rule and the reason four earlier drifts are recorded
    // above it.
    // 129 → 126: `tools.split_files`, `pages.split`
    // and `view.sidebar` UNREGISTERED — `OPERATOR_REQUESTS.md` O68. Ken
    // named the first; the sweep found the other two. All three were
    // drawn, enabled and had no dispatch arm at all, so a press traced
    // `command-unimplemented` and did nothing he could see.
    //
    // Note which way each went. `tools.merge_files` was the fourth of
    // that set and is IMPLEMENTED, because its blocker named a missing
    // host and the engine verb was complete. These three are removed
    // because R9 says a capability that is not built renders nothing —
    // greying is for the temporarily unavailable, and "the dialog was
    // never written" is not temporary. `pages.split` is registered again
    // below; `tools.split_files` waits for a file list in its window.
    // 126 → 127: `view.smart_select` REGISTERED —
    // `OPERATOR_REQUESTS.md` O70. Ken: *"we should have a checkbox in
    // navigate for a Smart-Selector option."* The count moves WITH the
    // list, in the same commit, which is this file's standing rule.
    // 127 → 128: `edit.select_all`. Ken: *"we should be
    // able to select things off the side of the page, especially since I
    // sometimes drop objects there, and when I do I can't get them back."*
    // The canvas senses input over the page rect only, so an object dragged
    // past the edge is unclickable, unbandable and unpainted — this is the
    // way back to it.
    // 128 → 129: `file.save_as`. Ken: *"we need a Save As
    // option so that we are then making edits in the save as file instead
    // of the original just like other programs have it."* Save a copy
    // already wrote the bytes; what it could not do was MOVE the document,
    // so the next Ctrl+S went back to the file he was leaving.
    // 129 → 130: `file.export_image` — O120. Ken, to the
    // engine side: *"can you add the ability to export page(es) to png, jpg,
    // svg."* `RIBBON_IA.md` §5.1 had carried the row
    // since the ribbon was specified, and nothing was required to read it.
    // 130 → 131: `file.open_in_acrobat` — O122. The
    // operator: *"beside our read-review-edit buttons at the top there
    // should be an open in acrobat button."* The first command this shell
    // has whose job is to STOP being the program holding the document.
    // 131 → 130: `view.panel_tool` RETIRED — O123. The
    // panel it toggled no longer exists; its status is permanent dock
    // chrome, its live controls are in Properties, and a toggle for a
    // surface that is always drawn would be a control with nothing to
    // toggle (R9). The first DECREMENT this counter has taken, and it is
    // recorded the same way every increment is — with the operator's
    // reason, in the same commit as the list — because a count that only
    // ever goes up is a count nobody has had to think about.
    // 130 → 134: the four panel-layout verbs —
    // `view.panel_float`, `view.panel_dock`, `view.panel_close` and
    // `view.dock_all_panels`. Panels now tear out into real OS windows
    // (`egui_shell::dock::float` / `::floatwin`), and R8 is why these are
    // commands rather than three buttons the dock draws for itself:
    // registering one is the only way this shell may learn a capability
    // exists, and it is what puts them in the keymap, in the menu
    // document, and under the operator's own customization.
    //
    // Three of the four are `pdfcer_gui_chrome::commandregisters::TAB_SCOPED` — their operand is
    // the panel the operator right-clicked, which no ribbon control can
    // supply. The fourth has no operand at all and is on the ribbon in
    // View ▸ Window, which is where the capability is discovered.
    // 134 → 136: `file.encrypt` and `file.permissions` —
    // `OPERATOR_REQUESTS.md` O119, approved as *"yes add encryption and
    // permissions"*. Two commands and one window; the pair sits in a new
    // File ▸ Security band immediately after Export, which is where the
    // approved mockup draws it and where the operator's own framing of the
    // question puts it — *protect a drawing before you send it out.*
    //
    // …and 136 → 137 the same afternoon: `file.export_text`, from a
    // CONCURRENT track in the same working tree. Recorded as its own
    // movement rather than folded into the line above, because this
    // counter's whole value is that each step names who moved it — and a
    // reader who finds one increment covering two features has no way to
    // learn that two sessions were writing at once, which is the fact that
    // explains the token collision recorded in `catalog::file`.
    //
    // …and 137 → 138: `edit.copy_as_vector`
    // (`OPERATOR_REQUESTS.md` **O120**) — *"copy and paste vector graphics
    // into word or a drawing program"*. The clipboard's copy-OUT, and the first
    // command in this registry whose whole point is what happens in
    // SOMEBODY ELSE'S program: it places four public formats — SVG, EMF,
    // PNG, DIB — in a measured order, in one transaction, so a paste into
    // Word arrives as editable geometry rather than as a picture of it.
    //
    // A registered COMMAND rather than a modifier on `edit.copy`, for
    // `edit.paste_duplicate`'s reason two dozen lines up and one more
    // besides: the operator did not know pdfcer could do this, which is why
    // he asked, so a keyboard-only route would have answered the request
    // with something he still could not find.
    // 138 → 140: `view.ribbon_auto_hide` and
    // `view.rail_auto_hide`. Ken: *"we should also add the capability to
    // auto hide the ribbon until we hover over top of it… left rail should
    // also have the option to auto hide as well."* Two commands rather than
    // one three-position control, because they govern two independent
    // surfaces and Office — which HAS the three-position version — puts all
    // three of its positions on ONE surface. The count moves WITH the list,
    // in the same commit, which is this file's standing rule.
    // 140 → 141: `file.document_properties`. The operator:
    // *"the document properties are still always visible in the properties
    // tab. it needs to get out of there and be in its own document
    // properties tab."* It opens `pdfcer_gui_docprops` — a panel that
    // already existed as the last section of the Properties panel — so this
    // is a **surface being separated**, not a capability arriving, and the
    // count moves anyway because a separated surface needs its own control.
    // 141 → 142: `view.line_weights` — `OPERATOR_REQUESTS.md`
    // O137, and the only entry in this ledger that RESTORES a command.
    // *"awhile ago you told me you removed the button to show all lines
    // without their thickness … I do want that display option!"*
    // `view.thin_lines` had been unregistered because `RenderOptions` had no
    // field behind it; the engine shipped `stroke_display` the day this shell
    // asked, so the capability exists and R8 says registering the command is
    // how the GUI
    // learns it. A **new token (235)**, not the retired 213 — see the
    // registration for why a retired token is never handed back.
    // 142 → 143: `file.sign`, and it is **the first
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
    // 143 → 144: `pages.resize`, and it closes the
    // largest gap `EDITABLE_SURFACES.md` had listed with no sentence
    // anywhere against it.
    //
    // `EditSession::set_media_boxes` — written for the drawing-set case, one
    // undo entry however many sheets — was called by nothing for **nineteen
    // days**, because no command reached it. Worse: a complete size chooser
    // was already built and unreachable,
    // in `dialogs::new_document`, which offers `PaperSize::ALL`, both
    // orientations and a custom size and opens **only while creating a
    // file**. An operator with a drawing open could not resize its sheets
    // at all.
    //
    // ⇒ The counter moves by one and the capability moves from *"present
    // in the engine, written down in three files, reachable from
    // nowhere"* to reachable. That transition is the one this whole
    // register exists to make legible.
    // 143 → 148: the five Format ▸ Markup controls —
    // `format.colour`, `format.fill`, `format.line_width`,
    // `format.opacity` and `format.arrowheads`. The operator: *"getting
    // full editing working for the Markup tools."*
    //
    // The largest single step this counter has taken, and every one of the
    // five was in `pdfcer_gui_chrome::commandregisters::PLANNED` under a reason that had been false
    // since the day `EditSession::set_markup_style` shipped and the canvas
    // learned to address an annotation. ⚠ `ribbontabs::format`'s header went on
    // stating both blockers in the present tense for **eighteen days** after
    // they were gone; the correction there is longer than the feature's
    // manifest entry, because the lesson is the more valuable half.
    //
    // Five commands rather than one "markup style" command with a
    // payload, for `edit.paste_duplicate`'s reason and one more: a command
    // is the unit this shell can bind, place, put in a menu and withhold by
    // mode — and `MarkupStyle`'s own doc requires that each control raise
    // **one field**, because a colour picker that also restated the current
    // width would overwrite whatever the operator set from the other
    // control. One command per field is that rule expressed in the
    // registry.
    // 148 → 149: `edit.duplicate` — Ctrl+D over a
    // selected comment, and the ONLY route to a second copy of one that
    // does not destroy the clipboard. Until it existed an operator laying
    // out a row of identical revision marks paid `Ctrl+C`/`Ctrl+V` per
    // mark, and lost whatever they were carrying every time.
    //
    // A sibling command rather than an extension of
    // `edit.paste_duplicate`, and that WAS checked first: that id already
    // routes by selection kind, and its markup route is *the ordinary
    // paste* (`pdfcer_gui_clipverbs::clipboard`'s header). Teaching it to
    // duplicate the selection would give one id two unrelated behaviours
    // behind a chord named for the one it would stop having — the same
    // argument the 125 → 126 line above makes for the two pastes being two
    // commands.
    //
    // 149 → 151: `markup.add_node` and `markup.remove_node`,
    // the right-click route to a drawn shape's corners
    // (`OPERATOR_REQUESTS.md`: *"I also can't edit or delete nodes of a markup
    // shape once it is drawn."*). They are the first two commands in this
    // registry with **no ribbon control at all** — both are in
    // `pdfcer_gui_chrome::commandregisters::TAB_SCOPED`, because their operand is *the corner the pointer
    // was on*, which a button pressed on the ribbon cannot name. See the block
    // comment at their registration in `catalog::markup`.
    //
    // 151 → 155: the four **Markup ▸ Arrange** commands —
    // `markup.bring_to_front`, `markup.bring_forward`, `markup.send_backward`
    // and `markup.send_to_back`. `/Annots` order is paint order, the engine has
    // permuted it for some time (`reorder_annotations`), and until these four
    // the only surface that could ask for a permutation was the form-field
    // tab-order panel — a place nobody putting a cloud on top of a highlight
    // would open.
    //
    // The ids are `markup.*` although the group and its catalog file are
    // called Arrange: the block table below asserts a token sits in the hundred
    // belonging to its id's PREFIX, and *Arrange* names a group rather than a
    // tab. See `catalog::arrange`'s header.
    //
    // 155 → 156 later the SAME DAY: `format.line_style`. It is the eighth
    // control of `RIBBON_IA.md` §5.8's Markup row and the only one of the eight
    // that had **no engine verb at all** — that morning it was a row in
    // `pdfcer_gui_chrome::commandregisters`' planned register carrying an argued "engine gap"
    // note, and `MarkupStyle::dash` shipped that afternoon. That register's own
    // entry records the six-hour life of the note.
    // 156 → 157: `file.import_text`. The other half of the
    // operator's *"we should have export/import for that"*, which was half a
    // feature for a reason that was recorded rather than shrugged at —
    // `pdfcer-core` could not create a page, only copy one. It could once
    // `blank_document` shipped, and the control followed.
    // 157 → 158: `file.stamp_collection`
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
    // 158 → 159: `edit.offpage`, and it moves the counter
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
    // 159 → 160: `view.off_page`, and it is the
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
    // 160 → 161: `format.select_text_line` —
    // *Select this line of text* — and it is the first command in this
    // register whose **operand no ribbon control can ask for**.
    //
    // O188(A). Deleting one line of a title block already worked and could be
    // reached one way only: arm the Points tool (`A`) BEFORE clicking.
    // Nothing in the program said so. The operator's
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
    // It registers no ribbon item. `pdfcer_gui_chrome::commandregisters::TAB_SCOPED`
    // carries the sixth entry and the argument: the command needs to know
    // *which line the pointer is on*, and a ribbon band is not over the
    // page. What is new about that entry — and it says so rather than
    // smoothing it over — is that the other five are the discoverable
    // SECOND route to something the ribbon also offers, and this one is the
    // only route there is.
    // 161 → 162: `view.text_chunks` REGISTERED —
    // `OPERATOR_REQUESTS.md` O215. Ken: *"we probably need a new selector
    // option we can turn on or off in the sidebar, navigate, and content edit
    // tools."* It draws one box per chunk of a selected text block, which is
    // what makes the chunk a thing an operator can aim at rather than a thing
    // the selection code knows about privately.
    // 162 → 163: `view.ocr_layer` REGISTERED —
    // `OPERATOR_REQUESTS.md` O226. Ken: *"when slid all the way to the right
    // only the text layer is visible."* A seventh `ViewChrome` variant, and
    // the first whose underlying field is not a `bool` — the slider and this
    // toggle are two handles on one `Option<f32>`.
    //
    // It carries NO `#[cfg]`, where its neighbour `file.ocr` does. That is
    // the R8 line drawn in the right place: `file.ocr` runs a recogniser and
    // is absent from a build without one; this READS a layer already in the
    // file, through `text_extract`, which every build has. Gating it on the
    // recogniser would refuse to show an operator the OCR text in a document
    // they were handed — in a build that can already search and copy it.
    // 163 → 164: `file.remove_ocr`, beside `file.ocr` on File ▸ Recognise.
    // 164 → 165: `format.merge_text_runs` (G035), canvas object menu and Format ▸ Selection.
    // 165 → 166: `markup.flatten`, canvas markup menu.
    // 166 → 167: `markup.flatten_page`, Markup ▸ Comments.
    // 167 → 169: `format.dimension_diameter` and `format.dimension_radius`, canvas markup menu.
    // 169 → 170: `pages.crop`, Pages ▸ Transform.
    // 170 → 171: `file.export_tables`, File ▸ Export.
    // 171 → 172: `file.export_word`, File ▸ Export.
    // 172 → 173: `file.purge_password_values`, File ▸ Security.
    // 173 → 174: `pages.bates`, Pages ▸ Stamp.
    // 174 → 175: `pages.bates_remove`, beside it.
    // 175 → 176: `edit.form_repair_fonts` (G070), Forms ▸ Manage.
    // 176 → 177: `edit.align` (O263), Edit ▸ Arrange — the Align and Distribute panel.
    // 177 → 184: the seven one-click aligns beside it, for the Ctrl+Alt+keypad chords.
    // 184 → 185: `edit.insert_3d`, Edit ▸ Insert.
    // 185 → 186: `pages.labels`, Pages ▸ Stamp.
    // 186 → 192: Underline, Strikethrough and the four paragraph aligns, Format ▸ Font.
    // 192 → 193: `markup.paste_image_stamp`, Markup ▸ Notes.
    // 193 → 195: `file.new_from_clipboard` and `pages.insert_from_clipboard`.
    // 195 → 198: `measure.area`, and Show area / Show perimeter on a dimension.
    // 198 → 199: `view.tool_snapshot` (O272), View ▸ Navigate.
    // 199 → 200: `view.snapshot_save_pdf` (O284), the snapshot box's menu.
    // 200 → 201: `pages.split` (O285), Pages ▸ Organise.
    // 201 → 203: `file.export_structure` and `file.import_structure`, File ▸ Export.
    // 203 → 204: `format.move_to_layer`, Format ▸ Selection and four canvas menus.
    // 204 → 205: `markup.attach_file`, Markup ▸ Notes.
    // 205 → 206: `markup.insert_text`, Markup ▸ Notes.
    // 206 → 207: `markup.replace_text`, Markup ▸ Notes.
    // 207 → 208: `markup.sound`, Markup ▸ Notes.
    // 208 → 209: `markup.screen`, Markup ▸ Notes.
    // 209 → 210: `format.split_text_lines`, canvas object menu and Format ▸ Selection.
    // 210 → 211: `view.skip_tiny_details`, View ▸ Display.
    // 211 → 212: `tools.ink_picker`, Tools ▸ Diagnostics.
    // 212 → 213: `file.allow_rc4_edits`, File ▸ Security.
    // 213 → 214: `file.unlock`, File ▸ Security.
    // 214 → 215: `file.remove_metadata`, Security ▸ Protect.
    // 215 → 217: `view.move_to_new_window` and `view.move_to_window`, View ▸ Window.
    // 217 → 218: `file.deskew`, File ▸ Recognise.
    // 218 → 222: the four Edit ▸ Arrange commands on page objects.
    // 222 → 228: the six Format ▸ Nodes commands.
    // 228 → 229: `format.replace_image`, Format ▸ Image.
    // 229 → 230: `edit.insert_link`, Edit ▸ Insert.
    // 230 → 231: `pages.insert_blank`, Pages ▸ Insert.
    // 231 → 232: `tools.bates_files`, Tools ▸ Batch.
    // 232 → 233: `file.ocr_models`, File ▸ Recognise.
    // 233 → 234: `edit.paragraphs`, Edit ▸ Content.
    // 234 → 235: `file.enlarge_scans`, File ▸ Recognise.
    // 235 → 236: `edit.paragraphs_page`, Edit ▸ Content.
    // 236 → 237: `edit.paragraph_here`, Edit ▸ Content.
    // 237 → 238: `edit.word_gap`, Edit ▸ Content.
    // 238 → 239: `format.shrink_images`, Format ▸ Image.
    // +1 more with signing: `file.add_validation_evidence`, File ▸ Security.
    // +1 with timestamp: `file.add_archive_timestamp`, File ▸ Security.
    // 239 → 241: `file.trust_web_sites` and `file.trust_ask_files`, Security ▸ Trust.
    // +1 with 3d: `file.trust_play_3d`, Security ▸ Trust.
    // 241 → 242: `edit.form_use_as_default`, Forms ▸ Manage.
    // 242 → 243: `view.overprint_preview`, View ▸ Display.
    // 243 → 244: `view.output_preview`, View ▸ Panels.
    // 244 → 246: `file.reduce_size` and `file.fit_size`, File ▸ Save.
    // 246 → 247: `tools.compare`, Tools ▸ Compare.
    // 247 → 246: `edit.word_gap` removed; the Content band sets the gap.
    // 246 → 247: `markup.store_appearances`, Markup ▸ Comments.
    // 247 → 248: `view.form_preview`, View ▸ Panels.
    // 248 → 250: `pages.header_footer`, Pages ▸ Stamp; `file.printer_marks`, File ▸ Print.
    // 250 → 251: `file.network_print`, File ▸ Print.
    // 251 → 252: `tools.batch_print`, Tools ▸ Batch.
    // 252 → 253: `markup.remove_stroke`, canvas markup menu.
    // 253 → 255: `edit.copy_snapshot_outlines` and `edit.copy_snapshot_text`, Clipboard tab.
    // 255 → 259: the snapshot region's delete, redact, redact outside and crop.
    // 259 → 260: `view.panel_tags`, View ▸ Panels.
    // 260 → 261: `view.page_boxes`, View ▸ Display.
    // 261 → 263: `markup.add_text` and `markup.paragraphs`, Markup ▸ Content.
    // 263 → 267: Group and Ungroup, on Edit ▸ Arrange and Markup ▸ Arrange.
    // 267 → 269: Continue path and Open path here, Format ▸ Nodes.
    // 269 → 270: `edit.cut_as_vector`, Edit ▸ Clipboard (O435).
    // 270 → 271: `view.highlight_fields`, View ▸ Display.
    // 272 → 273: `view.preflight`, View ▸ Panels.
    // 273 → 277: Fix hairlines, Flatten transparency, Convert colours, Convert
    // to PDF/X, File ▸ Print.
    // 277 → 278: Ink Manager, File ▸ Print.
    // 278 → 279: `markup.callout`, Markup ▸ Notes.
    // 279 → 280: `file.imposition`, File ▸ Print.
    // 280 → 281: `view.exit_read_mode`, the canvas menus.
    assert_eq!(
        registry().len(),
        281 + 2 * usize::from(cfg!(feature = "signing"))
            + usize::from(cfg!(feature = "timestamp"))
            + usize::from(cfg!(feature = "3d"))
    );
}

/// **The icon-coverage split adds up to the registry.**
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
    // The literals, and they are now the ONLY copy of these numbers.
    //
    //
    // Failing here means the registry changed. Read the diff, decide
    // whether the new command should have a glyph, and move the number
    // that is genuinely wrong.
    // 104 → 105: `format.unshare_form` NAMES a glyph,
    // breaking the run of four refusals above it, and the reason it is
    // entitled to one is that it is not new art. It reuses
    // `pick-form-xobject` — the pick filter's form class — under the
    // header's shared-key convention, exactly as `format.select_form` does
    // one registration earlier. Two controls whose entire subject is a form
    // XObject, drawn the same, is the convention working rather than an
    // economy; `icons/assets/PROVENANCE.md` is untouched, because nothing
    // was drawn.
    // 105 → 106: `edit.paste_duplicate` reuses the
    // `paste` glyph under the header's shared-key convention. A second
    // paste icon would be a distinction the operator has to learn for no
    // gain; Word and Acrobat tell their paste variants apart by label and
    // by chord, not by art, and `icons/assets/PROVENANCE.md` is untouched
    // because nothing was drawn.
    // 106 → 109: the three page-clipboard commands reuse
    // the `cut`, `copy` and `paste` glyphs under the header's shared-key
    // convention. A second set of scissors for pages would be a
    // distinction the operator has to learn for no gain — the tab they are
    // on already says what the command acts on, which is exactly what a
    // shared icon plus a distinct label is for.
    // 109 → 110: `edit.redact_selection` reuses the
    // `redact` glyph, as `edit.redact_apply` already does. Three controls
    // about one operation, told apart by their labels.
    // 110 → 109: `edit.objects` deleted (O69), and the
    // `edit-objects` glyph it named is now unused. The asset stays in the
    // directory — `icons/assets/PROVENANCE.md` makes that the operator's
    // own work and deleting his drawing because a button went away is not
    // ours to do — but no command claims it.
    // 109 → 106: the three unregistered by O68 each
    // named a glyph (`split` twice, `sidebar` once). The assets stay in
    // the directory — `icons/assets/PROVENANCE.md` makes them the
    // operator's own work — but no command claims them.
    // 106 → 107: `view.smart_select` names the
    // `show-points` glyph (O70). Deliberately a REUSE rather than a new
    // asset: the two controls are about the same subject — how deep a
    // click reaches — and `icons/assets/PROVENANCE.md` makes that
    // directory the operator's own drawing, so inventing art for a control
    // he has just asked for would be putting a machine's hand in it.
    // 107 → 119, in ONE move and deliberately so.
    //
    // Twelve commands gained a key from one adopted icon batch: nine whose
    // refusal was written out at their
    // registration — `file.new`, `file.new_from_template`, `file.ocr`,
    // `file.save_as`, `file.save_copy`, `file.save_compacted`,
    // `file.recent`, `edit.attachments`, `edit.reflow_block` — plus
    // `measure.finish`, `markup.finish` and `view.close_other_documents`.
    //
    // Eleven MORE controls changed picture in the same pass and are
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
    // **This counter cannot see a borrow, and that is the interesting
    // part.** Eight controls rendered as two pictures for weeks with this
    // assertion green, because `icon.is_some()` is true of a control
    // wearing someone else's art. The gap is closed elsewhere and on
    // purpose: `icons::tests::no_two_icons_render_as_the_same_picture`
    // compares the 16 px RASTERS, which is the only question that can tell
    // "has a glyph" from "has a glyph of its own".
    //
    // Moved as ONE edit rather than twelve. Three concurrent sessions
    // wired three bands of the ribbon on the same afternoon and each
    // correctly refused to touch this literal, because a shared counter
    // bumped three times in a race records the last writer's arithmetic and
    // none of the reasoning. The bands reported their deltas and the
    // coordinating session settled it once.
    // 119 → 120: `file.export_image` (O120) NAMES a
    // glyph, and is entitled to one for the reason `format.unshare_form`
    // above is — it is not new art. It reuses `export`, the download
    // glyph its two band neighbours already wear, under the header's
    // shared-key convention: "out of this document, into a file" is
    // equally and completely true of all three, and what differs is the
    // FORMAT, which is a word only a label can say. `icons/assets/
    // PROVENANCE.md` is untouched, because nothing was drawn.
    // 120 → 119: `view.panel_tool` is retired (O123) and it
    // named `pointer`. The glyph itself is untouched — `view.tool_select`
    // still wears it — so this is a command leaving, not art leaving.
    // 119 → 120: `file.open_in_acrobat` (O122) NAMES a
    // glyph. It was registered a few hours earlier with the refusal argued
    // at its registration — see the `refused` note below — and
    // `open-in-acrobat.svg` then landed on the icon track, drawn for this
    // command before this command existed to name it. Purpose-drawn art,
    // so `icons/assets/PROVENANCE.md` is untouched.
    // 120 → 121: `edit.select_all` names a glyph. Not a
    // new capability and not new art arriving on its own — a **correction**.
    // Its refusal was written by a build session, quoted four times, and
    // reported to the operator as settled until he said *"I didn't refuse
    // that."* The registration carries the account.
    // 121 → 124: `view.panel_float`, `view.panel_dock`
    // and `view.dock_all_panels` name `floating-panels`, which was in the
    // set before anything used it — drawn for a capability that had been
    // specified and not built. `view.panel_close` refuses one and is
    // counted below with the other refusals.
    //
    // **CORRECTED IN PLACE.** This entry read: *"there is no close art
    // in this set, and the row is a labelled menu item where a glyph would
    // add nothing a word does not."* Both halves are false, and they were
    // false when written:
    //
    //   · **There is close art.** `close.svg` / `pdfcer_gui_icons::Icon::Close`
    //     has been in the set since it landed and is worn by `file.close`.
    //     A supply claim is the one kind of claim in this file that anyone
    //     can check in ten seconds, which is exactly why an unchecked one
    //     is so expensive: it reads as settled and it is quotable.
    //   · **The row is not a place a glyph could not go.** That half rested
    //     on this build's context menus wiring no icon painter, which was
    //     true until `shell::menus_wiring::attach` wired one — after which
    //     25 menu rows began drawing glyphs their commands had named all
    //     along. A missing wire is not a design decision, and
    //     stating it in the grammar of one is how a refusal outlives its
    //     reason.
    //
    // The sentence that replaces it: **`view.panel_close` should draw
    // `close`, and does not yet only because its registration lives in a
    // file another track owns this session.** The full ruling, and the
    // argument for why sharing the X with `file.close` is the relationship
    // rather than a collision, is at the refusal count below.
    // 124 → 126: `format.bold` and `format.italic`. **A
    // CORRECTION of a refusal, not a new capability** — the same shape as
    // `edit.select_all` five entries up.
    //
    // Neither command's behaviour changed. What changed is that the reason
    // they were bare — *"Word draws `B` and `I` as glyphs; this build has no
    // such art"*, in the `refused` note below — was a statement about
    // **supply**, and the operator's standing ruling on supply predates it by
    // weeks. Carried in `icons::Icon::Back`'s doc comment: a missing glyph is
    // **AUTHORED**, not worked around, because working around it *"spends
    // the operator's affordance to protect the font stack; an icon costs one
    // asset and keeps both."* He applied it to this pair himself:
    // *"if bold and italics have no art in the set, why weren't
    // they made automatically as I have instructed to be done for anything
    // that a glyph is missing for on multiple occasions?"*
    //
    // **Why the distinction between a correction and a discharge is the
    // whole point of this entry.** A DISCHARGE (the twelve below) is a
    // refusal that was right when written and stopped applying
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
    // 126 → 128: `file.encrypt` and `file.permissions`
    // (O119). Both name a glyph and neither needed one drawn — `encrypt`
    // and `permissions` were adopted in an earlier batch and sat in
    // `icons/assets/` waiting for the commands that would use them, which is
    // the adoption rule working as intended: **art may precede its button;
    // a button waiting on art is the refusal this counter's other half
    // exists to make somebody argue for.**
    //
    // 128 → 129 the same afternoon: `file.export_text`, from a concurrent
    // track. Named separately for the reason the registry counter above
    // gives.
    //
    // 129 → 130 the same afternoon: `edit.copy_as_vector` (O120). Another
    // adoption already on disk — `copy-as-vector` was drawn for a control
    // the ribbon did not yet reach, and `icons/catalog/mapping`'s note
    // calling it *"art before button"* is one name shorter for it.
    //
    // 130 → 131: `view.panel_close` takes `close`. This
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
    // 131 → 133: `view.ribbon_auto_hide` (`collapse`) and
    // `view.rail_auto_hide` (`sidebar`). Neither is new art. `collapse` is
    // the chevron the bookmark tree already draws, and `sidebar` was freed
    // when `view.sidebar` was unregistered — a picture of a strip down the
    // side of a window, drawn for exactly this surface and
    // orphaned by that retirement. Both are reused under the header's
    // shared-key convention rather than commissioned, which is the test
    // this ledger applies to every increment.
    // 133 → 134: `file.document_properties` NAMES a glyph,
    // and it is entitled to one for `format.unshare_form`'s reason — it is
    // not new art. It **shares** `properties` with `file.properties`, the
    // control it was cut out of and the control it now sits beside, under
    // the header's shared-key convention. Two controls whose entire subject
    // is *properties*, told apart by whose, is exactly the case that
    // convention is for; a second page-and-corner glyph would be a
    // distinction to learn for no gain, and `icons/assets/PROVENANCE.md`
    // makes that directory the operator's own work, so the alternative was
    // never "draw one" but "ask him for one".
    //   ⇒ **CORRECTED the same day, and the count does not move.**
    //   `file.document_properties` names `document`, not `properties`. The
    //   paragraph above is kept verbatim because it is the exhibit: it is
    //   the SIXTH instance of this ledger's own rule — *verify an absence
    //   against the source, never against the document that asserts it* —
    //   and it was written four lines under that sentence. `document.svg`
    //   shipped, [`pdfcer_gui_icons::Icon::Document`] carried it, and that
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
    // 134 → 135: `view.line_weights` names `line-weights`,
    // which is NEW art rather than a shared key. There was no lineweight
    // glyph in the set and no honest neighbour to share with — the three
    // toggles beside it are a ruler pair, a framed lattice and two
    // overshooting guides, none of which is a picture of stroke width. So
    // it was AUTHORED (the operator's standing ruling: a missing glyph is
    // drawn, not worked around), and it is the one asset in the
    // directory that deliberately breaks the uniform 2.5 stroke, because
    // the varying weight is the subject. `line-weights.svg` carries the
    // ruling and the 16 px measurement behind every number in it.
    // 135 → 136: `file.sign` names `sign`, which is NEW
    // art rather than a shared key — `signatures` belongs to the panel
    // TOGGLE, which reads a report about signatures that already exist,
    // and sharing would have put one picture on a control that reads and
    // one that writes. See `catalog::file`'s registration.
    //
    // 136 → 137: `pages.resize` names `page-single`,
    // which is a SHARED key rather than new art — the second entry in this
    // ledger to share, and the first to do so under duress rather than on
    // the merits.
    //
    // The merits are real: `view.page_single` is on a different tab, one
    // tab's band shows at a time, so the two are never drawn together, and
    // a single sheet is a fair picture of "what size is this sheet". What
    // makes it duress is that the operator's standing ruling is that **a
    // missing glyph is drawn, not worked around**, and there is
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
    // 136 → 137: `edit.duplicate` NAMES a glyph, and it
    // names `copy` — a REUSE under this header's shared-key convention,
    // exactly as `edit.paste_duplicate` reuses `paste` and for the same
    // argument. The mark is two overlapping sheets and what it means is
    // *"there are now two of these"*, which is what a duplicate is more
    // exactly than it is what a copy is; Illustrator, Figma and a drawing program
    // all draw Duplicate that way. `icons/assets/PROVENANCE.md` is
    // untouched, because nothing was drawn — which is the whole reason the
    // reuse was preferred to a second two-sheets glyph.
    // 137 → 139: `markup.add_node` and `markup.remove_node`,
    // and BOTH name `show-points` — a reuse under this header's shared-key
    // convention, and a reuse by two commands at once. The glyph is a run with
    // square node boxes on it, meaning *these points are aimable*, which is the
    // subject both verbs act on; they are told apart by their labels, which is
    // what the convention is for. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // 139 → 140: `file.import_text` names `insert-pages` — a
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
    // 140 → 141: `file.stamp_collection` names `stamp` — a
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
    // 141 → 142: `edit.offpage` names `off-page`, a glyph
    // DRAWN for it rather than borrowed, and the borrow it declined is the
    // near one: `redact`. The three redaction commands carry a solid bar
    // because they are about **removal**; this command's whole claim is that
    // it removes nothing until a second, separate press. A shared glyph would
    // have said the opposite of the header above it. The asset's own embedded
    // XML comment carries that argument, which is where this note's neighbours
    // put it; `icons/assets/PROVENANCE.md` covers the whole directory as the
    // operator's own work and takes no per-glyph row, by its own instruction.
    //
    // 142 → 143: `view.off_page` names `off-page` — a
    // REUSE under this header's shared-key convention, the fifth, and the
    // one with the least to argue. The glyph was drawn five hours earlier
    // for `edit.offpage` and it is a picture of *content outside the
    // sheet*, which is precisely and identically this command's subject.
    // The two sit on different tabs (View, Protect), one tab's band shows
    // at a time, and what tells them apart is the label — which is what
    // the convention asks a label to do. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // 143 → 144: `format.select_text_line` names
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
    // The two controls are never drawn side by side (one is a ribbon
    // toggle on Edit, the other a row in the canvas context menu), which is
    // the condition the reuse notes above all turn on. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // 144 → 145: `view.text_chunks` names `pick-part` (O215), the seventh
    // reuse and the second of this same glyph. It is the same subject a third
    // time — one chunk of text — and the two commands that now share it are
    // never drawn together either: one is a ribbon toggle, the other a context
    // menu row. Nothing was drawn, so `icons/assets/PROVENANCE.md` is
    // untouched.
    // 145 → 146: `view.ocr_layer` names `recognise-text` (O226), the eighth
    // reuse. The glyph was drawn for `file.ocr`, which *produces* the layer
    // this command *shows*, so it is the same subject at two ends of one act —
    // the closest relationship any reuse under this header has claimed. The
    // pair sits on different tabs (File, View), one tab's band shows at a
    // time, and the labels are what tell them apart. Nothing was drawn, so
    // `icons/assets/PROVENANCE.md` is untouched.
    // 146 → 147: `format.merge_text_runs` names `combine`, shared with
    // `tools.merge_files`; the two are never drawn side by side.
    // 147 → 148: `markup.flatten` names `form-flatten`, shared with
    // `edit.form_flatten`: the same act on a markup instead of a field, and
    // one is a canvas menu row, the other a Forms panel button.
    // 148 → 149: `markup.flatten_page` names `form-flatten` too: the same act
    // on every markup of a page.
    // 149 → 151: `format.dimension_diameter` and `format.dimension_radius`
    // name `measure-radius`, the circular ce dimension tool's own glyph.
    // 151 → 152: `pages.crop` names `page-single`, the sheet it trims.
    // 152 → 153: `file.export_tables` names `export`, as its neighbours do.
    // 153 → 154: `file.export_word` names `export` too.
    // 154 → 155: `file.purge_password_values` names `encrypt`, its band's lock.
    // 155 → 156: `pages.bates` names `stamp`, shared with `file.stamp_collection`.
    // 156 → 157: `pages.bates_remove` names `delete`.
    // 157 → 158: `edit.form_repair_fonts` names `embed-fonts`, shared with
    // `tools.embed_fonts`: both act on the document's fonts, on different tabs.
    // 158 → 166: `edit.align` names `sp-mid-x`, and its seven one-click
    // aligns each name the glyph of the panel button they run.
    // 166 → 167: `edit.insert_3d` names `model-3d`, drawn for it.
    // 167 → 168: `pages.labels` names `list`, shared.
    // 168 → 174: Underline, Strikethrough and the four aligns, each drawn for it.
    // 174 → 175: `markup.paste_image_stamp` names `paste`, shared with `edit.paste`.
    // 175 → 177: the two clipboard-to-pages commands name `paste` too.
    // 177 → 180: `measure.area` and Show area name `measure-area`; Show perimeter
    // names `measure-perimeter`.
    // 180 → 181: `view.tool_snapshot` names `snapshot`, drawn for it.
    // 181 → 182: `view.snapshot_save_pdf` names `save-as`, shared.
    // 182 → 183: `pages.split` names `split`, drawn for it.
    // 183 → 185: the QDF pair name `export` and `import-form-data`, shared.
    // 185 → 186: `format.move_to_layer` names `layers`, shared.
    // 186 → 187: `markup.attach_file` names `attachment`, shared with `edit.attachments`.
    // 187 → 188: `markup.insert_text` names `text-caret`, drawn for it.
    // 188 → 189: `markup.replace_text` names `text-replace`, drawn for it.
    // 189 → 190: `markup.sound` names `sound`, drawn for it.
    // 190 → 191: `markup.screen` names `screen`, drawn for it.
    // 191 → 192: `format.split_text_lines` names `split`, shared with `pages.split`.
    // 192 → 193: `view.skip_tiny_details` names `skip-tiny`, drawn for it.
    // 193 → 194: `tools.ink_picker` names `ink-picker`, drawn for it.
    // 194 → 195: `file.allow_rc4_edits` names `encrypt`, shared.
    // 195 → 196: `file.unlock` names `encrypt`, shared.
    // 196 → 197: `file.remove_metadata` names `delete`, shared.
    // 197 → 199: `view.move_to_new_window` and `view.move_to_window` name
    // `window-new` and `window-move`, drawn for them.
    // 199 → 200: `format.replace_image` names `replace-image`, drawn for it.
    // 200 → 201: `edit.insert_link` names `pick-link`, shared with the pick
    // filter's Link row.
    // 201 → 202: `pages.insert_blank` names `new-document`, shared with `file.new`.
    // 202 → 203: `tools.bates_files` names `stamp`, shared with Pages ▸ Stamp.
    // 203 → 204: `edit.paragraphs` names `paragraphs`, drawn for it.
    // 204 → 205: `edit.paragraphs_page` names `paragraphs`, shared.
    // 205 → 206: `edit.paragraph_here` names `paragraphs`, shared.
    // 206 → 207: `edit.word_gap` names `settings`, shared with `file.settings`.
    // 207 → 208: `format.shrink_images` names `save-compact`, shared.
    // +1 more with signing: `file.add_validation_evidence` names `sign`.
    // 208 → 210: `file.trust_web_sites` names `pick-link`, `file.trust_ask_files`
    // names `open`, both shared. +1 with 3d: `file.trust_play_3d` names `model-3d`.
    // 210 → 211: `edit.form_use_as_default` names `form-field`, shared.
    // 211 → 212: `view.overprint_preview` names `overprint`, drawn for it.
    // 212 → 213: `view.output_preview` shares `overprint`.
    // 213 → 215: `file.reduce_size` and `file.fit_size` share `save-compact`.
    // 215 → 216: `tools.compare` names `compare`, drawn for it.
    // 216 → 215: `edit.word_gap` removed.
    // 215 → 216: `markup.store_appearances` shares `save`.
    // 216 → 217: `view.form_preview` shares `forms`.
    // 217 → 219: `pages.header_footer` shares `text`; `file.printer_marks` shares `print`.
    // 219 → 220: `file.network_print` shares `print`.
    // 220 → 221: `tools.batch_print` shares `print`.
    // 221 → 222: `markup.remove_stroke` shares `show-points`.
    // 222 → 224: the two snapshot copies, each with its own icon.
    // 224 → 228: the region's delete, redact, redact outside and crop share
    // `delete`, `redact`, `redact-selection` and `page-single`.
    // 228 → 229: `view.panel_tags`, with its own icon.
    // 229 → 230: `view.page_boxes`, with its own icon.
    // 230 → 232: `markup.add_text` and `markup.paragraphs` share `add-text`
    // and `paragraphs`.
    // 232 → 233: `edit.cut_as_vector` shares `cut`.
    // 233 → 234: `view.highlight_fields` shares `form-field`.
    // 235 → 236: `view.preflight`, with its own icon.
    // 236 → 240: the four File ▸ Print prepress commands share `preflight`.
    // 240 → 241: Ink Manager shares `preflight` too.
    // 241 → 242: `markup.callout`, with its own icon.
    // 242 → 243: `file.imposition` shares `print`.
    // 243 → 244: `view.exit_read_mode` shares `read-mode`.
    assert_eq!(
        named,
        244 + 2 * usize::from(cfg!(feature = "signing"))
            + usize::from(cfg!(feature = "timestamp"))
            + usize::from(cfg!(feature = "3d")),
        "commands naming an icon"
    );
    // 12 → 17: the Format ▸ Font group's five commands
    // all refuse a glyph, and they refuse it for one reason argued once at
    // their registration. Word draws `B` and `I` as glyphs; this build has
    // no such art, and `icons/assets/PROVENANCE.md` declares that directory
    // the operator's own work — which is what exempts it from
    // `check-shipped-assets` and what a machine-drawn substitute would make
    // false. Without an icon a `Small` item resolves to `Medium`, so the
    // labels render, and "Bold" is less ambiguous than a home-made glyph
    // would have been.
    //   ⇒ **Two of those five were CORRECTED** — see the
    //   17 → 15 entry at the end of this block, and the `named` note above
    //   for why "corrected" and "discharged" are different words. The
    //   paragraph is kept unedited because it is the exhibit: it welds a
    //   supply claim (*"this build has no such art"*) to a provenance
    //   constraint (*"a machine-drawn substitute would make that note
    //   false"*) in one sentence, and being unable to tell the two apart is
    //   how a work item spends weeks looking like a decision.
    // 17 → 18: `file.save_compacted` refuses a glyph, and
    // it refuses one for a reason worth stating rather than inheriting.
    // Its two neighbours in the Save group carry icons, and a third disc
    // beside them would be a picture whose only job is to look like the
    // other two — which is exactly the confusion this command's NAME is
    // built to prevent. `icons/assets/PROVENANCE.md` makes that directory
    // the operator's own work, so the alternative is not "draw one" but
    // "ask him for one", and the label reads better than any of the three.
    // 18 → 19: `edit.reflow_block` refuses a glyph. Its
    // three neighbours in the Edit ▸ Content group carry one, so this is
    // the same judgment as `file.save_compacted` one paragraph up and
    // reached the same way: the operator's own art is the only art this
    // build ships, and *"re-wrap this paragraph"* has no conventional
    // glyph to borrow — Word gives it a menu line, not a picture. A
    // home-made pilcrow-with-arrows would be a symbol nobody has been
    // taught. The label says it and the tooltip qualifies it.
    // 19 → 20: `edit.attachments` refuses a glyph, and it is
    // the third registration in a row to reach the same judgment by the same
    // route. The conventional icon for this is a paperclip;
    // `icons/assets/PROVENANCE.md` makes that directory the operator's own
    // work, so the alternative is not "draw one" but "ask him for one", and
    // a home-made paperclip beside hand-drawn art is the mismatch a
    // borrowed icon set exists to avoid. The label is the word Acrobat uses.
    // 20 → 21: `edit.select_all` refuses a glyph, and the
    // reason is the same one the three before it reached. There is no
    // conventional icon for Select All — Word, Acrobat and Illustrator all
    // present it as words, in a menu or a list, because what it selects is
    // the thing a picture cannot show. A marquee glyph would say "rubber
    // band", which is the gesture this command exists to replace when the
    // rubber band cannot reach.
    // 21 → 22: `file.save_as`, refused on the same
    // reasoning `file.new` and `file.ocr` record. There is no conventional
    // Save-As glyph — Word and Acrobat both present it as words — and every
    // reuse would mislead: the disk of `save` says "save", which is the
    // sibling command this one must not be confused with.
    // 22 → 10. Twelve of the refusals argued above were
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
    //
    //   · `view.zoom_actual` — argued against BY NAME in the icon ui-spec
    //     §3.2. No supply of art touches that.
    //   · `edit.select_all` — refused because no comparable program draws
    //     one and a marquee glyph would say "rubber band", which is the
    //     gesture the command exists to replace when it cannot reach. An
    //     adoption sheet did offer a `select-all` marquee; it was
    //     deliberately not adopted, for this paragraph's reason.
    //
    // **And that last sentence was wrong, within hours, in the one way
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
    // 11 → 10, within hours of 10 → 11. The intervening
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
        // 10 → 9 — `edit.select_all`, and the reason is a correction
        // rather than a discharge. See the `named` note above.
        //
        // 9 → 10 the same day — `view.panel_close`. It refuses a glyph
        // because it is only ever drawn as a MENU ROW, and a menu row is
        // a line of words: the icon column exists on the ribbon, not in a
        // context menu. Its two siblings name `floating-panels` because
        // they are the same act in two directions and the picture
        // distinguishes them from the text rows around them; a close has
        // nothing to be distinguished from.
        //   ⇒ **The verdict stands and two of its sentences do not**,
        //   corrected by the refusal audit. This entry also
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
        //   ⇒ **And the structural half expired too, by being acted on
        //   rather than re-argued.** Every sentence above
        //   is kept, because the shape of the mistake is the record; this
        //   is what is now true instead.
        //
        //   `ContextMenu::with_icon_painter` had existed since the menu
        //   engine landed. Nothing called it. `shell::menus_wiring::attach`
        //   now does — one builder call, `pdfcer_gui_icons::paint_ribbon_icon`,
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
        //   the supply half. The operator's test (quoted in
        //   `pdfcer_gui_icons::Icon::Back`) discriminates them: *"there is no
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
        //     · `close.svg` / `pdfcer_gui_icons::Icon::Close` is an X, which is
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
        //   ⇒ **APPLIED — the third discharge in this ledger: 8 → 7.**
        //   The one-line change (`.with_icon("close")`) stands at the
        //   command's registration in `catalog::view`, which carries the
        //   full argument.
        //
        //   The refusal it retires was FALSE AT SOURCE — *"there is no
        //   close art in this set"* while `file.close` had worn `close`
        //   since the set landed. Recorded here because the ledger is where
        //   a future session looks for the shape of the mistake: **an
        //   absence claim is verified against the source, never against the
        //   document that asserts it.** One grep would have settled it, and
        //   the claim survived because nobody ran one.
        //
        // 10 → 8 — `format.bold` and `format.italic`,
        // **corrected, not discharged**. The `named` note above carries the
        // account and the rule it leaves behind; the two assets carry the
        // art's own reasoning, which is where `icons/assets/PROVENANCE.md`
        // says a per-glyph ruling belongs.
        //
        // The other eight were AUDITED at the same time, against the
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
        //   · `view.panel_close` — **DISCHARGED**, and it is no
        //     longer in this list at all. It was the only entry whose
        //     reason had expired rather than survived: recorded as MISSING
        //     SLOT because this build's context menus wired no icon
        //     painter, and they wire one now. It carries
        //     `close`, which is why the count below is 7 and not 8.
        //
        // So the seven that remain divide into exactly two kinds, and
        // neither kind is about the supply of art: **six have nowhere to
        // put a glyph** (three custom widgets, three mode-selector
        // segments) and **one would be wearing the wrong picture**
        // (`view.zoom_actual`). A future session reading this list looking
        // for something to draw will find nothing to draw, and that is the
        // point of writing the division down.
        // 7 → 12: the five Format ▸ Markup controls, and
        // every one of them is a **structural** refusal rather than a
        // supply one — the distinction this ledger has now had to make
        // three times, and the one the operator's own test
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
        // 12 → 16 — the four **Markup ▸ Arrange** commands,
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
        // 16 → 17 — `format.line_style`, and it is a
        // **MISSING SLOT** refusal exactly like the three Font controls and
        // the five Markup ones above it. It is drawn by an `Item::Custom` as
        // an `egui::ComboBox`, and a combo box has nowhere to put a glyph. No
        // amount of drawing touches it, which is the distinction this ledger
        // exists to keep: a refusal about SUPPLY has an expiry date and gets
        // discharged, a refusal about a control's SHAPE does not.
        //
        // 17 → 18 — `file.remove_ocr`: a supply refusal. `recognise-text`
        // says "add a layer"; no glyph for taking one off exists yet.
        //
        // 18 → 19 — `file.deskew`: a supply refusal. `rotate-cw` is a whole-page
        // quarter turn; no glyph for a small straightening exists yet.
        //
        // 19 → 23 — the four Edit ▸ Arrange commands, for the Markup four's
        // supply refusal above: no stacking glyph exists.
        // 23 → 29 — the six Format ▸ Nodes commands: a supply refusal; no
        // node-kind glyph exists.
        // 29 → 30 — `file.ocr_models`: the download glyph is spent on
        // `export`.
        // 30 → 31 — `file.enlarge_scans`: `zoom-in` would say the view
        // grows; no glyph for more pixels at the same size exists.
        // 31 → 35 — Group and Ungroup on both Arrange groups: a supply
        // refusal; no grouping glyph exists.
        // 35 → 37 — Continue path and Open path here, with the other Format ▸
        // Nodes commands: no node-kind glyph exists.
        refused,
        37,
        "commands with no icon, each argued at its registration"
    );
    // Each refusal is argued at its own registration and listed in the
    // header's table. Asserting the ids too would be a third copy of that
    // list; asserting the *count* is what stops a glyph being quietly
    // dropped from a control that had one.
}
