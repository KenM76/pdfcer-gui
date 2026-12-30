//! # `shell::commands::catalog::pages` — the Pages tab — what happens to the set of sheets
//!
//!
//! ## The split is per TAB, and the reason it was refused before is gone
//!
//! [`super`]'s header argued against exactly this cut:
//!
//! Design and rationale: `docs/modules/pdfcer-gui/shell/commands/catalog/pages.md`.

use egui_shell::Command;

use super::command;
use pdfcer_gui_textedit::text::commands as t;

/// This band's commands, in ribbon order.
pub(super) fn band() -> Vec<Command> {
    vec![
        //
        // Every one of these needs a page to act on, so `doc.pages`
        // throughout. They additionally respect the thumbnail rail's
        // selection when there is one, which is a property of the handler
        // rather than of availability: with no selection they act on the
        // current page, which is a defined answer and not a disabled state.
        // ===================================================================
        // `new-document` is the blank-sheet glyph `file.new` draws.
        command("pages.insert_blank", t::pages_insert_blank(), 302)
            .with_icon("new-document")
            .enabled_when("doc.pages"),
        command("pages.insert_from_file", t::pages_insert_from_file(), 300)
            .with_icon("insert-pages")
            .enabled_when("doc.pages"),
        // `paste` is shared with `edit.paste`: both take the clipboard.
        command(
            "pages.insert_from_clipboard",
            t::pages_insert_from_clipboard(),
            301,
        )
        .with_icon("paste")
        .enabled_when("doc.pages"),
        // `delete` is the waste-bin glyph, shared with `format.delete` under
        // the header's shared-key convention: the verb is the same one and
        // the two are never drawn together, because Format is contextual and
        // one tab's band shows at a time. What differs is the target, which
        // is what the label says.
        command("pages.delete", t::pages_delete(), 310)
            .with_icon("delete")
            .enabled_when("doc.pages"),
        command("pages.extract", t::pages_extract(), 311)
            .with_icon("page-extract")
            .enabled_when("doc.pages"),
        // These two REUSE existing keys rather than gaining art, and the
        // reuse is the catalogue's own documented meaning rather than a
        // near-enough substitution. `pdfcer_gui_icons::Icon::ChevronUp`'s doc
        // comment already reads: *"'Move selection up' in the page rail and
        // the Combine-files list"* — it was authored 2026-08-03 for exactly
        // this verb, because `▲` (U+25B2) was VERIFIED tofu in the shipped
        // font stack.
        //
        // Drawing page-shaped art for reorder would have been the worse
        // answer twice over: two more assets to keep in step with the rest of
        // the Pages tab, and a departure from the up/down chevron pair, which
        // is the reorder convention in every list control an operator has
        // used. The pair sits side by side here with its labels, which is
        // what disambiguates `chevron-down` from its other role as a menu
        // disclosure marker.
        command("pages.move_up", t::pages_move_up(), 312)
            .with_icon("chevron-up")
            .enabled_when("doc.pages"),
        command("pages.move_down", t::pages_move_down(), 313)
            .with_icon("chevron-down")
            .enabled_when("doc.pages"),
        //
        // `combine` is [`pdfcer_gui_icons::Icon::Combine`] — `link.svg`, two closed
        // interlocking rings — and its documented owner is a DIFFERENT command:
        // `tools.merge_files`, labelled *"Combine files…"*. So the two commands
        // an operator is most likely to confuse drew one identical picture, on
        // two different tabs, and the catalogue already knew they were confusable
        // — each one's tooltip ends by naming the other (*"To combine files into
        // a new one instead, leaving this document alone, use Tools ▸ Merge
        // files"*). **A tooltip is the last thing an operator reads and a glyph
        // is the first**, so the disambiguation was being done in exactly the
        // wrong order: the picture asserted they were the same operation and the
        // hover text, seconds later, took it back. The cost of getting it wrong
        // is not a wasted click either — one of these two writes a new file and
        // changes neither input, the other consumes files into the document you
        // have open.
        //
        // `merge` is a Y-junction: two streams entering from the left, bending
        // together, leaving as one line under an arrowhead. The distinction from
        // `combine` is DIRECTION, and it maps onto the labels exactly. Two closed
        // rings are symmetric, have no free ends and make no statement about
        // which input survives — right for "Combine files", which produces a
        // third thing. Two tails in and one line out says which one survives —
        // right for "Merge into this document".
        //
        // Distinct from [`pdfcer_gui_icons::Icon::ShapeArrow`] because that
        // arrowhead terminates a single straight shaft (a `/Line` annotation is
        // a straight drag); here the head terminates a junction and the two
        // curved tails carry the whole meaning. Distinct from
        // `page-extract` two entries above, which is the same family's opposite
        // sense — an arrow LEAVING a page.
        command("pages.split", t::pages_split(), 314)
            .with_icon("split")
            .enabled_when("doc.pages"),
        command("pages.merge_into", t::pages_merge_into(), 315)
            .with_icon("merge")
            .enabled_when("doc.pages"),
        command("pages.rotate_left", t::pages_rotate_left(), 320)
            .with_icon("rotate-ccw")
            .enabled_when("doc.pages"),
        command("pages.rotate_right", t::pages_rotate_right(), 321)
            .with_icon("rotate-cw")
            .enabled_when("doc.pages"),
        //
        // `doc.pages` and no new condition, on this band's own rule stated at
        // the top of the file: with nothing picked it acts on the current
        // sheet, which is a defined answer and not a disabled state. Adding an
        // "are any picked" condition would also mean adding a string to
        // `shell::commands`' closed condition vocabulary, and a command gated
        // on a condition nothing produces is permanently and silently greyed.
        //
        // The icon is `page-single`, **shared** with `view.page_single`
        // under the header's shared-key convention. Two reasons, and only the
        // second is a preference: the two are never drawn together, because
        // View is a different tab and one tab's band shows at a time; and there
        // is no glyph in the catalogue that means "sheet size", while
        // `icons::catalog::mod` sits at 1,498 of R2's 1,500 lines, so minting
        // one is a file split rather than an icon. What distinguishes the two
        // controls is the label, which is why this one carries a label and its
        // two rotate neighbours do not.
        command("pages.crop", t::pages_crop(), 326)
            .with_icon("page-single")
            .enabled_when("doc.pages"),
        command("pages.crop_to_region", t::pages_crop_to_region(), 327)
            .with_icon("page-single")
            .enabled_when("doc.snapshot"),
        command("pages.resize", t::pages_resize(), 325)
            .with_icon("page-single")
            .enabled_when("doc.pages"),
        // The PAGE clipboard — O59 item 2. Three commands rather than a
        // chord: `app::dispatch::pageclip`'s header carries why, and the short
        // form is that the `pages.*` operand rule always resolves, so a chord
        // rung reading it would take Ctrl+C from the canvas for ever.
        //
        // Gated on `doc.pages` alone. There is no "are any picked" condition
        // and there must not be: with nothing picked these act on the current
        // sheet, which is a defined answer rather than a disabled state --
        // exactly as `pages.delete` and `pages.rotate_*` already behave.
        command("pages.copy", t::pages_copy(), 322)
            .with_icon("copy")
            .enabled_when("doc.pages"),
        command("pages.cut", t::pages_cut(), 323)
            .with_icon("cut")
            .enabled_when("doc.pages"),
        command("pages.paste", t::pages_paste(), 324)
            .with_icon("paste")
            .enabled_when("doc.pages"),
        // Pages ▸ Stamp, `RIBBON_IA.md` §5.3. `stamp` is shared with
        // `file.stamp_collection` and the markup stamp; the three are on
        // different tabs or menus and never drawn side by side.
        command("pages.bates", t::pages_bates(), 330)
            .with_icon("stamp")
            .enabled_when("doc.pages"),
        // `text` is shared with the text tools: the command writes a line of
        // text. Different tabs.
        command("pages.header_footer", t::pages_header_footer(), 333)
            .with_icon("text")
            .enabled_when("doc.pages"),
        command("pages.bates_remove", t::pages_bates_remove(), 331)
            .with_icon("delete")
            .enabled_when("doc.pages"),
        // `list` is shared with the form-field and dimension-group managers:
        // each opens a list to add to and remove from. Different tabs.
        command("pages.labels", t::pages_labels(), 332)
            .with_icon("list")
            .enabled_when("doc.pages"),
    ]
}
