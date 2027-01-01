//! # `shell::commands::catalog::markup` — the Markup tab — what is added for somebody else to read
//!
//!
//! ## The split is per TAB, and the reason it was refused before is gone
//!
//! [`super`]'s header argued against exactly this cut:
//!
//! Design and rationale: `docs/modules/pdfcer-gui/shell/commands/catalog/markup.md`.

use egui_shell::Command;

use super::command;
use pdfcer_gui_commandtext::text as t;

/// This band's commands, in ribbon order.
pub(super) fn band() -> Vec<Command> {
    vec![
        command("markup.rectangle", t::markup_rectangle(), 500)
            .with_icon("shape-rect")
            .enabled_when("doc.pages"),
        command("markup.ellipse", t::markup_ellipse(), 501)
            .with_icon("shape-ellipse")
            .enabled_when("doc.pages"),
        command("markup.arrow", t::markup_arrow(), 502)
            .with_icon("shape-arrow")
            .enabled_when("doc.pages"),
        //
        // `FEATURES.md` carried all three as *"engine-ready, but not drag-shaped;
        // each needs its own gesture"* for the whole project, and that is exactly
        // what they got: `canvas::markup::vertex` for the two click-shaped kinds
        // and `canvas::markup::ink` for the freehand one. Nothing about the
        // engine changed — `MarkupSpec::PolyLine`, `Polygon` and `Ink` have been
        // there since Pass 6.1.
        //
        // # `doc.pages`, like the four kinds above and unlike the three below
        //
        // These **arm a tool**; they do not act. That is the line the enable
        // predicate draws: a shape command is live wherever there is a page to
        // draw on, and a *mark* command is live only when there is a selection to
        // mark (`selection.text`). Getting that backwards would grey Polygon
        // until something unrelated was selected.
        //
        // # The icons are three new glyphs, and two of them are one idea
        //
        // `shape-polyline` is `shape-polygon` with its closing segment removed,
        // which is exactly how the two annotations differ (§12.5.6.13). Drawing
        // them as a pair is what makes the band teachable: an operator who learns
        // one has learned the other. `shape-ink` is deliberately *not* a reuse of
        // `text-squiggly` — that one is a periodic wave in a band under two text
        // lines and means "mark these words"; this one is an aperiodic full-tile
        // stroke and means "the path your hand took". See
        // `pdfcer_gui_icons::Icon::ShapePolyline` and its two siblings.
        command("markup.polyline", t::markup_polyline(), 503)
            .with_icon("shape-polyline")
            .enabled_when("doc.pages"),
        command("markup.polygon", t::markup_polygon(), 504)
            .with_icon("shape-polygon")
            .enabled_when("doc.pages"),
        // **Revision cloud**, registered 2026-08-19 — the operator's item 6,
        // raised three times in his own words: *"still no revision cloud
        // tool."*
        //
        // Token **507**, out of the band's own run, because 506 is
        // `markup.finish` and tokens are never reused. The ORDER on the ribbon
        // is the manifest's, not the token's, so this sits between Polygon and
        // Freehand where it belongs — beside the tool it is a variant of.
        //
        // It was in `pdfcer_gui_chrome::commandregisters::PLANNED` with the reason *"the
        // ONLY markup kind still absent for an ENGINE reason rather than a
        // gesture one"*, and that had quietly stopped being true:
        // `MarkupSpec::Cloud` shipped in `pdfcer-core` and nothing in this shell
        // noticed for weeks. A PLANNED entry is a claim about the world and it
        // decays; this one cost three weeks of the operator asking for a tool
        // whose only blocker had already been removed.
        command("markup.cloud", t::markup_cloud(), 507)
            .with_icon("shape-cloud")
            .enabled_when("doc.pages"),
        command("markup.ink", t::markup_ink(), 505)
            .with_icon("shape-ink")
            .enabled_when("doc.pages"),
        // **Finish shape** — the ribbon half of the vertex tools' ending, and
        // `measure.finish`'s twin in every respect that matters.
        //
        //
        // # Why `markup.finishable` and not `doc.pages`
        //
        // Because a Finish that is always enabled is a control that does nothing
        // on almost every press, and P3 reserves greying for *temporarily
        // unavailable* — which is exactly what this is. The predicate is the same
        // question the arm asks (`canvas::markup::vertex::finishable`, one
        // derivation shared with `vertex::finish`), so the control is live
        // precisely when pressing it would author an annotation.
        //
        // It is also where the polygon/polyline difference becomes visible: a
        // polygon needs three vertices where a polyline needs two, so after two
        // clicks this control is live for one tool and greyed for the other. The
        // operator is told the rule before they press, rather than refused after.
        //
        //
        // This registration and `catalog::measure`'s `measure.finish` carried
        // the same sentence, word for word, in two files: *"There is no
        // check-mark, tick or accept glyph in the set, and no existing key means
        // 'complete this gesture'."* That was a true statement about the
        // catalogue and it is no longer true — `finish-shape` and `check` were
        // both adopted from the outside review of 2026-09-03 — so the refusal is
        // **spent rather than overturned**, the same way
        // [`pdfcer_gui_icons::Icon::Pages`] and the Attachments paperclip record.
        // The note is rewritten rather than deleted, because a reader who finds
        // a bare `.with_icon("finish-shape")` here with no history will
        // eventually re-derive the wrong lesson from it.
        //
        // What in it was load-bearing and still is:
        //
        // * **Reusing one of the three shape glyphs would have been wrong, and
        //   still would be.** It would draw a fourth near-identical shape in
        //   this band for a command that draws nothing — it *ends* the drawing —
        //   and would undermine the pairing argument the polyline and polygon
        //   glyphs above rest on. The new asset is deliberately close to
        //   [`pdfcer_gui_icons::Icon::ShapePolyline`] and deliberately not it; see
        //   the count cue below.
        // * **Naming a key that does not exist draws a visible slashed mark**, a
        //   placeholder arriving through the back door. Every key added in this
        //   pass was checked against `Icon::name` in `icons::catalog::mapping`
        //   before it was written down.
        // * A completion verb rendering as its words was an honest fallback, not
        //   a defect — which is why the button was shippable in the meantime.
        //
        // **Why `finish-shape` here and `check` on `measure.finish`.** The
        // review supplied two candidate glyphs for these two near-identical
        // commands: `finish-shape`, a vertex run with a tick appended, and
        // `check`, a bare asymmetric tick. They must not share — two commands
        // whose labels both read "Finish", sitting one tab apart, are the last
        // pair in the build that could afford one picture, and the Measure tab's
        // five-way `measure` share is being dissolved in this same pass for
        // exactly that fault. The split is decided and recorded so nobody
        // re-litigates it:
        //
        // > **A markup's finish closes a FIGURE; a measurement's finish accepts
        // > a RESULT.** What this command commits is the vertex run Polyline or
        // > Polygon has laid down — a shape, on the page, that stays there — and
        // > `finish-shape` shows precisely that: the run, and the tick that ends
        // > it. A bare tick would say "accepted" without saying accepted WHAT,
        // > and an accept mark alone belongs to no tool. `measure.finish` takes
        // > the bare tick because it closes no figure at all; it accepts a
        // > readout, a best-fit circle's number, and a glyph depicting a vertex
        // > run would describe the wrong operation there.
        //
        // The set's one-asset-per-role rule therefore holds with both commands
        // iconed and neither borrowing.
        //
        // Two marks, because the command is two things at once: it is ABOUT a
        // vertex run in progress and it ENDS it. The run is the same figure as
        // `shape-polyline`'s — four vertices over three aperiodic segments —
        // because this is the control that finishes that tool; it is drawn
        // shorter and pushed up-left only to make room for the tick. **At 16 px
        // the surviving cue is the COUNT: one mark in the tile is Polyline, two
        // marks is Finish.** Do not enlarge the run to fill the tile. And it is
        // not [`pdfcer_gui_icons::Icon::ShowPoints`], which puts square node boxes
        // ON its run to mean "these points are aimable"; this run is bare,
        // because Finish is about the run being over and not about its vertices
        // being targets.
        command("markup.finish", t::markup_finish(), 506)
            .with_icon("finish-shape")
            .enabled_when("markup.finishable"),
        //
        // The operator, 2026-09-05: *"I also can't edit or delete nodes of a
        // markup shape once it is drawn."* `canvas::annotnodes` answered the
        // moving half that day and half-answered the other two — insert and
        // remove worked, and they needed the Points tool armed **plus** `Ctrl`
        // or `Ctrl+Shift`, with nothing on screen saying so. These two are the
        // route somebody can find.
        //
        // ## Why neither has a ribbon home, and why that is legitimate
        //
        // Both are in `pdfcer_gui_chrome::commandregisters::TAB_SCOPED`, whose bar is stated in its
        // own header and is not *"a button would be redundant"*:
        //
        // > the command needs an OPERAND a ribbon control cannot ask for.
        //
        // These do. *Add a point here* means **this edge, at this place on it**;
        // *Remove this point* means **this corner**. At the moment a ribbon
        // button is pressed the pointer is on the ribbon, so the button would
        // have to invent a subject — the first vertex? the nearest to the last
        // click? — and would then act on something other than what the operator
        // was pointing at. That is the identical argument `view.panel_float`
        // makes about the panel under the pointer, one surface along.
        //
        // And the discoverability the rule exists to protect is answered the
        // way that register asks it to be: **the capability is on the ribbon
        // even though the verb is not.** `view.tool_node` — labelled *Points* —
        // sits in the tool row and puts square anchors on every corner of the
        // selected shape. An operator who arms it learns that a drawn shape HAS
        // corners and that they are things you can aim at; where the verb that
        // adds one lives is then the universal idiom, at the pointer.
        //
        // ## One glyph for the pair
        //
        // `show-points` on both, which is this module's stated family
        // convention: a family shares a glyph when its members are told apart by
        // their labels. Two verbs on one subject, and the subject is what the
        // icon is of — the same call `edit.paste` and `edit.paste_duplicate`
        // make. It is deliberately not `finish-shape`'s run-with-a-tick or
        // `cursor-node`: this is about the POINTS, and `show-points` is the one
        // glyph in the catalog that puts square node boxes on a run to say
        // *these points are aimable*, which is exactly what the menu row is
        // about to let the operator do to one.
        //
        // ## The enable predicates, and where their answers come from
        //
        // Both are set **per right-click**, by `pdfcer_gui_canvas::menus` through
        // `MenuHost::with_conditions`, never by `PdfcerApp::conditions()` — see
        // `canvas::menuids::NODE_INSERTABLE`. A frame-top condition set describes
        // the frame; these describe one click on one edge, and there is no
        // ribbon control whose greying they could get wrong because there is no
        // ribbon control.
        //
        // The answer itself is the ENGINE's: `reshape_annotation_preview`, asked
        // with the exact `VertexEdit` the row would commit, per frame the popup
        // is open. `enabled_when` is therefore *"the engine would allow it"*,
        // and the `visible_when` on the menu item is *"the engine did not refuse
        // on grounds of the shape's kind"*. The gap between them is the greyed
        // row, which is R9's *temporarily unavailable, always explained on
        // hover* — and `markup_remove_node`'s tooltip is what does the
        // explaining, because it states the floor and therefore what would make
        // the row live again.
        //
        // ⇒ A shell-side subtype list would have been the obvious alternative
        // and is exactly what `canvas::annotnodes`' header refuses: *"every
        // question about whether an edit is allowed goes to the engine"*, so
        // that the day `/Line` learns to take a third point, this file needs no
        // edit at all.
        command("markup.add_node", t::markup_add_node(), 530)
            .with_icon("show-points")
            .enabled_when("markup.node_insertable"),
        command("markup.remove_node", t::markup_remove_node(), 531)
            .with_icon("show-points")
            .enabled_when("markup.node_removable"),
        // Drawn only when the engine would remove the right-clicked stroke.
        command("markup.remove_stroke", t::markup_remove_stroke(), 533)
            .with_icon("show-points")
            .enabled_when("doc.pages"),
        // Offered only on the canvas.markup menu, where the engine's
        // per-annotation answer decides whether the row is drawn.
        command("markup.flatten", t::markup_flatten(), 532)
            .with_icon("form-flatten")
            .enabled_when("doc.pages"),
        command("markup.highlight", t::markup_highlight(), 510)
            .with_icon("shape-highlight")
            .enabled_when("doc.pages"),
        //
        // # Why `selection.text` and not `doc.pages`
        //
        // Because these three do not arm a tool: they act **at once**, on the
        // text selection the operator has already made
        // (`pdfcer_gui_markuptools::markup::text` §1, which records that this is Acrobat's
        // model and why it was chosen over arm-then-sweep). A control gated on
        // `doc.pages` would therefore be live on every open document and would
        // do nothing on almost every press — which is what `RIBBON_IA.md` P3
        // forbids and what `measure.finish` set the precedent for answering with
        // a condition of its own.
        //
        // The predicate is the same question the dispatch arm asks, so the
        // control cannot be enabled while pressing it would decline: `conditions`
        // publishes `selection.text` from a **live** selection on the open
        // document, and `markup::text::mark` refuses anything else.
        //
        // # Where they are reachable, which is narrower than the tab suggests
        //
        // **Review, and Review alone.** Read cannot author markup (its tab list
        // is File and View, so the Markup tab is not there at all), and Edit
        // cannot make a text selection (its primary button is the content
        // marquee — `canvas::textsel::takes_the_press`), so in Edit these three
        // are drawn and permanently greyed. That is an inversion, it is
        // recorded rather than smoothed over, and it closes the day
        // `CanvasTool::Text` lands. See `pdfcer_gui_markuptools::markup::text` §2.
        //
        // # The icons
        //
        // Three new glyphs rather than a reuse of `shape-highlight`: the four
        // controls in the Text markup band differ *only* in the mark they draw,
        // so a shared glyph would make the band four identical buttons with
        // four different words — the exact opposite of the "family shares a
        // glyph" convention this module's header describes, which is for
        // commands whose difference is carried by the label.
        command("markup.underline", t::markup_underline(), 511)
            .with_icon("text-underline")
            .enabled_when("selection.text"),
        command("markup.strikeout", t::markup_strikeout(), 512)
            .with_icon("text-strikeout")
            .enabled_when("selection.text"),
        command("markup.squiggly", t::markup_squiggly(), 513)
            .with_icon("text-squiggly")
            .enabled_when("selection.text"),
        command("markup.text_box", t::markup_text_box(), 520)
            .with_icon("text-freetext")
            .enabled_when("doc.pages"),
        command("markup.callout", t::markup_callout(), 529)
            .with_icon("text-callout")
            .enabled_when("doc.pages"),
        command("markup.sticky_note", t::markup_sticky_note(), 521)
            .with_icon("text-sticky")
            .enabled_when("doc.pages"),
        command("markup.stamp", t::markup_stamp(), 522)
            .with_icon("stamp")
            .enabled_when("doc.pages"),
        command("markup.attach_file", t::markup_attach_file(), 524)
            .with_icon("attachment")
            .enabled_when("doc.pages"),
        command("markup.sound", t::markup_sound(), 527)
            .with_icon("sound")
            .enabled_when("doc.pages"),
        command("markup.screen", t::markup_screen(), 528)
            .with_icon("screen")
            .enabled_when("doc.pages"),
        command("markup.insert_text", t::markup_insert_text(), 525)
            .with_icon("text-caret")
            .enabled_when("doc.pages"),
        command("markup.replace_text", t::markup_replace_text(), 526)
            .with_icon("text-replace")
            .enabled_when("selection.text"),
        // `paste` is shared with `edit.paste`: both put the clipboard on the page.
        command(
            "markup.paste_image_stamp",
            t::markup_paste_image_stamp(),
            523,
        )
        .with_icon("paste")
        .enabled_when("doc.pages"),
        // Markup ▸ Content: second doors onto `edit.add_text` and
        // `edit.paragraphs`, under their own ids because P1 puts one id on one
        // tab. They dispatch to the same tool and the same switch, so the
        // gating is the Edit ids': `doc.pages` to arm, `mode.edit_content` to
        // switch, and the items are drawn only where content may be edited.
        command("markup.add_text", t::annotate::markup_add_text(), 514)
            .with_icon("add-text")
            .enabled_when("doc.pages"),
        command("markup.paragraphs", t::annotate::markup_paragraphs(), 515)
            .with_icon("paragraphs")
            .enabled_when("mode.edit_content"),
        command("markup.flatten_page", t::markup_flatten_page(), 541)
            .with_icon("form-flatten")
            .enabled_when("doc.pages"),
        command(
            "markup.store_appearances",
            t::markup_store_appearances(),
            542,
        )
        .with_icon("save")
        .enabled_when("doc.pages"),
        command("markup.comments", t::markup_comments(), 540)
            .with_icon("comment")
            .enabled_when("doc.open"),
    ]
}
