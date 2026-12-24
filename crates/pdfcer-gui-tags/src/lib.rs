//! # `pdfcer-gui-tags` — the document's structure tree, read-only, with the
//! picked element outlined on the page
//!
//! The tree is flattened each frame into the rows its open set shows and
//! drawn through `ScrollArea::show_rows`, so a document of ten thousand
//! paragraphs costs the rows on screen. Picking a row raises
//! [`Action::PickTag`] with the element's painted boxes (text, paths, images
//! and placed objects alike) and turns to the first; the canvas draws them as
//! a selection outline. `pdfcer-gui` re-exports it at `panels::tags` and
//! fills [`Host`] with the canvas's reveal.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-tags/lib.md`.

#![forbid(unsafe_code)]

use std::collections::HashSet;

use pdfcer_core::page_tree::Rect;
use pdfcer_core::structure_bounds::read_painted_bounds;
use pdfcer_core::structure_tree::{StructElement, StructKid, StructureTree};
use pdfcer_gui_base::tagtree::{TagPick, TagRead, element_at, no_box_reason};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::diag;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::panels::tags as t;

/// Rows at a depth below this start open, which shows a table's cells.
const OPEN_BELOW: usize = 3;
/// The deepest level drawn; a deeper tree ends in one note row.
const MAX_DEPTH: usize = 200;
/// `RevealRect`'s requester.
const WHY: &str = "tags-pick"; // ui-text-exempt: a trace token, never displayed
/// The frame data key holding the pass the panel was last drawn in.
const SHOWN: &str = "tags-panel-shown"; // ui-text-exempt: an egui data key, never displayed

/// Which rows the operator has turned from their default, per document.
#[derive(Default)]
pub struct TagsUi {
    serial: Option<u64>,
    toggled: HashSet<usize>,
}

impl TagsUi {
    fn for_doc(&mut self, serial: u64) -> &mut Self {
        if self.serial != Some(serial) {
            *self = Self {
                serial: Some(serial),
                toggled: HashSet::new(),
            };
        }
        self
    }

    fn is_open(&self, index: usize, depth: usize) -> bool {
        (depth < OPEN_BELOW) != self.toggled.contains(&index)
    }

    fn toggle(&mut self, index: usize) {
        if !self.toggled.remove(&index) {
            self.toggled.insert(index);
        }
    }
}

/// One drawn row.
struct Row {
    index: usize,
    depth: usize,
    parent_of: bool,
    open: bool,
}

/// A canvas rectangle on a page as the fractions `Action::RevealRect` carries.
pub type PageFracs = fn(egui::Rect, &pdfcer_core::page_tree::Page) -> ((f32, f32), (f32, f32));

/// What the panel needs from the app.
#[derive(Clone, Copy)]
pub struct Host {
    /// The canvas's reveal fractions, for a row's jump.
    pub fracs: PageFracs,
}

/// Draw the Tags panel.
pub fn body(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    tags: &mut TagsUi,
    host: Host,
    actions: &mut Vec<Action>,
) {
    // Read the pass before taking the data lock: egui's context lock is not
    // re-entrant, and reading it inside `data_mut` hangs the frame.
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(SHOWN), pass));
    let read = doc.tag_tree();
    let tree = match &*read {
        TagRead::Untagged => {
            trace_state("untagged", 0);
            ui.label(t::untagged());
            return;
        }
        TagRead::Failed(why) => {
            trace_state("failed", 0);
            ui.label(t::failed(why));
            return;
        }
        TagRead::Read(tree) => tree,
    };
    trace_state("read", tree.elements.len());
    if tree.elements.is_empty() {
        ui.label(t::empty());
        return;
    }
    summary(ui, tree);
    let picked = doc
        .tag_pick
        .as_ref()
        .filter(|p| p.epoch == doc.edit_epoch)
        .map(|p| p.element);
    let tags = tags.for_doc(doc.serial);
    let rows = flatten(tree, tags);
    let clicked = draw_rows(ui, tree, &rows, picked, tags);
    ui.separator();
    match picked {
        Some(i) => facts(ui, doc, tree, i),
        None => {
            ui.label(egui::RichText::new(t::pick_hint()).small().weak());
        }
    }
    if let Some(i) = clicked {
        pick(doc, tree, i, Some(host.fracs), actions);
    }
}

/// A click on page `page` at canvas point `point` while the panel shows: pick
/// the deepest element whose outline holds it, without scrolling, since it is
/// already under the pointer. A click on no element leaves the pick alone.
pub fn follow_click(
    ctx: &egui::Context,
    doc: &OpenDoc,
    page: usize,
    point: egui::Pos2,
    actions: &mut Vec<Action>,
) {
    let shown = ctx.data(|d| d.get_temp::<u64>(egui::Id::new(SHOWN)));
    if shown.is_none_or(|n| n + 1 < ctx.cumulative_pass_nr()) {
        return;
    }
    let Some(at) = doc
        .pages
        .get(page)
        .and_then(|info| pdfcer_gui_base::viewer::canvas_to_pdf_space(point, info))
    else {
        return;
    };
    let read = doc.tag_tree();
    let TagRead::Read(tree) = &*read else {
        return;
    };
    let painted = read_painted_bounds(&doc.session.view(), tree).ok();
    let bounds = |i| match &painted {
        Some(p) => tree.element_painted_bounds(i, p),
        None => tree.element_bbox(i),
    };
    let hit = element_at(
        tree.elements.len(),
        bounds,
        page,
        (f64::from(at.x), f64::from(at.y)),
    );
    match hit {
        Some(i) => pick(doc, tree, i, None, actions),
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        None => diag::trace(|| format!("tags-pick none page={}", page + 1)),
    }
}

fn trace_state(state: &str, elements: usize) {
    diag::trace_changed("tags-panel", || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("tags-panel state={state} elements={elements}")
    });
}

/// One diagnostic sentence, given its count.
type Line = fn(usize) -> String;

/// The count and the engine's diagnostics that change what the tree means.
fn summary(ui: &mut egui::Ui, tree: &StructureTree) {
    let d = &tree.diagnostics;
    ui.label(t::count(tree.elements.len()));
    let lines: [(usize, Line); 3] = [
        (d.elements_revisited, t::revisited),
        (d.page_unresolved, t::unresolved),
        (d.named_not_declared, t::not_declared),
    ];
    for (n, line) in lines {
        if n > 0 {
            ui.label(egui::RichText::new(line(n)).small().weak());
        }
    }
    for note in &d.notes {
        ui.label(egui::RichText::new(note).small().weak());
    }
    ui.separator();
}

/// The rows the open set shows, in pre-order. Kids are followed only to a
/// larger index, the engine's own termination rule, so a cyclic `/K` ends.
fn flatten(tree: &StructureTree, tags: &TagsUi) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut stack: Vec<(usize, usize)> = tree.roots.iter().rev().map(|&r| (r, 0)).collect();
    while let Some((i, depth)) = stack.pop() {
        let Some(e) = tree.elements.get(i) else {
            continue;
        };
        let kids: Vec<usize> = element_kids(e, i).collect();
        let open = !kids.is_empty() && tags.is_open(i, depth);
        rows.push(Row {
            index: i,
            depth,
            parent_of: !kids.is_empty(),
            open,
        });
        if open && depth < MAX_DEPTH {
            stack.extend(kids.into_iter().rev().map(|c| (c, depth + 1)));
        }
    }
    rows
}

fn element_kids(e: &StructElement, i: usize) -> impl Iterator<Item = usize> + '_ {
    e.kids.iter().filter_map(move |k| match k {
        StructKid::Element(c) if *c > i => Some(*c),
        _ => None,
    })
}

/// Draw the visible rows; returns the one clicked.
fn draw_rows(
    ui: &mut egui::Ui,
    tree: &StructureTree,
    rows: &[Row],
    picked: Option<usize>,
    tags: &mut TagsUi,
) -> Option<usize> {
    let mut clicked = None;
    let height = ui.spacing().interact_size.y + ui.spacing().item_spacing.y;
    egui::ScrollArea::vertical()
        .id_salt("tags-tree")
        .max_height(ui.available_height() * 0.6)
        .auto_shrink([false, true])
        .show_rows(ui, height, rows.len(), |ui, range| {
            for row in &rows[range] {
                let e = &tree.elements[row.index];
                ui.horizontal(|ui| {
                    ui.add_space(row.depth as f32 * 12.0);
                    if row.parent_of {
                        if ui.small_button(t::toggle(row.open)).clicked() {
                            tags.toggle(row.index);
                        }
                    } else {
                        ui.add_space(ui.spacing().interact_size.y);
                    }
                    let label = t::row(&e.resolved_type, e.title.as_deref());
                    let resp = ui.selectable_label(picked == Some(row.index), label);
                    diag::ui_rect(&region(row.index, &e.resolved_type), resp.rect);
                    if resp.clicked() {
                        clicked = Some(row.index);
                    }
                    if row.open && row.depth == MAX_DEPTH {
                        ui.label(egui::RichText::new(t::too_deep()).small().weak());
                    }
                });
            }
        });
    clicked
}

/// The row's harness region: `tags.row.<index>.<type>`, the type kept to
/// letters and digits so a region name holds no space.
fn region(index: usize, kind: &str) -> String {
    let kind: String = kind.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("tags.row.{index}.{kind}") // ui-text-exempt: a harness region name, never displayed
}

/// The picked element's attributes, and where it is outlined.
fn facts(ui: &mut egui::Ui, doc: &OpenDoc, tree: &StructureTree, i: usize) {
    use t::field as f;
    let Some(e) = tree.elements.get(i) else {
        return;
    };
    let lang = match (&e.lang, &e.effective_lang) {
        (Some(l), _) => Some(l.clone()),
        (None, Some(l)) => Some(t::inherited(l)),
        _ => None,
    };
    let rows = [
        (f::kind(), Some(e.resolved_type.clone())),
        (
            f::written(),
            (e.raw_type != e.resolved_type).then(|| e.raw_type.clone()),
        ),
        (f::title(), e.title.clone()),
        (f::alt(), e.alt.clone()),
        (f::actual(), e.actual_text.clone()),
        (f::lang(), lang),
        (f::scope(), e.scope.clone()),
        (
            f::headers(),
            (!e.headers.is_empty()).then(|| t::header_list(&e.headers)),
        ),
        (f::row_span(), e.row_span.map(|n| n.to_string())),
        (f::col_span(), e.col_span.map(|n| n.to_string())),
    ];
    let pick = doc.tag_pick.as_ref();
    egui::Grid::new("tags-facts").num_columns(2).show(ui, |ui| {
        for (name, value) in rows {
            if let Some(value) = value {
                ui.label(name);
                ui.label(value);
                ui.end_row();
            }
        }
        if let Some(pick) = pick.filter(|p| !p.boxes.is_empty()) {
            let pages: Vec<usize> = pick.boxes.iter().map(|(p, _)| *p).collect();
            ui.label(f::pages());
            ui.label(t::page_list(&pages));
            ui.end_row();
        }
    });
    if pick.is_some_and(|p| p.boxes.is_empty()) {
        ui.label(t::no_box(no_box_reason(tree, i)));
    }
}

/// Element `i`'s painted extent per page: text, paths, images, shadings and
/// placed objects, or its glyph hull when the pages cannot be walked.
fn painted(doc: &OpenDoc, tree: &StructureTree, i: usize) -> Vec<(usize, Rect)> {
    match read_painted_bounds(&doc.session.view(), tree) {
        Ok(painted) => tree.element_painted_bounds(i, &painted),
        Err(_) => tree.element_bbox(i),
    }
}

/// Pick element `i`: record its boxes and, from a row (`reveal` carries the
/// canvas's fractions), turn to the first page and reveal it.
fn pick(
    doc: &OpenDoc,
    tree: &StructureTree,
    i: usize,
    reveal: Option<PageFracs>,
    actions: &mut Vec<Action>,
) {
    let boxes = painted(doc, tree, i);
    let kind = tree
        .elements
        .get(i)
        .map_or("", |e| e.resolved_type.as_str());
    diag::trace(|| {
        let at: Vec<String> = boxes
            .iter()
            .map(|(p, r)| {
                format!(
                    "{}:{:.1},{:.1},{:.1},{:.1}",
                    p + 1,
                    r.llx,
                    r.lly,
                    r.urx,
                    r.ury
                )
            })
            .collect();
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "tags-pick element={i} type={kind} boxes={} at={} via={}",
            boxes.len(),
            at.join(";"),
            if reveal.is_some() { "row" } else { "page" }
        )
    });
    let first = boxes.first().copied().zip(reveal);
    actions.push(Action::PickTag(Some(TagPick {
        element: i,
        epoch: doc.edit_epoch,
        boxes,
    })));
    let Some(((page, r), fracs)) = first else {
        return;
    };
    if doc.view.page_index != page {
        actions.push(Action::GoToPage(page));
    }
    let Some(info) = doc.pages.get(page) else {
        return;
    };
    if let Some(canvas) =
        pdfcer_gui_base::viewgeometry::pdf_rect_to_canvas((r.llx, r.lly, r.urx, r.ury), info)
    {
        let (min, max) = fracs(canvas, info);
        actions.push(Action::RevealRect {
            page,
            min,
            max,
            why: WHY,
        });
    }
}
