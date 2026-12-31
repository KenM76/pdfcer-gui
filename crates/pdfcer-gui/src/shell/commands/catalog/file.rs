//! # `shell::commands::catalog::file` — the File tab — opening, saving, exporting, printing, and pdfcer itself
//!
//!
//! ## The split is per TAB, and the reason it was refused before is gone
//!
//! [`super`]'s header argued against exactly this cut:
//!
//! Design and rationale: `docs/modules/pdfcer-gui/shell/commands/catalog/file.md`.

use egui_shell::Command;

use super::super::FILE_RECENT;
use super::command;
use pdfcer_gui_commandtext::text as t;

/// This band's commands, in ribbon order.
pub(super) fn band() -> Vec<Command> {
    vec![
        // **New — first in the band, and it now draws a glyph.**
        //
        // Order: New, Open, Recent, Close. All three reference applications
        // open their File menu with New and follow it with Open, and this is
        // also the useful order — the two ways to *get* a document, then the
        // two ways to get one *back*, then the way to put one away.
        //
        //
        // # What was refused, and why the refusal is spent rather than wrong
        //
        // The refusal ran on `file.ocr`'s reason, which was the one reason on
        // the list that was never about the drawing being hard: `icons/assets/`
        // declares itself the **operator's own art**, and that declaration is
        // exactly what exempts the directory from `check-shipped-assets`'
        // notice surfaces. A machine-drawn SVG added by a build session would
        // have made that provenance note false, and a false provenance note is
        // a worse defect than a control that draws its own word. **That
        // argument was correct and it is still correct.** What changed is not
        // the argument but its premise: the asking happened, the art came back
        // from outside this session, and `icons::catalog`'s own note on the
        // batch records it the same way — *the refusal is spent rather than
        // overturned.* Nothing here was drawn by a build session; the
        // provenance note remains true and `PROVENANCE.md` is untouched.
        //
        // # The part of the old refusal that OUTLIVES it — do not lose this
        //
        // The refusal also named three reuses and rejected each by name, and
        // **those three rejections are still load-bearing**, because they are
        // the shape cues that keep this glyph from converging on a neighbour in
        // a later "consistency" pass. `Icon::New`'s own doc agrees clause for
        // clause, and the four separations it must keep are:
        //
        // * **NOT `properties`** (`document.svg`) — the same square-on page,
        //   but ruled with text and unfolded. That one means *the file already
        //   open*; this one means *a file that does not exist yet*. The FOLD
        //   and the absence of text rules are the cue.
        // * **NOT `insert-pages`** — a tray with an arrow going IN, i.e. pages
        //   into a document that already exists.
        // * **NOT `export`/`upload`** — the import half of the export pair,
        //   which is about a direction of travel this command has none of.
        // * **NOT `new-from-template`**, its immediate ribbon neighbour. The
        //   two deliberately SHARE the folded-corner body and separate on the
        //   interior mark alone: a SOLID PLUS here, a DASHED placeholder frame
        //   there. Solid plus is "empty and yours to fill"; a dashed frame is
        //   "a layout is already here". Even out that one difference and the
        //   two adjacent controls become one control drawn twice.
        //
        // The shared body with `save` is likewise deliberate and likewise
        // separates on the interior mark — one label slot there, a crossed plus
        // here. All of this survives the refusal it was written under.
        //
        // **No enable predicate**, like `file.open` and for the same reason: an
        // operator with nothing open is exactly the operator most likely to
        // want this.
        command("file.new", t::file_new(), 103).with_icon("new-document"),
        // The sized New, immediately after the plain one.
        //
        // Order matters here in the way §5.1's own table does: New, New from
        // template, Open, Recent, Close. The two ways to MAKE a document sit
        // together, then the two ways to get one back, then the way to put one
        // away.
        //
        //
        // **What survives is the pair rule, and it is the whole point of the
        // drawing.** The refusal's own words were that "the two New controls
        // sharing a glyph they do not have would be worse than the two of them
        // reading `New` and `New from template…`" — the hazard it named was
        // never *no glyph*, it was *one glyph on two controls*. That hazard is
        // still live, and `Icon::NewFromTemplate` answers it in the only way
        // that keeps both halves: the two SHARE the folded-corner page on
        // purpose, because a shared silhouette is how a ribbon says two
        // controls belong together, and they separate on the interior mark
        // alone — **a dashed placeholder rectangle here against `new-document`'s
        // solid plus.** The dash is the entire distinction and it is
        // load-bearing: solid plus means "empty, yours to fill", dashed frame
        // means "a layout is already here and you will fill it in". A later
        // pass that solidifies this frame for tidiness recreates exactly the
        // one-control-drawn-twice defect the refusal existed to prevent.
        //
        // Deliberately NOT a second sheet behind the page: that is `copy`'s and
        // `copy-page-text`'s vocabulary and would say this command duplicates
        // something already open, which is precisely what it does not do — a
        // template is on disk, not in the window.
        //
        // **No enable predicate**, for the strongest version of `file.new`'s:
        // an operator with nothing open is not somebody this is tolerated for,
        // they are the operator it exists for.
        command("file.new_from_template", t::file_new_from_template(), 104)
            .with_icon("new-from-template"),
        // No enable predicate, as `file.new`. `paste` is shared with `edit.paste`.
        command("file.new_from_clipboard", t::file_new_from_clipboard(), 107).with_icon("paste"),
        command("file.open", t::file_open(), 100).with_icon("open"),
        command("file.close", t::file_close(), 101)
            .with_icon("close")
            .enabled_when("doc.open"),
        // Recent: its control is the `recent_files` custom item in File > File
        // (see `pdfcer_gui_chrome::manifest::CUSTOM_BACKED`); this is the verb that opens the
        // pick. No enable predicate: `app::recent::menu` greys itself on an empty
        // list. The clock glyph must stay apart from `open`'s folder, `undo`'s arc
        // and `info`'s dot-and-stem.
        command(
            FILE_RECENT,
            pdfcer_gui_base::text::files::file_recent(),
            102,
        )
        .with_icon("recent"),
        //
        // It takes the `save` glyph, and Save-a-copy no longer has to give
        // anything up for it to. Two adjacent controls sharing one key would
        // read as one control drawn twice - this module's own convention - and
        // of the two, the bare `save` body belongs to the one an operator
        // presses fifty times a day without reading the label.
        //
        // **The rule that survives is the one this block was really making,
        // and it is now the family's grammar rather than a tie-break.** All
        // three save controls carry the SAME body — that is what says "these
        // are the same family" — and they separate on ONE interior difference
        // each. Getting that difference evened out in a consistency pass is
        // precisely the "one control drawn twice" failure this note has always
        // been about, only three-ways. The differences, per the glyphs' own
        // docs:
        //
        // * `save` — a bare body, one label slot, no instrument over it.
        // * `save-as` — the body MARKED, by a small pencil laid across its
        //   lower-left field ("this file, under another name").
        // * `save-copy` — the body REPEATED, a second outline behind the full
        //   one ("another file").
        // * `save-compact` — the body carrying a contained downward arrow.
        //
        // `save-copy` must additionally not be read as `copy`, which is also
        // two offset rects: that glyph is two BLANK rounded rects and means the
        // CLIPBOARD — take this and hold it. The retained SHUTTER and label
        // field are what keep this in the save family, and they are doing real
        // work; drop the shutter and the two collapse into each other.
        //
        // `doc.open` rather than a modified-document condition: Save is live
        // whenever there is a document, exactly as it is everywhere else. A
        // Save that greys itself when there is nothing to save is a Save the
        // operator has to think about.
        command("file.save", t::file_save(), 111)
            .with_icon("save")
            .enabled_when("doc.open"),
        command("file.save_copy", t::file_save_copy(), 110)
            .with_icon("save-copy")
            .enabled_when("doc.open"),
        // **Save As**, `OPERATOR_REQUESTS.md` O95 — beside Save a copy and
        // not instead of it. The two are different acts (see `Action::SaveAs`),
        // and every editor the operator uses offers both.
        //
        // The `save-as` glyph must stay visibly apart from two others:
        //
        // * **NOT `save`.** That is the bare body with a single label slot and
        //   no instrument over it — the plain, fifty-times-a-day press, and the
        //   sibling this command must never be confused with. Save As is Save
        //   plus *you name it*, so the glyph is the save body plus the set's
        //   existing mark for authoring: a pencil across its lower-left field.
        // * **NOT `edit-text`.** That is a full-size standalone pencil meaning
        //   *edit the page's text*. Here the pencil is a small MODIFIER over a
        //   body that dominates the frame, and the size relationship is the
        //   cue — grow the pencil until it dominates and this reads as a
        //   page-editing tool on the File tab.
        //
        // And against `save-copy`, the third body in the group: that one
        // REPEATS the body, this one MARKS it — "another file" versus "this
        // file, renamed", which is exactly the distinction O95 was asking for.
        command("file.save_as", t::file_save_as(), 113)
            .with_icon("save-as")
            .enabled_when("doc.open"),
        // **The icon refusal here is DISCHARGED as of 2026-09-04**, by
        // `save-compact` — a glyph drawn for this role and adopted from the
        // outside review of 2026-09-03. The refusal for this one is not written
        // at this registration; it is recorded with the coverage count in
        // `super::super::tests`, and it read that *"its two neighbours in the
        // Save group carry icons, and a third disc beside them would be a
        // picture whose only job is to look like the other two — which is
        // exactly the confusion this command's NAME is built to prevent."*
        //
        // **That is the strongest of this band's refusals and the one to
        // read before trusting the glyph**, because unlike `file.new`,
        // `file.new_from_template`, `file.save_as` and `file.ocr` it does not
        // rest on the provenance clause at all, and unlike `file.recent`'s and
        // Save-a-copy's it is not answered merely by the command having art of
        // its own. It did not say "no art exists"; it said a third member of a
        // lookalike family is worse than a word. The drawing answers it, but
        // it answers it by a MARK and not by a silhouette — the body is
        // deliberately the same body, because a shared body is how the ribbon
        // says these three do the same kind of thing. So the refusal is
        // discharged on the condition it named, and the condition is now a
        // standing constraint rather than a settled question: **this glyph
        // earns its place only while its interior mark is unmistakable.**
        // Normalise the interiors of the three save glyphs in a later
        // consistency pass and the exact defect the refusal predicted arrives
        // — three discs whose only job is to look like each other.
        //
        // The mark, and the two separations that keep it honest:
        //
        // * A downward arrow FILLING THE FIELD BENEATH THE SHUTTER. Down is
        //   "smaller"; putting the arrow INSIDE the body is what keeps the
        //   glyph about the file rather than about a transfer.
        // * **NOT `export`** (`download.svg`) and **NOT `page-extract`**, the
        //   set's other downward arrows. Both of those point OUT — into a tray,
        //   or away from a page — and `download.svg`'s own note calls arrow
        //   direction "the family's grammar" for in/out of this document.
        //   **Nothing leaves here.** The save body ENCLOSES the arrow, and that
        //   enclosure is the whole difference between "smaller" and "outbound".
        //   This matters twice over on this tab, where both export verbs sit
        //   four registrations below wearing `export`.
        // * Distinct from `save-as` (a pencil) and `save-copy` (a second body)
        //   by carrying neither: all three are one body with one different
        //   thing said about it.
        //
        // `doc.open`, like its two neighbours, and NOT gated on the document
        // having anything to reclaim. A file with nothing unused still gets a
        // copy — the window says so — because an operator who asked for one is
        // owed it, and because whether there is anything to reclaim is not
        // knowable without serialising the document, which a ribbon predicate
        // evaluated every frame must not do.
        command("file.save_compacted", t::file_save_compacted(), 112)
            .with_icon("save-compact")
            .enabled_when("doc.open"),
        // The same window opened at two other starting points
        // (`dialogs::compact_target::Start`), so the reduction the operator
        // came for is one click. Same act, so the same glyph.
        command("file.reduce_size", t::file_reduce_size(), 114)
            .with_icon("save-compact")
            .enabled_when("doc.open"),
        command("file.fit_size", t::file_fit_size(), 115)
            .with_icon("save-compact")
            .enabled_when("doc.open"),
        // Both export verbs share `export`, and that is the header's
        // shared-key convention rather than an oversight: the glyph is the
        // download twin of `insert-pages`' upload art, reserved for exactly
        // this by the icon ui-spec §3.1, and what it says — "out of this
        // document, into a file" — is equally and completely true of both.
        // What differs is the format, which is a word only the label can say.
        command("file.export_dxf", t::file_export_dxf(), 120)
            .with_icon("export")
            .enabled_when("doc.pages"),
        // Export as image: same band as the other exports, but its own glyph,
        // `export-image`, because a raster image has a picture (`image.svg`) where
        // DXF and form data do not. `icons/assets/export-image.svg` names the
        // neighbours it must stay apart from. `doc.pages`: every control in the
        // window is about a page.
        command("file.export_image", t::file_export_image(), 124)
            .with_icon("export-image")
            .enabled_when("doc.pages"),
        // **Export text — wired 2026-09-04**, on the operator's ask:
        // *"also the engine can export PDFs as text. we should have
        // export/import for that."*
        //
        // Registered between the image export and the form-data pair, and drawn
        // in the same band, because it is the same act the three of them share:
        // *content of this document, written out to somewhere that is not this
        // document.* CAD geometry, a picture, the filled values — and now the
        // words.
        //
        // **It wears `export`, the shared tray, and that is the CORRECT side
        // of the line `file.export_image` had to cross.**
        //
        // That registration's own note draws the line and it is worth applying
        // rather than restating: the shared glyph is honest where the FORMAT
        // has no picture, and dishonest where it does. A DXF is a coordinate
        // list, a form-data file is a set of name/value pairs, and **a text
        // file is a run of characters** — none of the three has a picture, so
        // none of the three can be drawn, so the tray is telling the truth
        // about all three. `export-image` needed its own art because a raster
        // image *does* have a picture and this icon set already draws it, so a
        // generic tray there asked the operator to unlearn `image.svg`.
        //
        // The near miss is `copy-page-text` / `copy-document-text`, two
        // registrations below: sheets with text RULES on them. Those are the
        // right art for *the words of this page, to the clipboard*, and sharing
        // one with this command would put three controls in one band reading as
        // two — and would lose the only cue separating a clipboard copy from a
        // file write, which is the whole difference between them.
        //
        // `doc.pages` rather than `doc.open`, matching every export in this
        // band and for the copy verbs' version of the reason: text is drawn on
        // pages, and a legal `/Count 0` document has none to export from.
        command("file.export_text", t::file_export_text(), 125)
            .with_icon("export")
            .enabled_when("doc.pages"),
        // `doc.pages` for `file.export_text`'s reason: tables are found on pages.
        command("file.export_tables", t::file_export_tables(), 105)
            .with_icon("export")
            .enabled_when("doc.pages"),
        // `doc.pages` for `file.export_text`'s reason.
        command("file.export_word", t::file_export_word(), 106)
            .with_icon("export")
            .enabled_when("doc.pages"),
        //
        // Directly after its twin, which is the rule this band already follows
        // for `export_form_data` / `import_form_data` and states there: *"the
        // pair is a round trip and an operator meets the half they will do
        // first. It is also the order of increasing consequence: exporting
        // reads, importing writes."* Both clauses apply here unchanged.
        //
        // **`insert-pages`' art, and NOT `import-form-data`'s** — the
        // choice is argued at length in `icons::catalog::tests::SHARED_PAIRS`,
        // and the short form is that the obvious pick is the wrong one. This
        // command and `pages.insert_pages` are two controls about one thing —
        // both insert pages into this document from a file — and they sit on
        // different tabs, so they are never drawn together. `import_form_data`
        // is adjacent to this one in the same band, and two neighbours with
        // identical pictures is not a shared cue; it is two controls the
        // operator cannot tell apart at the moment he is choosing between them.
        //
        //
        // ⇒ **Adjacency in the band is not adjacency in the token space**, and
        // this block's numbers stopped being contiguous the day Security was
        // added between Export and Print. 129 is the next free number, checked
        // against the whole catalog rather than against this file.
        command("file.import_text", t::file_import_text(), 129)
            .with_icon("insert-pages")
            .enabled_when("doc.pages"),
        // **Save as stamp collection — `OPERATOR_REQUESTS.md` O169,
        // wired 2026-09-10.** The operator: *"if acrobat has a way of adding
        // custom stamps or text, we need the same feature too with the same
        // import/export to make the stamps as Adobe has and is compatible with
        // adobe's"*.
        //
        // **There is no import half to register, and that is a finding
        // rather than a gap.** A stamp collection *is an ordinary PDF* — one
        // page per stamp, the category in `/Info` `/Title`, the names in the
        // catalog's name tree — so opening one is `file.open`, which already
        // works, and handing somebody the file **is** the export. Acrobat has
        // no interchange format to be compatible with; the file is the format.
        // `crate::dialogs::stamp_collection`'s header carries the measurement
        // this rests on, taken against the four Adobe collections on this
        // machine.
        //
        // `stamp` rather than `export`, on `file.export_image`'s argument
        // three registrations above and not on the shared-key convention: the
        // tray glyph is honest for a DXF and for form data because a coordinate
        // list and a set of name/value pairs have no picture. **A stamp has a
        // picture, and this set already draws it** — `markup.stamp` wears
        // `stamp.svg`, so the operator has already learned in this application
        // that this glyph means *a stamp*. Handing this one a generic tray
        // would ask him to unlearn that on the one control the word is in the
        // label of. The share with `markup.stamp` is the permitted kind: the
        // art is equally true of both, the two sit on different tabs, and the
        // labels — "Stamp" and "Save as stamp collection" — are not confusable
        // in one pass.
        //
        // `doc.pages` rather than `doc.open`, matching `file.export_dxf` and
        // for the stronger version of its reason: the window draws one row per
        // page, so a document with none opens a window with nothing in it and a
        // greyed Save button explaining that every page is unticked — which is
        // a true sentence about a state the operator cannot fix.
        // Token **119**, and it took two tries to land on a free one.
        //
        //
        // ⇒ **Enumerate from the registry, never from the source text.** That is
        // exactly what the test does, which is why it caught what the script
        // could not.
        //
        // 119 sits immediately below the derivative cluster (120-125: DXF, form
        // data, page text, document text, image, text) and immediately above
        // `file.import_form_data` at 118. The File band's genuinely free tokens
        // after this one are 107, 114-117, 134-139, 143-149 and 153-159.
        command("file.stamp_collection", t::file_stamp_collection(), 119)
            .with_icon("stamp")
            .enabled_when("doc.pages"),
        command("file.export_form_data", t::file_export_form_data(), 121)
            .with_icon("export")
            .enabled_when("doc.open"),
        // Registered beside its twin and reached the same way. The two are
        // one round trip, and `file.export_form_data`'s note above applies to
        // both: the FORMAT is the file's extension, not a third dialog.
        //
        // `doc.pages` rather than a condition about whether the document has
        // a form. A certification refusal, an encrypted file and a document
        // with no `/AcroForm` are all engine answers this shell would have to
        // ask for per frame, and all three are worded declines at the moment of
        // the press — `dispatch::forms`' standing ruling: *greying is a hint;
        // the worded decline is the answer.*
        command("file.import_form_data", t::file_import_form_data(), 118)
            .with_icon("import-form-data")
            .enabled_when("doc.pages"),
        // The QDF round trip, export then compile, for the form-data pair's
        // reason. Both read the document and write a new file.
        command(
            "file.export_structure",
            pdfcer_gui_docprops::text::structure::file_export_structure(),
            108,
        )
        .with_icon("export")
        .enabled_when("doc.pages"),
        command(
            "file.import_structure",
            pdfcer_gui_docprops::text::structure::file_import_structure(),
            109,
        )
        .with_icon("import-form-data")
        .enabled_when("doc.pages"),
        // Copying text out is not authoring: it reads the document and writes
        // elsewhere. It lives on File, which every mode shows, so Read's chord gate
        // (`crate::app::modes::capability::offers_command`) admits Ctrl+Shift+C.
        // `doc.pages`: text is drawn on pages, and a `/Count 0` file has none.
        // The two glyphs differ by sheet count and rule length (page versus whole
        // file); keep that difference.
        command("file.copy_page_text", t::file_copy_page_text(), 122)
            .with_icon("copy-page-text")
            .enabled_when("doc.pages"),
        command("file.copy_document_text", t::file_copy_document_text(), 123)
            .with_icon("copy-document-text")
            .enabled_when("doc.pages"),
        // Security: Protect's verbs are undoable page edits; these are save
        // transforms, so they get a group of their own on the Security tab.
        // `doc.open`, not "is it signed": the window refuses a signed file and
        // says why (R9's explained branch). A `/Count 0` file can carry a password.
        // Tokens 126/127; 125 belongs to `file.export_text`.
        command(
            "file.purge_password_values",
            pdfcer_gui_docprops::text::purge_passwords::file_purge_password_values(),
            131,
        )
        .with_icon("encrypt")
        .enabled_when("doc.pages"),
        // Token 136. Lists and removes the description entries.
        command(
            "file.remove_metadata",
            pdfcer_gui_privacy::text::metadata::file_remove_metadata(),
            136,
        )
        .with_icon("delete")
        .enabled_when("doc.open"),
        command("file.encrypt", crate::text::protect::file_encrypt(), 126)
            .with_icon("encrypt")
            .enabled_when("doc.open"),
        // A switch, pressed while allowed; shown only on an RC4 document.
        command(
            pdfcer_gui_privacy::rc4::COMMAND,
            crate::text::rc4::allow_edits(),
            133,
        )
        .with_icon("encrypt")
        .enabled_when(pdfcer_gui_privacy::rc4::CONDITION),
        // Shown while a password withholds an edit; greyed while unsaved.
        command(
            crate::app::unlock::COMMAND,
            crate::text::unlock::reopen(),
            135,
        )
        .with_icon("encrypt")
        .enabled_when(crate::app::unlock::READY),
        command(
            "file.permissions",
            crate::text::protect::file_permissions(),
            127,
        )
        .with_icon("permissions")
        .enabled_when("doc.open"),
        // Security ▸ Trust: preferences, so no condition — they apply to any
        // document, open or not. Play 3D content exists only where 3D does.
        command(
            "file.trust_web_sites",
            crate::text::protect::file_trust_web_sites(),
            170,
        )
        .with_icon("pick-link"),
        command(
            "file.trust_ask_files",
            crate::text::protect::file_trust_ask_files(),
            171,
        )
        .with_icon("open"),
        #[cfg(feature = "3d")]
        command(
            "file.trust_play_3d",
            crate::text::protect::file_trust_play_3d(),
            172,
        )
        .with_icon("model-3d"),
        // SIGNING — `file.sign`, token **128**, and the `#[cfg]` here is
        // THE ONLY EXPRESSION OF THE CAPABILITY ANYWHERE IN THE GUI.
        //
        // `SHELL_FRAMEWORK.md` §5b's one rule: *a capability's presence is
        // expressed by registering its command, and by nothing else. No other
        // code in the GUI may test for a capability.* So there is no `#[cfg]`
        // in the ribbon manifest, none in a panel, and none in the dispatcher's
        // decision about what to draw. The built-in manifest names `file.sign`
        // unconditionally and marks it `capability: "signing"`; a build without
        // the feature registers nothing here, the merge drops that one item
        // with `SkipReason::CapabilityAbsent`, and the Security band renders
        // with two controls instead of three.
        //
        // ⇒ That is what makes the eventual exe→DLL move a swap rather than a
        // rewrite: the registry does not care whether a command was registered
        // by a statically linked module or by one loaded at start-up, but only
        // if it is the ONLY thing that knows.
        //
        // # Token 128, and why it is not a reused number
        //
        // 126 and 127 are `file.encrypt` and `file.permissions`; 128 was free.
        // A token is what a trace prints, so a retired one is never recycled —
        // `file.export_text`'s note above records the day that rule was
        // demonstrated rather than argued.
        //
        // # `doc.open`, and deliberately NOT "and the document is signable"
        //
        // The same ruling `file.encrypt` and `file.permissions` carry, and it is
        // R9 rather than laziness: whether THIS document is encrypted, or is
        // carrying a redaction the operator armed ten minutes ago, is not known
        // when the registry is built. So the control stays present and the
        // WINDOW refuses, by name, with the remedy — which is R9's *explained*
        // branch, and is why the tooltip names both refusals before the press.
        //
        // # …and not gated by mode either
        //
        // Read mode reaches it, on `file.export_dxf`'s argument: signing a
        // drawing before sending it out changes nothing on any page, so it is
        // not authoring. An operator reading a document in Read mode is exactly
        // the operator about to email it to somebody.
        #[cfg(feature = "signing")]
        command("file.sign", crate::text::sign::file_sign(), 128)
            .with_icon("sign")
            .enabled_when("doc.open"),
        // Token 132. `doc.open`, not "signed": whether the document carries a
        // signature is known only when pressed, and the refusal says so.
        #[cfg(feature = "signing")]
        command(
            "file.add_validation_evidence",
            crate::text::evidence::file_add_validation_evidence(),
            132,
        )
        .with_icon("sign")
        .enabled_when("doc.open"),
        // Token 134. Writes a copy; the open document is unchanged.
        #[cfg(feature = "timestamp")]
        command(
            "file.add_archive_timestamp",
            crate::text::archive::file_add_archive_timestamp(),
            134,
        )
        .with_icon("stamp")
        .enabled_when("doc.open"),
        command("file.print", t::file_print(), 130)
            .with_icon("print")
            .enabled_when("doc.open"),
        // Token 137. `print` is shared with `file.print`, its neighbour in the
        // same group, drawn small beside the large Print.
        command("file.printer_marks", t::file_printer_marks(), 137)
            .with_icon("print")
            .enabled_when("doc.pages"),
        // Token 166. A layout saved as a PDF, no printer: every platform.
        command("file.imposition", t::file_imposition(), 166)
            .with_icon("print")
            .enabled_when("doc.pages"),
        // Token 138. `print` again: the third way to print, in the same group.
        command("file.network_print", t::file_network_print(), 138)
            .with_icon("print")
            .enabled_when("doc.open"),
        // The three print-production fixes, beside Printer's marks. Each edits
        // page content, so each takes the content mode. O458.
        command("file.fix_hairlines", t::file_fix_hairlines(), 139)
            .with_icon("preflight")
            .with_enable(prepress_enable()),
        command(
            "file.flatten_transparency",
            t::file_flatten_transparency(),
            143,
        )
        .with_icon("preflight")
        .with_enable(prepress_enable()),
        command("file.convert_colours", t::file_convert_colours(), 144)
            .with_icon("preflight")
            .with_enable(prepress_enable()),
        command("file.convert_to_pdfx", t::file_convert_to_pdfx(), 145)
            .with_icon("preflight")
            .with_enable(prepress_enable()),
        command("file.ink_manager", t::file_ink_manager(), 146)
            .with_icon("preflight")
            .with_enable(prepress_enable()),
        command("file.properties", t::file_properties(), 140)
            .with_icon("properties")
            .enabled_when("doc.open"),
        // **Document properties** — the operator, 2026-09-05: *"the
        // document properties are still always visible in the properties tab.
        // it needs to get out of there and be in its own document properties
        // tab."*
        //
        // # Token 142, and it is a new number rather than a reused one
        //
        // 140 and 141 are the two commands it sits between; 142 was free. A
        // token is what a trace prints, so a retired one is never recycled —
        // `file.export_text`'s note four registrations up records the day that
        // rule was demonstrated rather than argued.
        //
        //
        // What stood here said the shared key was *"the convention rather than
        // an economy"*, and closed with: *"`icons/assets/PROVENANCE.md` makes
        // that directory his own art, so the alternative is not 'draw one' but
        // 'ask him for one'."*
        //
        // **Both clauses were checkable and both were false.**
        //
        // 1. **The art already exists and is an ORPHAN.** `document.svg` ships,
        //    [`pdfcer_gui_icons::Icon::Document`] carries it, and that variant's own
        //    doc says in as many words that *"no command names this key today,
        //    and the variant exists anyway"* — it is kept so
        //    `every_icon_parses` and its three siblings keep walking the art.
        //    So there was never anything to draw and nobody to ask; there was a
        //    drawing with no button, one directory away.
        // 2. **The shared-key convention does not reach this pair.**
        //    `catalog/edit.rs` states the rule exactly: a shared key is the
        //    convention *"where two controls have the same SUBJECT and are
        //    separated by something else the operator can see"* — `edit.paste`
        //    beside `edit.paste_duplicate`, the three page-clipboard verbs.
        //    Those pairs share a subject and differ in a verb. **These two do
        //    not share a subject at all**: `file.properties` describes
        //    *whatever is selected on the page*, and this describes *the file*.
        //    Applying the convention here erased the one distinction the
        //    picture had to carry, which is the identical fault that same
        //    module records against the five form-field controls that all drew
        //    `form-field`.
        // 3. **And the mockup — the approved design — draws `document` here.**
        //    `mockups/pdfcer-shell-template.html`'s File ▸ Document band is
        //    `['Document','document'], ['Properties','properties'],
        //    ['Fonts','fonts']`. `tools/compare-mockup-ribbon.py` reported the
        //    pair as `properties properties fonts` against the mock's
        //    `document properties fonts` on the first run of its item phase.
        //
        // The two glyphs separate the way [`pdfcer_gui_icons::Icon::Document`]'s
        // own doc says they do: `properties` is three slider rules, because it
        // is about the VALUES of what is selected; `document` is the page
        // itself, because this command's subject *is* the page.
        //
        // # `doc.open`, like both its neighbours
        //
        // There is no document metadata without a document. R9's other branch
        // does not apply: this is *temporarily* unavailable in the plainest
        // sense — open a file and it works — which is exactly what greying is
        // reserved for.
        command(
            "file.document_properties",
            pdfcer_gui_base::text::panels::docprops::file_document_properties(),
            142,
        )
        .with_icon("document")
        .enabled_when("doc.open"),
        command("file.fonts", t::file_fonts(), 141)
            .with_icon("fonts")
            .enabled_when("doc.open"),
        // Settings, the shortcut list and About are always available: they
        // are about pdfcer, not about a document.
        // Open in Acrobat (O122): the sole member of the manifest's trailing
        // region. Registered unconditionally: the Acrobat path is a setting
        // that can change while the button is absent, so the item's
        // `visible_when: "acrobat.available"` (re-evaluated every frame)
        // decides presence. `doc.open`, not `doc.pages`: Acrobat may open a
        // file pdfcer cannot rasterize. The label names the vendor; the art
        // carries nothing of its mark.
        command(
            "file.open_in_acrobat",
            crate::text::acrobat::file_open_in_acrobat(),
            161,
        )
        .with_icon("open-in-acrobat")
        .enabled_when("doc.open"),
        command("file.settings", t::file_settings(), 150).with_icon("settings"),
        command("file.shortcuts", t::file_shortcuts(), 151).with_icon("keyboard"),
        // `file.about` carries an OBLIGATION, not a courtesy: it is the
        // in-application half of the attribution surface that shipping
        // CC-BY-SA-4.0 OCR model weights requires, BY needing the notice to
        // reach the RECIPIENT rather than a reader of the repository. The
        // argument is in `pdfcer_gui_chrome::text::about`; the gate that keeps both
        // halves true is `tools/gates/check-shipped-assets.py`.
        command("file.about", t::file_about(), 152).with_icon("info"),
        //
        // The refusal's full argument is the `file.ocr` row of this module's
        // header table, and it was the one on that table with a reason of its
        // own: in one line, the icon directory is declared the operator's OWN
        // ART, so a new glyph was not a build session's to add, and every
        // available reuse would tell an operator the button does something it
        // does not. The first clause is spent — the art was asked for and came
        // back from outside — and `icons/assets/PROVENANCE.md` is untouched,
        // which is the property that clause existed to protect.
        //
        // **The second clause is not spent; it is the drawing's brief.** The
        // reuses it rejected by name are the neighbours this glyph has to stay
        // visibly apart from, and two of the three are on surfaces an operator
        // reaches in the same minute:
        //
        // * **NOT `fonts`.** This is the close one, because both are a capital
        //   A on a rule. Two cues separate them and BOTH are required: this A
        //   sits INSIDE a page outline, and its rule is DASHED where the Fonts
        //   rule is solid. `fonts.svg`'s own note explains why its baseline is
        //   solid — a solid rule turns "a letter" into "a typeface" — and the
        //   Fonts panel only REPORTS. This command writes a text layer into the
        //   file, so it may not wear the glyph of a surface that changes
        //   nothing. Solidify this rule for tidiness and the ribbon starts
        //   promising a read-only panel where it means an irreversible write.
        // * **NOT `search`'s magnifier over a page** — that says Find, which is
        //   a different command that also exists.
        // * **NOT `text-select`** (the text TOOL) and **NOT `set-scale`**
        //   (`convert.svg`, a format change): each names a capability this
        //   command does not have.
        //
        // The dashed sweep across the page's foot is the positive claim, not
        // just the separator: recognition is a SCAN, and a dashed line is the
        // one cue that reads as "in progress, not yet certain" at 16 px.
        //
        // `doc.pages` rather than `doc.open`: recognition needs a page to
        // rasterize, and a document with none would open a dialog whose only
        // possible outcome is a refusal.
        //
        // On the FILE tab, where `RIBBON_IA.md` §5.7 says Tools. Read's tab
        // list is `["file", "view"]`, so Tools would put OCR out of reach in
        // the one mode the operator asked for it in. Argued in full in
        // `pdfcer_gui_chrome::ribbontabs::tools`'s header.
        command("file.ocr", t::file_ocr(), 160)
            .with_icon("recognise-text")
            .enabled_when("doc.pages"),
        // `EditSession::find_ocr_layers` + `remove_ocr_layer`, one undo entry.
        // No icon: `recognise-text` would say "add", and no removal glyph
        // exists. `doc.open`, not `doc.pages`: a document without a layer is
        // told so on the status bar rather than shown a greyed control.
        command("file.remove_ocr", t::file_remove_ocr(), 162).enabled_when("doc.open"),
        // `EditSession::detect_image_skew` + `deskew_image`, paced a page per
        // frame. No icon: `rotate-cw` is `pages.rotate_right`'s, a whole-page
        // quarter turn, which this is not.
        command("file.deskew", t::file_deskew(), 164).enabled_when("doc.pages"),
        // `EditSession::upscale_image`, run by Straighten's window and pacing.
        // No icon: `zoom-in` would say the view grows, and nothing on screen
        // changes size.
        command("file.enlarge_scans", t::file_enlarge_scans(), 165).enabled_when("doc.pages"),
        // `ocr::manage` and, with `model-download`, `FETCHABLE_MODELS`. Needs no
        // document: it changes the models folder, not a file. No icon:
        // `download.svg` is `export`'s, "out of this document", which this is not.
        // No `#[cfg]`: removing models to free space, and installing a tesseract
        // add-on that runs through the host, need no compiled-in recogniser.
        command(
            "file.ocr_models",
            pdfcer_gui_files::text::ocrmanage::file_ocr_models(),
            163,
        ),
    ]
}

/// A page-content edit's predicate: a document with pages, in Edit mode.
fn prepress_enable() -> egui_shell::commands::Enable {
    egui_shell::commands::Enable::Custom(std::sync::Arc::new(|c| {
        c.is_set("mode.edit_content") && c.is_set("doc.pages")
    }))
}
