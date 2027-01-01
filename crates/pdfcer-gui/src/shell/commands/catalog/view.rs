//! # `shell::commands::catalog::view` — the View tab — what is on screen and how the page is laid out
//!
//!
//! ## The split is per TAB, and the reason it was refused before is gone
//!
//! [`super`]'s header argued against exactly this cut:
//!
//! Design and rationale: `docs/modules/pdfcer-gui/shell/commands/catalog/view.md`.

use egui_shell::Command;

use super::command;
use pdfcer_gui_commandtext::text as t;

/// This band's commands, in ribbon order.
pub(super) fn band() -> Vec<Command> {
    vec![
        // **Page display — a radio, not four toggles.**
        //
        // Exactly one is active at a time, and which one is published as a
        // `selected:` condition by `PdfcerApp::conditions` so the active
        // position renders pressed (`egui_shell::ribbon::selected_condition`).
        // Four independent toggles would admit states that mean nothing —
        // "facing, but also single" — and would leave the ribbon reconstructing
        // which of them is on.
        //
        // All four are gated on `doc.pages` rather than `doc.open`: an
        // arrangement of pages is meaningless without pages, and a document
        // with `/Count 0` is legal.
        //
        // The tokens are contiguous (200-203) because they are one control.
        //
        // **All four carry an icon or none would.** These are the positions
        // of one radio, and a radio whose positions are three glyphs and one
        // bare word does not read as a radio — the eye groups by shape before
        // it reads. The four glyphs are drawn as a set for the same reason:
        // left-to-right says how many pages are across, a cut bottom edge
        // says whether they keep coming, and those two axes are the whole
        // control (see `pdfcer_gui_icons::Icon::PageSingle`).
        command("view.page_single", t::view_page_single(), 200)
            .with_icon("page-single")
            .enabled_when("doc.pages"),
        command("view.page_continuous", t::view_page_continuous(), 201)
            .with_icon("page-continuous")
            .enabled_when("doc.pages"),
        command("view.page_facing", t::view_page_facing(), 202)
            .with_icon("page-facing")
            .enabled_when("doc.pages"),
        command(
            "view.page_facing_continuous",
            t::view_page_facing_continuous(),
            203,
        )
        .with_icon("page-facing-continuous")
        .enabled_when("doc.pages"),
        // The Render group is settings, not actions. They are available
        // with no document open because they are what the *next* document
        // will be drawn with, and a setting you can only change while
        // something is open is a setting you cannot prepare.
        //
        // **No icons on any of the five, and that is a decision about the
        // whole group rather than five separate omissions.**
        //
        // Their labels ARE the control's content: "Strategy", "Raster scale",
        // "Settle delay", "Thin lines", "Antialias" each name a parameter
        // whose value is the thing an operator came here to read. None of the
        // five has an industry-conventional glyph — there is no picture of a
        // settle delay that anybody has already learned — so every candidate
        // would be art invented here, decoding to nothing the word beside it
        // did not already say.
        //
        //
        //
        // Three of the five had nothing behind them: there is no
        // tiled-progressive path in this shell, and `RenderOptions` had neither
        // a thin-lines nor an antialiasing field (`interpret.rs` sets
        // `anti_alias: true` as a literal). The other two were real and became
        // **settings** — Settings ▸ Drawing the page — because a value an
        // operator sets once and forgets is not an activity, which is what P2
        // says a ribbon tab picks.
        //
        // R8 is the rule that makes this a deletion rather than a hidden
        // control: *registering a command is the only way the GUI may learn
        // that a capability exists*. Three of these named no capability, and
        // the other two are no longer reached by a command at all.
        // `crate::app::prefs`' header carries the evidence per verdict.
        //
        //
        // §3.2 is a whole section devoted to this one control: "Recommend
        // leaving `zoom_100_button()` as plain text ('100%'), not iconified…
        // a magnifier-with-'1' badge or a '1:1' pictograph both add a decode
        // step a bare percentage does not need… Flagged explicitly so the
        // engineer does not feel obligated to force an icon here against the
        // better outcome."
        //
        command("view.zoom_actual", t::view_zoom_actual(), 220).enabled_when("doc.pages"),
        // Zoom to selection is gated on `selection.bounds`, not on
        // `selection.any` — the two differ, and the difference is the
        // command's whole failure mode. A selection can exist and resolve to
        // no box (it names an object on another page, or one an edit has
        // renumbered), and the honest answer there is a greyed control, not
        // a press that silently frames nothing.
        //
        // Its glyph is a diagonal PAIR of corner brackets closing on an
        // object, not the four `fit-page` uses. Four here would differ from
        // Fit page — two buttons away in this same group — only by a small
        // rect in the middle, which is the same-group collision the icon
        // ui-spec §2.1 calls its one ❌-grade risk.
        command("view.zoom_selection", t::view_zoom_selection(), 223)
            .with_icon("zoom-selection")
            .enabled_when("selection.bounds"),
        // Arming, not acting: this changes what the next drag means. It
        // renders pressed while armed through the `selected:` convention,
        // and the canvas disarms it on release.
        //
        // `zoom-region` is the fourth member of the icon ui-spec §3.1
        // magnifier family, whose grammar is that the lens names the member:
        // empty is Find, a minus is zoom out, a plus is zoom in, a box is
        // "magnify the box you drag".
        command("view.zoom_region", t::view_zoom_region(), 224)
            .with_icon("zoom-region")
            .enabled_when("doc.pages"),
        //
        // > *"The selector should be predictable like other programs. It seems a
        // > lot of ideas are getting invented instead of just using the … most
        // > common method expected."*
        //
        // He is right, and `view.tool_select` had been **deliberately absent** —
        // the comment that used to sit here read *"There is deliberately no
        // `view.tool_select` beside them"*, on the argument that Select is the
        // default you return to rather than a thing you pick. That argument is
        // sound and it produced an unusable surface: with no Select control
        // there was no *row of tools*, so the Hand and the Text tool read as two
        // unrelated toggles rather than as members of a set, and there was
        // nowhere for a third and fourth to join. A tool palette is the most
        // conventional object in this product class; not having one is the
        // invention.
        // **The object clipboard, 2026-08-19** — the operator's report:
        // *"also the standard copy/paste and I didn't try cut so possibly that
        // one too aren't implemented."* They were not.
        //
        //
        // `enabled_when("doc.pages")` rather than a selection condition: what is
        // selected changes every click, and a control that greys and un-greys
        // under the pointer is harder to aim at than one that answers in a
        // sentence when pressed. The refusals are `objectclip::clipboard::Refusal`,
        // on the status row, which is the same posture the six resize refusals
        // take.
        // TWO conditions, so `edit.cut` is greyed over something the
        // clipboard cannot carry — asked for by `pdfcer-core` by name, because a
        // cut of an uncarryable thing is a deletion wearing a clipboard's
        // clothes.
        //
        // `Enable::Custom` rather than a string, because the predicate language
        // is one name with an optional `!` and *"anything richer belongs in
        // Custom, because a grammar in a string is a parser and a parser is a
        // thing that has its own bugs"*. Two names ANDed is exactly that case.
        //
        // `selection.cut_permitted` defaults to TRUE, so this is `doc.pages`
        // on every ordinary document and every ordinary selection. It clears
        // only for a redaction mark and its two unreachable siblings. See
        // `objectclip::cutgate`.
        //
        // Greying does NOT make the refusal redundant. A chord is dispatched
        // through the keymap without consulting enablement, so `Ctrl+X` reaches
        // the handler whatever the ribbon shows — which is why
        // `pdfcer_gui_clipverbs::clipboard` still names the reason on the status row, and
        // why that sentence carries the SUBTYPE the greyed button cannot.
        command("edit.cut", t::edit_cut(), 403)
            .with_icon("cut")
            .with_enable(egui_shell::commands::Enable::Custom(std::sync::Arc::new(
                |c| c.is_set("doc.pages") && c.is_set("selection.cut_permitted"),
            ))),
        command("edit.copy", t::edit_copy(), 404)
            .with_icon("copy")
            .enabled_when("doc.pages"),
        command("edit.paste", t::edit_paste(), 405)
            .with_icon("paste")
            .enabled_when("doc.pages"),
        //
        // Same `doc.pages` gate and same icon as its sibling. A second paste
        // glyph would be a distinction the operator has to learn for no gain —
        // the two are told apart by their labels and by the chord in the
        // tooltip, which is how Word and Acrobat tell their paste variants
        // apart too.
        command("edit.paste_duplicate", t::edit_paste_duplicate(), 407)
            .with_icon("paste")
            .enabled_when("doc.pages"),
        command("view.tool_select", t::view_tool_select(), 252)
            .with_icon("cursor")
            .enabled_when("doc.pages"),
        command("view.tool_node", t::view_tool_node(), 253)
            .with_icon("cursor-node")
            .enabled_when("doc.pages"),
        command("view.tool_hand", t::view_tool_hand(), 225)
            .with_icon("hand")
            .enabled_when("doc.pages"),
        // Beside the hand: a tool, reached from every mode because View is.
        command("view.tool_snapshot", t::view_tool_snapshot(), 267)
            .with_icon("snapshot")
            .enabled_when("doc.pages"),
        // The snapshot box's own menu; its operand is the box, so no ribbon home.
        command("view.snapshot_save_pdf", t::view_snapshot_save_pdf(), 268)
            .with_icon("save-as")
            .enabled_when("doc.pages"),
        //
        // Beside `view.tool_hand` because View ▸ Navigate is where the *other*
        // pointer-tool toggle already lives, and because View is the one tab
        // every mode is shown. Both halves of that matter: a tool is a mode the
        // page is in rather than an action taken on it (which is why Navigate is
        // its own group and not a fourth button in Zoom), and a command lives on
        // exactly one tab — so a text tool on the **Edit** tab would be
        // unreachable from Read and Review, which is the shape of mistake the
        // operator has already had to correct twice (`edit.form_fill` →
        // `view.panel_forms`, `edit.copy_page_text` → `file.copy_page_text`).
        //
        // What it closes:
        //
        // 1. `canvas::textsel::takes_the_press` gave a press its text meaning
        //    only for the select tool in a mode that cannot select content, so
        //    Read ✓, Review ✓, **Edit ✗** — a reviewer could sweep text and an
        //    editor could not.
        // 2. The three `markup.*` text-markup commands are drawn on the Markup
        //    tab in Edit and could **never enable** there, because
        //    `selection.text` was never true. That is a live tension with
        //    `RIBBON_IA.md` P3 — greying is for *temporarily* unavailable — and
        //    it was not fixable by hiding them, because the Markup tab is in both
        //    Review and Edit and a command has one tab.
        //
        // **The reference applications disagree here and a drawing program won.**
        // Acrobat and SolidWorks resolve text-versus-object *contextually*
        // inside one tool; only a drawing program uses a separate Text tool. The full
        // argument is at `pdfcer_gui_canvas::tool::CanvasTool::Text` and is not
        // restated here — in one line, an object marquee over *vector content*
        // is a surface Acrobat does not have at all, so its contextual answer is
        // not an answer to this conflict.
        //
        // **It arms a tool; it authors nothing**, so it takes no capability and
        // `retire_forbidden` permits it in every mode. It renders **pressed**
        // while armed through the same `selected:` convention `view.tool_hand`
        // documents, published from `PdfcerApp::conditions` — the step that was
        // once forgotten for the measure tools and shipped a tool that armed
        // without looking armed.
        //
        // `text-select` is a new glyph rather than a reuse of `add-text`: that
        // one is this I-beam **plus a badge**, and the badge is the difference
        // between creating text and selecting it. `doc.pages`, like every other
        // entry in this group — a pointer tool with no page under it has nothing
        // to point at.
        command("view.tool_text", t::view_tool_text(), 226)
            .with_icon("text-select")
            .enabled_when("doc.pages"),
        command("view.zoom_fit_page", t::view_zoom_fit_page(), 221)
            .with_icon("fit-page")
            .enabled_when("doc.pages"),
        command("view.zoom_fit_width", t::view_zoom_fit_width(), 222)
            .with_icon("fit-width")
            .enabled_when("doc.pages"),
        // O29, "Adobe has fit height, so add that too." 227 is the next
        // free token in the View band; 223-226 are the zoom verbs and the two
        // pointer tools.
        command("view.zoom_fit_height", t::view_zoom_fit_height(), 227)
            .with_icon("fit-height")
            .enabled_when("doc.pages"),
        command("view.show_annotations", t::view_show_annotations(), 230)
            .with_icon("comment")
            .enabled_when("doc.pages"),
        // `OPERATOR_REQUESTS.md` O70 — *"we should have a checkbox in
        // navigate for a Smart-Selector option"*. 258 is the next free token in
        // the View band — 257 is `view.close_other_documents`, which is at the
        // bottom of this file where a "next free" scan of the top of it does
        // not look. The uniqueness test caught it in one run, which is what
        // that test is for.
        //
        // **`enabled_when("mode.edit_content")`, not `doc.pages`.** The
        // substitution it controls only happens where content is selectable at
        // all, so offering it in Read would be a control that reports a state
        // it does not currently govern — and R9 reserves greying for the
        // temporarily unavailable, which this is: it comes back in Edit.
        command("view.smart_select", t::view_smart_select(), 258)
            .with_icon("show-points")
            .enabled_when("mode.edit_content"),
        // **The chunk boxes** — `OPERATOR_REQUESTS.md` O215 ask 3. Token 265,
        // the next free one in the View band.
        //
        // `enabled_when("mode.edit_content")`, matching its neighbour above
        // and for that argument: the boxes exist to aim a content-edit gesture,
        // so a build in Read would be reporting the state of a switch that
        // governs nothing there.
        //
        // The icon is `pick-part`, shared with `format.select_text_line` —
        // literally the same subject, one chunk of text — and the two are never
        // drawn beside each other, which is the condition this file's reuse
        // notes turn on: one is a context-menu row and one is a ribbon button.
        command("view.text_chunks", t::view_text_chunks(), 265)
            .with_icon("pick-part")
            .enabled_when("mode.edit_content"),
        command("view.show_points", t::view_show_points(), 231)
            .with_icon("show-points")
            .enabled_when("doc.pages"),
        // **The three chrome toggles**, and all three render pressed while
        // they are on, through the `selected:` convention `view.tool_hand`
        // documents and the page-display radio uses.
        //
        // They *can*, where the hand tool and the region zoom still cannot,
        // and the difference is worth naming because it is the reason the
        // state lives where it does: a `selected:` condition is published from
        // `PdfcerApp::conditions`, which is handed `&self` and **no
        // `egui::Context`** — so a toggle whose state lives in `egui::Memory`
        // has no route to the ribbon. These three live on
        // `crate::viewer::ViewState`, which `conditions` can read, so no
        // second mechanism was needed.
        //
        //
        //
        // The second half was a **misreading of the ribbon**, and it is worth
        // saying so plainly because it is the reason three controls stayed
        // bare longer than they had to. In a band, `egui_shell`'s
        // `band::command_button` is called with `shows_label: true` always —
        // an icon there is drawn *beside* the label, never instead of it.
        // Only the QAT goes icon-only, and only these four ids are on it:
        // `file.open`, `file.save_copy`, `edit.undo`, `edit.redo`. So an icon
        // on a band control costs the word nothing; the choice was never
        // "glyph or findable name", and reasoning as though it were produced
        // a group of three bare words in a row of pictures.
        //
        // `doc.pages`, like the rest of the Display group: a ruler with no
        // page to measure and a grid with no paper to rule are both chrome
        // about nothing.
        //
        // The tokens are contiguous (232-234) because they are one row of the
        // specification.
        command("view.rulers", t::view_rulers(), 232)
            .with_icon("rulers")
            .enabled_when("doc.pages"),
        command("view.grid", t::view_grid(), 233)
            .with_icon("grid")
            .enabled_when("doc.pages"),
        command("view.guides", t::view_guides(), 234)
            .with_icon("guides")
            .enabled_when("doc.pages"),
        // **The OCR text layer** — `OPERATOR_REQUESTS.md` O226. Token 266,
        // the next free one in the View band. Not contiguous with 232-234
        // because it is not part of that row of the specification; it arrived
        // after it.
        //
        // **No `#[cfg(feature = "ocrs")]`, and that is not an oversight.**
        // `file.ocr` is gated on the recogniser because it RUNS one. This draws
        // a layer that is already in the file — put there by pdfcer, by
        // Acrobat, by a scanner's own software, by anything — and reads it
        // through `pdfcer_text::text_extract`, which is in every build. Gating
        // it on the recogniser would refuse to show an operator the OCR text in
        // a document they were handed, in a build that can search and copy that
        // same text. R8 asks that a capability's presence be expressed by
        // registering its command; the capability present here is *reading*,
        // not *recognising*.
        //
        // `enabled_when("doc.pages")`, with the rest of the Display group,
        // rather than on the page having invisible text. The second would grey
        // and ungrey as the operator pages through a mixed document — a control
        // flickering under a gesture that has nothing to do with it — and R9
        // reserves greying for the temporarily unavailable *with an
        // explanation*. A page with no OCR text is instead answered where an
        // inference belongs: off-canvas, by `pdfcer_gui_canvas::ocrlayer`, which
        // says so in the status line rather than leaving the operator looking
        // at an unchanged page wondering whether the button worked.
        //
        // The icon is `recognise-text`, shared with `file.ocr` — literally
        // the same subject — and the two are on different tabs, which is the
        // condition this file's reuse notes turn on: they are never drawn
        // beside each other.
        command("view.ocr_layer", t::view_ocr_layer(), 266)
            .with_icon("recognise-text")
            .enabled_when("doc.pages"),
        // **`view.line_weights` — O137, and it is the one entry in this
        // file that was DELETED and is now back.**
        //
        // Ken, 2026-09-05: *"awhile ago you told me you removed the button to
        // show all lines without their thickness — thin lines or something like
        // cad has. The button never worked but I do want that display
        // option!"* Both halves of that are correct.
        //
        // Its predecessor `view.thin_lines` was token **213**, was drawn on
        // this tab, and was **inert**; it was unregistered on 2026-08-17 with
        // the rest of the Render group because *"`RenderOptions` has neither a
        // thin-lines nor an antialiasing field"*. That deletion was right —
        // R8, and a control that does nothing is exactly the defect he
        // reported. Treating it as closing the question was not: **a capability
        // nobody can reach is not a capability nobody wants.**
        //
        // It may exist now **because the field exists now**:
        // `RenderOptions::stroke_display: StrokeDisplay { Actual, Hairline }`,
        // engine `Pass 254.0` (`8f9fb3e`), in this repo's lock at `b1033ab`.
        // R8 again, in the other direction — registering the command is how
        // this shell says the capability arrived.
        //
        // ⚠ **Token 235, not 213.** The retired tokens 210-214 stay retired: a
        // token is an operator's saved keybinding, and handing 213 back would
        // silently rebind whatever they had put on it. 235 is contiguous with
        // rulers/grid/guides (232-234), which is where this control belongs.
        //
        // **Which convention, because the two are opposites and shipping
        // the wrong one is worse than shipping nothing.** Off means every
        // stroke is capped at ONE DEVICE PIXEL whatever the file declares —
        // AutoCAD `LWDISPLAY` off, **thick → thin**. It is NOT Acrobat's
        // *enhance thin lines*, which bumps sub-pixel strokes UP (**thin →
        // thick**). He said *"without their thickness"* and named CAD.
        //
        // **It is a toggle whose ON is the shipped behaviour**, unlike every
        // other member of this group — see
        // `crate::viewer::ViewState::line_weights` for why the label names the
        // weights rather than the hairline, and `t::view_line_weights` for why
        // it has no Settings twin.
        //
        // `doc.pages`, with the rest of the Display group: a stroke-width
        // display convention with no page under it governs nothing.
        command("view.line_weights", t::view_line_weights(), 235)
            .with_icon("line-weights")
            .enabled_when("doc.pages"),
        // Lossy on purpose: the engine skips a drawn piece whose whole extent
        // is under half a pixel. Canvas only, like line weights; the status
        // bar says how many were skipped while it is on.
        command("view.skip_tiny_details", t::view_skip_tiny_details(), 237)
            .with_icon("skip-tiny")
            .enabled_when("doc.pages"),
        // The engine's editor tint behind fillable fields, drawn ones and
        // undrawn ones alike. Canvas only; never printed or exported.
        command("view.highlight_fields", t::view_highlight_fields(), 248)
            .with_icon("form-field")
            .enabled_when("doc.pages"),
        // Acrobat's Overprint Preview, on by default. Canvas only; the status
        // bar says when it is off and the page asks for overprint.
        command("view.overprint_preview", t::view_overprint_preview(), 238)
            .with_icon("overprint")
            .enabled_when("doc.pages"),
        // Acrobat's Show Art, Trim & Bleed Boxes. Canvas furniture only.
        // 271: the first free token after `view.move_to_window`'s 270.
        command("view.page_boxes", t::view_page_boxes(), 271)
            .with_icon("page-boxes")
            .enabled_when("doc.pages"),
        //
        // > *"in our view ribbon area we need an option to show the stuff
        // > that is off page or not (and when not showing the stuff that is
        // > off page there shouldn't be a gap between pages where the stuff
        // > is, so it just goes back to looking before we added the view
        // > things that are off the page feature)."*
        //
        // **Token 236**, contiguous with rulers/grid/guides (232-234)
        // and line weights (235), which is where a Display toggle belongs.
        // The retired tokens 210-214 stay retired — a token is an
        // operator's saved keybinding.
        //
        // **It NAMES `off-page`, the glyph drawn five hours earlier
        // for `edit.offpage`, and this is the strongest shared-key case
        // this catalogue has recorded.** The convention (see
        // `catalog/edit.rs`) permits a reuse when two controls are about
        // the same SUBJECT and are never drawn side by side. These two are
        // about the same subject in the most literal sense available —
        // *content outside the sheet* — and the glyph is a picture of
        // exactly that: a sheet with one rule crossing its edge and one
        // clear of it. They sit on different tabs (View, Protect), and one
        // tab's band shows at a time. Nothing was drawn, so
        // `icons/assets/PROVENANCE.md` is untouched.
        //
        // ⚠ What tells them apart is the label, which is what the
        // convention requires the label to do: this one is a **display
        // switch** and the Protect one is a **census** that walks the
        // document and reports. Neither removes anything.
        //
        // `doc.pages`, with the rest of the Display group: a question about
        // what lies outside a sheet needs a sheet.
        command("view.off_page", t::view_off_page(), 236)
            .with_icon("off-page")
            .enabled_when("doc.pages"),
        //
        // There is no sidebar rail in this build; there is a dock, and every
        // dock panel already has its own command. So the control had nothing
        // behind it and never would have: it was not deferred work, it was a
        // command for a concept this shell does not have. Drawn FIRST in
        // View ▸ Panels and enabled with nothing open, which made it the most
        // prominent dead control in the program.
        //
        //
        // The panel it toggled no longer exists: its status is a permanent
        // strip the right dock reserves (`pdfcer_gui_bands::toolstatus`), its live
        // controls are in `pdfcer_gui_panels::properties::tool`, and its
        // disclosure block is in `pdfcer_gui_panels::properties::disclose`. A
        // toggle for a surface that is always drawn would be a control with
        // nothing to toggle, which R9 forbids.
        //
        // Recorded here rather than deleted silently, because the argument
        // for registering it was recorded here at length and a reader finding
        // a gap between 246 and 248 deserves to know it was an answer to a
        // real complaint rather than an oversight.
        command("view.panel_bookmarks", t::view_panel_bookmarks(), 241)
            .with_icon("bookmarks")
            .enabled_when("doc.open"),
        // **This carried a recorded "no icon" decision, and the decision
        // has expired.** It read: "There is no `document` (or `pages`) key in
        // `pdfcer_gui_icons::catalog`, and naming one would draw the catalogue's
        // deliberate visible slashed mark for an unknown key on a control an
        // operator uses constantly. A command with no icon renders as its
        // label, which is a real answer and the right one here — the panel's
        // name is a word, and the word is what makes it findable."
        //
        // Both halves have been overtaken:
        //
        //
        // Left standing, that comment would have read as a live reason to
        // keep a bare button in a row of glyphs. A decision whose premise has
        // been removed is not a decision any more.
        //
        // `doc.open`, not `doc.pages`, unlike every other entry in this group:
        // the Pages panel's own body handles a `/Count 0` document and says so,
        // which is more useful than a greyed toggle that cannot explain why a
        // legal PDF has no pages.
        command("view.panel_pages", t::view_panel_pages(), 245)
            .with_icon("pages")
            .enabled_when("doc.open"),
        command("view.panel_layers", t::view_panel_layers(), 242)
            .with_icon("layers")
            .enabled_when("doc.open"),
        command("view.panel_signatures", t::view_panel_signatures(), 243)
            .with_icon("signatures")
            .enabled_when("doc.open"),
        command("view.panel_tags", t::view_panel_tags(), 247)
            .with_icon("tags")
            .enabled_when("doc.open"),
        // Visible only on a dynamic XFA form, the one file it can draw (R9).
        command("view.form_preview", t::view_form_preview(), 240)
            .with_icon("forms")
            .enabled_when("doc.open"),
        command("view.output_preview", t::view_output_preview(), 239)
            .with_icon("overprint")
            .enabled_when("doc.pages"),
        command("view.preflight", t::view_preflight(), 272)
            .with_icon("preflight")
            .enabled_when("doc.pages"),
        command("view.panel_objects", t::view_panel_objects(), 244)
            .with_icon("edit-objects")
            .enabled_when("doc.pages"),
        // Was `edit.form_fill`, token 430, until the operator answered the
        // question `crate::app::modes` had been carrying: Read should fill
        // forms, because that is what Acrobat Reader does in its default
        // view. Read is shown `file` and `view` alone, and P1 gives a
        // command exactly one tab — so the verb moved to a tab Read has,
        // which meant a new id and a token in the `view.` block.
        //
        // It keeps `doc.pages` rather than `doc.open`: an AcroForm's fields
        // carry page-relative rectangles, so a document with no pages has
        // nowhere for a field to be.
        //
        // `forms` is a page carrying two input boxes — not `form-field`,
        // which makes a field and belongs to Edit. That distinction is the
        // same line this command's placement draws: filling is not authoring.
        // It does not contradict the icon ui-spec §8.14's "no dedicated
        // toolbar icon" for form filling either; that ruling is about there
        // being no fill TOOL to arm, and this is a panel toggle.
        command("view.panel_forms", t::view_panel_forms(), 246)
            .with_icon("forms")
            .enabled_when("doc.pages"),
        // Read mode and full screen are the two commands `RIBBON_IA.md` §3
        // named as having "no ribbon control at all" on a tab literally
        // called View. They have controls now, so they have glyphs.
        command("view.read_mode", t::view_read_mode(), 250).with_icon("read-mode"),
        command("view.exit_read_mode", t::view_exit_read_mode(), 249).with_icon("read-mode"),
        command("view.fullscreen", t::view_fullscreen(), 251).with_icon("fullscreen"),
        //
        // Neither had anything behind it. `egui-shell`'s dock has no floating
        // mode at all — its only `floating` is `egui`'s scroll-bar style — so
        // the first governed a capability that does not exist.
        //
        //
        // `view.floating_panels` is STILL not re-registered, and the
        // distinction is worth stating rather than leaving as an omission.
        // `MODES_AND_PANELS.md` specifies it as an **Off · Allowed setting**
        // whose default is Allowed — i.e. a preference, with a persisted
        // value, a Settings surface and a story about what happens to
        // already-floating panels when it is switched Off. None of that is
        // built, the shipped behaviour is its specified default, and a
        // control registered ahead of the preference behind it is exactly the
        // inert control this note was written to delete. It goes back the day
        // there is something for it to switch.
        //
        // `view.app_initiative`'s deletion is untouched by any of this: a
        // panel the operator deliberately floats is not the application
        // floating something over the canvas unasked, and
        // `MODES_AND_PANELS.md` draws that line explicitly.
        //
        // The second is the more interesting deletion, and worth keeping the
        // reasoning for. `view.app_initiative` was a three-position policy —
        // Never · Ask · Allowed — about whether pdfcer may float a surface over
        // the page **on its own initiative**. Its specified default was
        // **Never**, and *nothing in this build does that*: the default is
        // already true by construction. So the control existed to switch off a
        // behaviour pdfcer does not have, which is a control that cannot do
        // anything whichever way it is set.
        //
        //
        // **Neither renders PRESSED, and that is the convention rather than
        // an omission.** Office's own ribbon-display control is a caret that
        // opens a three-item menu; it does not sit lit while *Show Tabs* is
        // chosen. The surface that carries the *state* is the Settings window,
        // where both are checkboxes that show it, and the strips themselves say
        // it plainly — a ribbon with no band under its tabs, and a rail
        // shrunken to a chevroned band, are not states an operator can be
        // uncertain about.
        //
        //
        command("view.ribbon_auto_hide", t::view_ribbon_auto_hide(), 263).with_icon("collapse"),
        command("view.rail_auto_hide", t::view_rail_auto_hide(), 264).with_icon("sidebar"),
        command("view.reset_layout", t::view_reset_layout(), 254).with_icon("reset-layout"),
        //
        // They live ONLY in the `dock.tab` context menu and on a floating
        // panel's header strip — never on the ribbon — and that is forced
        // rather than chosen: each acts on *the panel the operator
        // right-clicked*, and a ribbon button has no such operand. A ribbon
        // "Float" would have to invent one (the active panel? of which
        // dock?), and an invented operand is how a command comes to act on
        // something other than what the operator was pointing at.
        //
        // Which of the three a menu offers is decided by `visible_when`
        // in the manifest, against conditions the tab handler sets per tab —
        // NOT by `enabled_when`. R9: an unavailable capability renders
        // nothing. "Dock" on a panel that is already docked is not
        // temporarily unavailable, it is meaningless, so it is absent rather
        // than greyed.
        //
        // `Enable::Always`, therefore, on all three. The condition that
        // decides whether they make sense is a *visibility* condition, and
        // adding an enable predicate as well would grey a row that has
        // already been filtered out — one gate too many, in the place where
        // an extra gate silently empties a menu (see `MenuHost::attach`'s
        // note on `offers_anything`).
        command("view.panel_float", t::view_panel_float(), 259).with_icon("floating-panels"),
        command("view.panel_dock", t::view_panel_dock(), 260).with_icon("floating-panels"),
        //
        // The refusal it retires was FALSE AT SOURCE, which is why it is
        // worth a comment rather than a silent edit. It read *"there is no
        // close art in this set"* — and `file.close` had worn `close` since the
        // set landed. An absence claim about art is checkable in one grep and
        // this one was never checked. ⇒ Verify an absence against the source,
        // never against the document that asserts it.
        //
        command("view.panel_close", t::view_panel_close(), 261).with_icon("close"),
        // **The recovery command**, and the one member of the family that
        // DOES belong on the ribbon — because it is the only one with no
        // operand. Greyed when nothing is floating: that is temporarily
        // unavailable, which is what R9 reserves greying for, and the tooltip
        // says what it would do.
        command("view.dock_all_panels", t::view_dock_all_panels(), 262)
            .with_icon("floating-panels")
            .enabled_when("panels.floating"),
        //
        // `enabled_when("docs.multiple")` and not `doc.open`: with one document
        // open there is nothing to switch to, and R9 reserves greying for
        // *temporarily* unavailable — which this is, exactly. Opening a second
        // document arms both, and the hover says what they would do.
        //
        // They exist as commands rather than as bare keyboard handling because
        // `R8` allows no other way for the shell to learn a capability is
        // present: the chords in the manifest resolve against this registry,
        // so a build without them would have Ctrl+Tab bound to nothing rather
        // than bound to something that silently does nothing.
        // **The chevron borrow ended 2026-09-04**, with art adopted from the
        // outside review of 2026-09-03, and this is the borrow whose cost is
        // easiest to state in one sentence: **"previous document" and "previous
        // page" drew the same picture.** `chevron-left` and `chevron-right` are
        // the PAGE navigation glyphs — the status bar's page stepper wears them,
        // and they are documented on their variants as *"Previous page"* and
        // *"Next page"* — so the two verbs an operator most needs to keep apart,
        // move within this file and move to another file, were one tile each.
        // Pressing the wrong one does not lose work, but it does lose your
        // place, and the operator has no way to tell in advance which it will
        // be.
        //
        // The borrow was also against a WRITTEN reservation rather than merely
        // against taste: `chevron-left.svg`'s own note keeps the bare
        // two-segment chevron for a STEP through a sequence. Switching documents
        // is a JUMP between files, and `back.svg` had already settled what a
        // jump gets — *"straight-with-shaft is the untaken slot"*. So the answer
        // was reserved in the set before these commands existed, and the borrow
        // spent a slot that was being held for exactly this.
        //
        // A page with a shafted arrow beside it. **The PAGE says what moves** —
        // a whole document, not a position within one — **and the SHAFT says how
        // far.** Distinct from [`pdfcer_gui_icons::Icon::Back`], the set's other
        // shafted left arrow, by that page: Back leaves a surface with nothing
        // else in frame, this one carries the thing being switched to.
        //
        // The two are the SAME drawing mirrored about x=24, and that is the
        // convention every navigation pair in this set follows —
        // `chevron-right.svg`'s entire comment is "mirror of chevron-left.svg",
        // and `upload.svg`/`download.svg` are described as exact mirrors about
        // y=24. Mirror; never redraw the second one by hand.
        command("view.next_document", t::view_next_document(), 255)
            .with_icon("document-next")
            .enabled_when("docs.multiple"),
        command("view.previous_document", t::view_previous_document(), 256)
            .with_icon("document-previous")
            .enabled_when("docs.multiple"),
        //
        // Its operand depends on the route: from a tab's context menu it keeps
        // the tab that was right-clicked, from the ribbon it keeps the one on
        // screen. `crate::app::PdfcerApp::tab_menu_target` is how the first is
        // supplied and `unwrap_or(active_slot)` is how the second falls back —
        // and the tooltip says *"the one you opened this on"* rather than
        // naming either, because that sentence is true from both routes.
        //
        // There is deliberately **no** `close_document` beside it. The
        // conventional tab menu has three rows — Close, Close others, Close to
        // the right — and a Close here would be a second command with
        // `file.close`'s label and `file.close`'s behaviour from the ribbon,
        // differing only in a parked operand. `no_two_commands_share_a_label`
        // and `every_menu_command_is_also_reachable_from_the_ribbon` both
        // caught the attempt, and between them they are right: closing the tab
        // you right-clicked is already the ✕ on that tab and a middle click on
        // it, which are the two gestures every operator reaches for first.
        //
        //
        // It read: *"No icon. `catalog`'s coverage table calls a context-menu
        // row's glyph decoration: a menu is a list of words, read rather than
        // scanned, and a half-iconed menu is worse than none."*
        //
        // **That reasoning is still correct about the menu**, and it is kept
        // here rather than deleted for that reason. A tab's context menu is read
        // top to bottom as a short list of sentences; glyphs down its left edge
        // are decoration, and a menu where some rows have one and some do not is
        // worse than a menu where none do.
        //
        // **What the refusal missed is that this command is on the ribbon
        // too.** `ribbontabs::view` places it on View ▸ Window, between two iconed
        // neighbours, and it is there because
        // `every_menu_command_is_also_reachable_from_the_ribbon` holds that a
        // right-click-only command is undiscoverable. On a ribbon the un-iconed
        // row is the odd one out — the tile is blank where every tile beside it
        // carries a mark — which is the *same* defect the refusal was trying to
        // avoid, arrived at from the other side. The note was reasoning about
        // one of this command's two surfaces and generalising to both.
        //
        // ⇒ Recorded rather than quietly reversed: **a reason that was true of
        // the surface it was written about, and was applied to a surface nobody
        // re-checked.**
        //
        // Two square-on sheets: a complete one in front, untouched, and behind
        // it a second carrying a small ✕ at its top-right. The front sheet is
        // the one you keep; the mark is on the others. Which document is kept
        // depends on the route — the right-clicked tab, or the one on screen —
        // and the glyph says only "this one stays, those go", which is true from
        // both, exactly as the tooltip's *"the one you opened this on"* is.
        //
        // **The distinction from [`pdfcer_gui_icons::Icon::Close`] is load-bearing
        // and getting it backwards closes the wrong documents.** `close` is a
        // bare full-frame ✕ and means *dismiss the thing in front of you*; this
        // means the opposite — the thing in front of you is the survivor. Scale
        // and placement carry that entirely: small mark, on the sheet BEHIND.
        // Distinct from [`pdfcer_gui_icons::Icon::Copy`], also two offset rects, by
        // the ✕, and from [`pdfcer_gui_icons::Icon::SaveCopy`] by having no shutter.
        command(
            "view.close_other_documents",
            t::view_close_other_documents(),
            257,
        )
        .with_icon("close-others")
        .enabled_when("docs.multiple"),
        // **Moving a document to another window.** The operand is the
        // right-clicked tab from a tab's menu and the document on screen from
        // the ribbon, as for Close others. Both wait on a saved document,
        // because the other window opens the file; `app::siblings` argues it.
        command("view.move_to_new_window", t::view_move_to_new_window(), 269)
            .with_icon("window-new")
            .enabled_when("docs.tear_off"),
        command("view.move_to_window", t::view_move_to_window(), 270)
            .with_icon("window-move")
            .enabled_when("docs.move_to_window"),
    ]
}
