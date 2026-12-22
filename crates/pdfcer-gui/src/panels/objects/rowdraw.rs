//! Labelling and drawing the object tree's visible rows.

use std::collections::BTreeSet;
use std::ops::Range;

use egui_shell::HandlerToken;
use pdfcer_core::layers::Layers;
use pdfcer_core::object::ObjId;

use super::provider::{self, ObjectModelProvider};
use super::{
    ObjectTreeRow, POINT_ROW_INDENT, ROWS_SLOT, RowText, expander, layered, row_description,
    row_label, row_text_room, rowclick,
};
use crate::app::state::OpenDoc;
use crate::panels::{ObjectTreeUi, elide_to_width, text_width};
use crate::shell::menus::{self, MenuHost};
use crate::text::panels::objects as t;

/// The page's layer read and the hidden set, when the tree has layer headings.
pub(super) type LayersRead = (Layers, BTreeSet<ObjId>);

/// What every row of one frame's draw reads.
pub(super) struct Ctx<'a> {
    pub(super) doc: &'a OpenDoc,
    pub(super) provider: &'a ObjectModelProvider,
    pub(super) tree: &'a ObjectTreeUi,
    pub(super) rows: &'a [ObjectTreeRow],
    pub(super) selected: &'a [usize],
    pub(super) base: f32,
    pub(super) host: Option<&'a MenuHost<'a>>,
    pub(super) layers_read: Option<&'a LayersRead>,
}

/// The clicks the rows raised, applied after the draw.
#[derive(Default)]
pub(super) struct Intents {
    pub(super) toggle_object: Option<usize>,
    pub(super) toggle_part: Option<(usize, usize)>,
    pub(super) toggle_layer: Option<Option<ObjId>>,
    pub(super) row_click: Option<rowclick::RowClick>,
    /// The commands invoked from a row's context menu, collected across the
    /// visible rows and returned. Not applied here — a panel raises intent.
    pub(super) tokens: Vec<HandlerToken>,
}

/// A row's drawn text, its full form, and whether the two differ.
struct Shown {
    label: String,
    full: String,
    overflows: bool,
}

/// Label, trace and draw the rows in `range`.
pub(super) fn visible(ui: &mut egui::Ui, cx: &Ctx<'_>, range: Range<usize>, out: &mut Intents) {
    // The pane's width is taken from the **inner** `Ui`, not from
    // the panel's, and the difference is the vertical scrollbar.
    //
    // `super::scroll_style` sets `bar_width` to 10 pt and turns the
    // floating bar off, so a bar allocates real width — and the outer
    // `available_width` does not know that yet. Eliding against the
    // outer number would leave every row about one character too long,
    // which is a row clipped by ten points with a trace line swearing
    // it fits. That is the shape of defect this whole change is about,
    // and it would have been introduced by the fix for it.
    let viewport = ui.available_width();
    let labelled = label(ui, cx, range, viewport);
    trace_elision(ui, &labelled, viewport);
    for row in labelled {
        draw(ui, cx, row, out);
    }
}

/// Label every row in the visible range, each measured against its own indent.
fn label(ui: &egui::Ui, cx: &Ctx<'_>, range: Range<usize>, viewport: f32) -> Vec<RowText> {
    // Label every row in the visible range FIRST, and measure each
    // against its own indent — a point row indented twice has 28 pt
    // less text room than the object row above it, and shortening both
    // to the same character count would leave the deep row short and
    // the shallow row cut.
    range
        .filter_map(|i| cx.rows.get(i).copied())
        .map(|row| {
            let (label, room) = match (row, cx.layers_read) {
                (ObjectTreeRow::Layer { group, count }, Some((read, off))) => {
                    let view = cx.doc.session.view();
                    let hidden = |oc| pdfcer_core::annot::oc_is_hidden(&view, oc, off);
                    (
                        layered::label(read, hidden, group, count),
                        row_text_room(viewport, row),
                    )
                }
                _ => (
                    row_label(cx.provider, row),
                    row_text_room(viewport - cx.base, row),
                ),
            };
            let shortened = elide_to_width(&label, room, |candidate| text_width(ui, candidate));
            RowText {
                row,
                full: label,
                shortened,
                description: row_description(cx.provider, row),
            }
        })
        .collect()
}

/// The `objects-rows` elision report for the rows in the viewport.
fn trace_elision(ui: &egui::Ui, labelled: &[RowText], viewport: f32) {
    // **The elision report, and it is the ONLY channel a driven
    // check can read this decision through** — `OPERATOR_REQUESTS.md`
    // O123.
    //
    // `objects-panel` above counts LAID-OUT rows, produced before the
    // draw, and the recorded lesson
    // `a_per_item_diagnostic_line_is_not_a_list_of_what_you_can_click`
    // is about exactly that: it answers *what was computed*, never
    // *what is on screen*. This line answers the second question, for
    // the rows actually in the viewport.
    //
    // ⚠ It is the application marking its own homework, and it is
    // published anyway because there is no substitute — the harness
    // cannot read the text a panel renders. What makes the check built
    // on it non-circular is the PIXEL half:
    // `the_inspector_is_one_tab_bar` samples the pane's right
    // edge, and a column of background there cannot be produced by an
    // arithmetic error in the same function that writes this line.
    //
    // `trace_changed`, not `trace`: a still panel would otherwise write
    // this sixty times a second.
    crate::diag::trace_changed(ROWS_SLOT, || {
        let elided = labelled.iter().filter(|r| r.shortened.is_some()).count();
        let visible = labelled.len();
        // ui-text-exempt: diagnostic trace, never displayed.
        // `overflow=` — the WORST row's overshoot. `elided=` alone
        // is a count, and a count cannot say whether shortened rows
        // mean the width regressed, the rows grew, or the rows are
        // simply longer than any dock width a person would want.
        //
        // ⇒ The overshoot says which. A row that needs 380 pt in a
        // 354 pt pane is a width problem; one that needs 900 is what
        // ellipsis exists for, and no width fixes it.
        //
        // It measures the **headline**, which is what the row draws
        // — see `row_label` — so it asks the honest question: *"how
        // much wider would this pane have to be for the row it
        // actually draws to fit?"*
        let overflow = labelled
            .iter()
            .filter(|r| r.shortened.is_some())
            .map(|r| text_width(ui, &r.full))
            .fold(0.0_f32, f32::max);
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "objects-rows visible={visible} elided={elided} pane={viewport:.1} overflow={overflow:.1}"
        )
    });
}

/// Draw one labelled row.
fn draw(ui: &mut egui::Ui, cx: &Ctx<'_>, row: RowText, out: &mut Intents) {
    let RowText {
        row,
        full,
        shortened,
        description,
    } = row;
    // Three strings per row from here down, and the trio is the
    // whole of O123's row work: `label` is what is DRAWN, `full` is
    // the un-shortened form of that same text, and `description` is
    // the object's LONG form. The first two are the same string on
    // a row that fits, and `full` is not hung on a hover then — a
    // tooltip repeating a fully visible label is noise.
    //
    // `description` is different in kind and is hung on **every**
    // object row, elided or not: the drawn text is a headline that
    // omits the paint style, the stroke width and the font, so a
    // row that fits perfectly is still a summary and the operator
    // is still owed the rest. It is a superset of
    // `full` — same record, more clauses — so where it is attached
    // it recovers the elided tail as well.
    let overflows = shortened.is_some();
    let label = shortened.unwrap_or_else(|| full.clone());
    let s = Shown {
        label,
        full,
        overflows,
    };
    match row {
        ObjectTreeRow::Layer { group, .. } => layer_row(ui, cx, group, &s, out),
        ObjectTreeRow::Object { index } => {
            object_row(ui, cx, index, &s, description.as_deref(), out)
        }
        ObjectTreeRow::Part { object, part } => part_row(ui, cx, (object, part), &s, out),
        ObjectTreeRow::Point { .. } => {
            ui.horizontal(|ui| {
                ui.add_space(cx.base + POINT_ROW_INDENT);
                // A point row gains the recovery hover it never
                // had. It could not overflow before — it was
                // horizontally scrollable like every other row —
                // and it can now, because it is shortened like
                // every other row. A coordinate pair cut
                // mid-number is exactly the failure O123 names.
                let resp = ui
                    .label(s.label.as_str())
                    .on_hover_text(t::object_tree_node_tooltip());
                if s.overflows {
                    resp.on_hover_text(s.full.as_str());
                }
            });
        }
        ObjectTreeRow::PointsCapped { .. } => {
            ui.horizontal(|ui| {
                ui.add_space(cx.base + POINT_ROW_INDENT);
                let resp = ui.label(egui::RichText::new(s.label.as_str()).small().weak());
                // The capped-rows notice carries BOTH numbers by
                // design — a silently truncated list is
                // indistinguishable from a short one — so it is the
                // one row here that must never lose its tail
                // without a way back to it.
                if s.overflows {
                    resp.on_hover_text(s.full.as_str());
                }
            });
        }
    }
}

/// A layer heading: its expander and its label.
fn layer_row(ui: &mut egui::Ui, cx: &Ctx<'_>, group: Option<ObjId>, s: &Shown, out: &mut Intents) {
    ui.horizontal(|ui| {
        let open = !cx.tree.layers_collapsed.contains(&group);
        if expander(ui, open)
            .on_hover_text(t::object_tree_layer_expander_tooltip())
            .clicked()
        {
            out.toggle_layer = Some(group);
        }
        let resp = ui
            .label(s.label.as_str())
            .on_hover_text(t::object_tree_layer_tooltip());
        if s.overflows {
            resp.on_hover_text(s.full.as_str());
        }
    });
}

/// A page object: expander, selectable label, hover, click and context menu.
fn object_row(
    ui: &mut egui::Ui,
    cx: &Ctx<'_>,
    index: usize,
    s: &Shown,
    description: Option<&str>,
    out: &mut Intents,
) {
    ui.horizontal(|ui| {
        ui.add_space(cx.base);
        if cx.provider.part_count(index) > 0 {
            let open = cx.tree.objects_expanded.contains(&index);
            if expander(ui, open).clicked() {
                out.toggle_object = Some(index);
            }
        } else {
            // R83: the gap is held so labels stay
            // aligned, but no dead control is drawn — a
            // leaf has nothing to expand and should not
            // offer to.
            ui.add_space(t::OBJECT_TREE_EXPANDER_WIDTH);
        }
        let mut resp = ui
            .selectable_label(cx.selected.contains(&index), s.label.as_str())
            .on_hover_text(t::objects_dock_row_tooltip());
        // The long form, always — see the note above the
        // match. `None` is unreachable for an object row
        // whose index resolved, and the `else` arm is the
        // row whose object has gone: it falls back to the
        // elided-tail hover rather than inventing one.
        if let Some(description) = description {
            resp = resp.on_hover_text(description);
        } else if s.overflows {
            resp = resp.on_hover_text(s.full.as_str());
        }
        if crate::diag::enabled() {
            crate::diag::ui_rect_visible(
                &format!("objects.row.{index}"),
                resp.rect,
                ui.clip_rect(),
            );
        }
        // See `rowclick`: a right-click inside the
        // selection keeps it for the menu.
        if let Some(click) = rowclick::RowClick::read(&resp, index) {
            out.row_click = Some(click);
        }
        // Attached on every frame, not only on the frame
        // of the click: `egui` draws an open popup until
        // it is dismissed. With no host, or with nothing
        // on offer, this does nothing and opens nothing.
        if let Some(host) = cx.host {
            out.tokens.extend(host.attach(&resp, menus::OBJECTS_ROW));
        }
    });
}

/// A part of an expanded object: a subpath gets an expander, a text run a gap.
fn part_row(
    ui: &mut egui::Ui,
    cx: &Ctx<'_>,
    (object, part): (usize, usize),
    s: &Shown,
    out: &mut Intents,
) {
    ui.horizontal(|ui| {
        ui.add_space(cx.base + t::OBJECT_TREE_INDENT);
        // A part has points exactly when it is a
        // SUBPATH; a text run has no anchors. Asking the
        // provider's one dispatcher rather than matching
        // on the object's kind here is what stops a
        // second predicate drifting out of step with it.
        if matches!(
            cx.provider.part_kind(object),
            Some(provider::PartKind::Subpath)
        ) {
            let open = cx.tree.parts_expanded.contains(&(object, part));
            if expander(ui, open).clicked() {
                out.toggle_part = Some((object, part));
            }
        } else {
            ui.add_space(t::OBJECT_TREE_EXPANDER_WIDTH);
        }
        let resp = ui
            .label(s.label.as_str())
            .on_hover_text(t::object_tree_part_tooltip());
        if s.overflows {
            resp.on_hover_text(s.full.as_str());
        }
    });
}
