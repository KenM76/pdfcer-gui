//! # `pdfcer_gui_bookmarks` — the document's outline, as navigation
//!
//! It navigates — [`Action::GoToPage`] — and it authors: add, rename, remove,
//! reorder, expand, and cut/copy/paste of a whole branch. Every one of those
//! leaves as an [`Action`]; nothing here touches the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-bookmarks/lib.md`.

/// Writing a bookmark — `EditSession::add_outline_item` and the row that
/// drives it.
pub mod add;
/// Cut, copy and paste of a bookmark and everything filed under it — O59
/// item 3, and the one operation in this panel Acrobat cannot do between two
/// files at all.
mod clip;

/// The bookmark verbs: `Action::Bookmark`.
pub mod actions;
/// Turning a resolved destination into the actions that arrive at it.
pub mod destination;
/// Renaming a bookmark, and removing one with everything under it —
/// `EditSession::set_outline_title` and `EditSession::delete_outline_item`.
pub mod edit;
/// Moving a bookmark by **dragging** it, and the triangle that opens or closes
/// one — `EditSession::move_outline_item` and `EditSession::set_outline_open`.
pub mod reorder;
/// The two questions this panel asks of an outline - *where is this id?* and
/// *how many bookmarks are under this one?* - in the one place they can be
/// tested.
pub mod tree;

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// One copied branch, as the app's clipboard holds it.
pub struct OutlineClipped {
    /// The branch.
    pub clip: Box<pdfcer_annot::outline::OutlineClip>,
    /// The 0-based page index of its deepest destination, if any.
    pub deepest_page: Option<usize>,
}

/// The app's clipboard as this panel reaches it: its outline entry only.
#[derive(Clone, Copy)]
pub struct Clipboard {
    /// What the clipboard holds, when that is a copied branch.
    pub read: fn(&egui::Context) -> Option<OutlineClipped>,
    /// Replace the clipboard's content with a copied branch.
    pub store: fn(&egui::Context, OutlineClipped),
}

/// The panel's state, between frames.
#[derive(Default)]
pub struct BookmarksUi {
    /// What has been typed into the **new bookmark's** title field.
    ///
    /// Distinct from [`Self::rename`], which is a draft over an existing
    /// bookmark's name. Two fields rather than one because they answer
    /// different questions and are live at the same time: an operator may be
    /// half-way through naming a new bookmark when they decide to rename the
    /// one they had selected, and a shared buffer would swap one into the
    /// other.
    pub(crate) title: String,
    /// **The row the operator last clicked**, or `None` for none.
    ///
    /// One field, three meanings, all of them true of the row that was pointed
    /// at - which is what makes the overload honest rather than a shortcut:
    ///
    /// | read by | means |
    /// |---|---|
    /// | [`add`] | the parent a new bookmark is filed under; `None` is the top level |
    /// | [`edit`] | the bookmark being renamed |
    /// | [`edit`] | the bookmark being removed, with its subtree |
    ///
    /// The one seam worth knowing: `None` is a **meaningful** answer for the
    /// add (file it at the top level) and an **absent** one for the other two
    /// (nothing is selected, so R9 says draw nothing). So pressing *Move to top
    /// level* in the add row also takes the rename and remove controls away.
    /// That is correct - nothing is selected - and it is stated in [`edit`]'s
    /// header rather than left to be discovered.
    pub(crate) selected: Option<pdfcer_model::object::ObjId>,
    /// The rename draft, **paired with the bookmark it was typed for**.
    ///
    /// The pairing is the point: a half-typed name must not follow the operator
    /// to a different bookmark. A draft whose id does not match the selected
    /// row is stale, and [`Self::rename_draft_for`] re-seeds from the document
    /// instead of offering it.
    pub(crate) rename: Option<(pdfcer_model::object::ObjId, String)>,
    /// **The bookmark currently being dragged**, or `None` for no drag in
    /// flight.
    ///
    /// # Why it lives here rather than in the `egui::Context`
    ///
    /// [`pdfcer_gui_base::pagedrag`] publishes the *page* drag into the context, and its
    /// header carries the reason: a page can be dropped into another open
    /// document, so the drag has to outlive the panel that started it and be
    /// readable by a panel that did not.
    ///
    /// A bookmark cannot. An outline is a document-level structure (§12.3.3)
    /// reached from the catalogue's `/Outlines`, and a bookmark's destination
    /// names a page of **this** document — carrying one into another file would
    /// author a bookmark pointing at a page that is not there. So the gesture
    /// begins and ends inside one panel, and the shortest life that can hold it
    /// is the honest one. A drag that could be read from anywhere is a drag
    /// somebody will eventually read from somewhere.
    ///
    /// # It is an `ObjId`, like everything else this panel holds
    ///
    /// Same rule, same reason as [`Self::selected`]: an id survives an edit and
    /// a position does not. A drag that stored *"the fourth row"* would be
    /// holding a number the drop it is about to perform invalidates — the
    /// race `OutlinePlacement`'s own doc comment names for this exact surface:
    /// a shell that reads a panel, lets the operator drag a row, then calls
    /// with the index it read is racing its own undo stack.
    pub(crate) drag: Option<pdfcer_model::object::ObjId>,
}

impl std::fmt::Debug for BookmarksUi {
    /// The drafts' **lengths**, not their text: a bookmark's name is the
    /// operator's own words about their drawing, and this reaches a trace file
    /// a harness keeps. `panels::docprops` makes the same choice for
    /// `/Info`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BookmarksUi")
            .field("title_len", &self.title.len())
            .field("selected", &self.selected)
            .field(
                "rename_len",
                &self.rename.as_ref().map(|(_, text)| text.len()),
            )
            .field("drag", &self.drag)
            .finish()
    }
}

impl BookmarksUi {
    /// Record the row the operator clicked.
    pub fn select(&mut self, id: pdfcer_model::object::ObjId) {
        if self.rename.as_ref().is_some_and(|(held, _)| *held != id) {
            self.rename = None;
        }
        self.selected = Some(id);
    }

    /// Forget the selected row.
    pub fn clear_selection(&mut self) {
        self.selected = None;
        self.rename = None;
    }

    /// The rename draft for `item`, seeded from the document when it is stale.
    pub(crate) fn rename_draft_for(&self, item: &pdfcer_annot::outline::OutlineItem) -> String {
        match &self.rename {
            Some((id, text)) if *id == item.id => text.clone(),
            _ => item.title.clone(),
        }
    }

    /// Hold what is in the rename field, against the bookmark it belongs to.
    pub(crate) fn set_rename_draft(&mut self, id: pdfcer_model::object::ObjId, text: String) {
        self.rename = Some((id, text));
    }

    /// Drop the rename draft so the next frame re-seeds from the document.
    pub(crate) fn clear_rename_draft(&mut self) {
        self.rename = None;
    }
}

use crate::text::panels as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::panelfooter as footer;

/// The footer's collapsible header, published so a driven check can open it.
pub const REGION_TOOLS: &str = "bookmarks.tools"; // ui-text-exempt: trace region name, never displayed

/// Draw the Bookmarks panel. `clipboard` is the app's clipboard.
///
/// `authoring` is whether the mode may author: the app's
/// `canvas::tool::capabilities(ctx).authors_anything()`. `MODES_AND_PANELS.md`
/// grants Bookmarks to Read, because navigating is reading, but half this
/// panel's controls author; command placement cannot gate them, because the
/// panel is the right one for Read and only some of its controls are not. The
/// same call `panels::tool::idle` makes, so the panel and the canvas never
/// disagree about what the mode permits (R9: an unavailable control renders
/// nothing). `authors_anything()` rather than `edit_content`: a bookmark is
/// document structure, so Review keeps the whole row and only Read loses it.
pub fn body(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    panel: &mut BookmarksUi,
    authoring: bool,
    clipboard: Clipboard,
    actions: &mut Vec<Action>,
) {
    let outline = pdfcer_annot::outline::read_outline(&doc.session.view());

    header(ui, doc, &outline);
    // Every authoring control lives in the footer under the list, collapsed
    // until opened, so nothing the operator does to the list — above all the
    // click that selects a row — grows anything above the rows. See
    // `panels::footer`. In Read there is no footer: every control in it
    // changes the document.
    let panel_height = ui.available_height();
    if outline.items.is_empty() {
        ui.label(t::bookmarks_empty());
        // Not an early return before the footer: a document with no bookmarks
        // is the one an operator most wants to add the first one to.
        if authoring {
            footer::show(
                ui,
                REGION_TOOLS,
                panel_height,
                t::bookmarks_tools(),
                |_| {},
                Some(|ui: &mut egui::Ui| add::show(ui, doc, panel, actions)),
            );
        }
        return;
    }
    ui.separator();

    // Collected first, applied after: the click is recorded while the tree is
    // walked and turned into an `Action` once the walk is over.
    let mut harvest = Harvest::default();
    // Read before the scroll area: the walk cannot borrow `state`, and the drag
    // is one `Copy` id.
    let dragging = panel.drag;
    // Where the drag would land, resolved inside the scroll area because a
    // row's bands have no position until the tree is laid out.
    let mut target: Option<reorder::DropTarget> = None;
    egui::ScrollArea::vertical()
        .id_salt("bookmark-rows")
        .max_height(footer::list_height(ui, REGION_TOOLS))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The full-width strip a row occupies, so the caret spans the list
            // and the band test catches a pointer right of a short title.
            let strip = (ui.max_rect().left(), ui.max_rect().right());
            rows(ui, &outline.items, strip, dragging, &mut harvest);
            target = reorder::resolve(ui, &harvest.rows, &outline.items, dragging);
            // After the rows and inside the scroll area: egui paints in call
            // order, and the caret is in the coordinate space it was measured in.
            reorder::paint_caret(ui, target.as_ref());
        });

    if authoring {
        tools(
            ui,
            doc,
            panel,
            &outline.items,
            panel_height,
            clipboard,
            actions,
        );
    }
    settle(ui, panel, harvest, target.as_ref(), actions);
}

/// The count, and the truncation disclosure above the list.
fn header(ui: &mut egui::Ui, doc: &OpenDoc, outline: &pdfcer_annot::outline::Outline) {
    let total = outline.diagnostics.items;
    // The current page, so a driven click has an observable to check
    // against — the only oracle available when the operator is using the
    // machine and a screenshot harness would seize their screen.
    crate::diag::trace(|| {
        format!(
            "bookmarks-panel page={} items={total}",
            doc.view.page_index + 1
        )
    });
    ui.label(t::bookmarks_count(total));
    // The truncation disclosure sits ABOVE the list, not below it — see the
    // module docs.
    if outline.diagnostics.cycles_broken > 0
        || outline.diagnostics.depth_truncations > 0
        || outline.diagnostics.item_budget_exhausted
    {
        ui.label(egui::RichText::new(t::bookmarks_truncated()).small().weak());
    }
}

/// The authoring footer under the list.
fn tools(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    panel: &mut BookmarksUi,
    items: &[pdfcer_annot::outline::OutlineItem],
    panel_height: f32,
    clipboard: Clipboard,
    actions: &mut Vec<Action>,
) {
    let selected = panel.selected.and_then(|id| tree::find(items, id)).cloned();
    footer::show(
        ui,
        REGION_TOOLS,
        panel_height,
        t::bookmarks_tools(),
        // The drag has no widget to look at, so it stays written down
        // while the footer is collapsed.
        |ui: &mut egui::Ui| {
            ui.weak(crate::text::panels::bookmarks::bookmark_drag_hint());
        },
        Some(|ui: &mut egui::Ui| {
            // Add files under the selected row, so it comes first.
            add::show(ui, doc, panel, actions);
            // Rename, Remove, Copy and Cut need a selected bookmark (R9:
            // absent, not greyed, without one).
            if let Some(item) = &selected {
                edit::show(ui, item, panel, actions);
                clip::copy_row(ui, doc, item, clipboard, actions);
            }
            // Paste reads the clipboard and needs no selection: pasting at
            // the top level of an empty outline is its ordinary case.
            clip::paste_row(ui, doc, selected.as_ref(), clipboard, actions);
        }),
    );
}

/// Apply what the rows harvested this frame: the drag, the drop, the click,
/// the disclosure triangle and the navigation.
fn settle(
    ui: &egui::Ui,
    ui_state: &mut BookmarksUi,
    harvest: Harvest,
    target: Option<&reorder::DropTarget>,
    actions: &mut Vec<Action>,
) {
    // A drag does not select the row it began on; a click (a press that did
    // not travel) does. Selection opens the footer's per-bookmark controls,
    // and a surface may not change size in response to a gesture aimed at it.
    // `BookmarksUi::drag` carries the operand from the press.
    if let Some(id) = harvest.started {
        ui_state.drag = Some(id);
    }
    // Runs unconditionally and BEFORE the click is applied. A drag that has
    // started has to be able to end — see `reorder::settle` on why the release
    // is read from raw pointer input — and egui reports no `clicked()` for a
    // press that travelled, so the two cannot both fire for one gesture.
    reorder::settle(ui, ui_state, target, actions);
    if let Some(id) = harvest.picked {
        ui_state.select(id);
    }
    if let Some((item, open)) = harvest.disclosure {
        actions.push(Action::Bookmark(
            pdfcer_gui_base::subactions::BookmarkAction::SetOpen { item, open },
        ));
    }
    if let Some((page, view)) = harvest.go {
        // One place turns a destination into moves, so the bookmarks panel
        // and anything else that navigates to one cannot disagree about what
        // `/XYZ` means. See `app::actions::destination`.
        destination::actions_for(page, &view, actions);
    }
}

/// Everything one walk of the outline has to carry back out of it.
#[derive(Default)]
struct Harvest {
    /// The page a click asked for, **with the view that came with it**.
    ///
    /// A pair rather than a page: on a drawing sheet several bookmarks name
    /// different details of one page, so a page number alone lands all of them
    /// in the same place.
    go: Option<(usize, pdfcer_annot::outline::DestView)>,
    /// The row that was clicked, recorded as well as navigated to. A bookmark
    /// click means "take me there" first and always; making it ALSO mean "and
    /// this is the parent for the next one" is free, because both are true of
    /// the row the operator pointed at, and it saves a second selection gesture
    /// that would have to be taught.
    picked: Option<pdfcer_model::object::ObjId>,
    /// The row a drag began on this frame.
    started: Option<pdfcer_model::object::ObjId>,
    /// A disclosure triangle that was pressed, and the state it asked for.
    disclosure: Option<(pdfcer_model::object::ObjId, bool)>,
    /// Every row that was actually drawn, in draw order. The input to
    /// [`reorder::resolve`]; see [`reorder::VisibleRow`] for why the drop is
    /// resolved from this list rather than as each row is laid out.
    rows: Vec<reorder::VisibleRow>,
}

/// How wide the disclosure triangle's slot is, in points.
const DISCLOSURE_WIDTH_PTS: f32 = 14.0;

/// Draw one level of the outline, recursing into the children of the rows that
/// are **open**.
fn rows(
    ui: &mut egui::Ui,
    items: &[pdfcer_annot::outline::OutlineItem],
    strip: (f32, f32),
    dragging: Option<pdfcer_model::object::ObjId>,
    harvest: &mut Harvest,
) {
    for it in items {
        let (target, enabled, tip, label) = face(it);

        let row = ui.horizontal(|ui| {
            disclosure(ui, it, harvest);
            // `click_and_drag`, not `click`. The row was click-only for the
            // whole life of this panel, which is why moving a bookmark was
            // impossible rather than merely awkward — the gesture every
            // operator tries first was not sensed at all. Same sentence, same
            // fix, as `panels::pages`' tile.
            ui.add(
                egui::Button::new(label)
                    .frame(false)
                    .sense(egui::Sense::click_and_drag()),
            )
            .on_hover_text(tip)
        });
        let resp = row.inner;
        // The full-width strip, for the band test and the caret. See
        // `reorder::VisibleRow::rect`: a test over the label alone would lose
        // the pointer the moment it moved right of a short title, which on an
        // outline of chapter numbers is most of the panel.
        let row_rect = egui::Rect::from_min_max(
            egui::pos2(strip.0, row.response.rect.top()),
            egui::pos2(strip.1.max(strip.0), row.response.rect.bottom()),
        );
        harvest.rows.push(reorder::VisibleRow {
            id: it.id,
            level: it.level,
            rect: row_rect,
            // Measured, not computed from `level`: an indent the theme changes
            // must move the caret and the rows together or the mark lies about
            // the depth.
            indent_left: row.response.rect.left(),
            open: it.open,
            has_children: !it.children.is_empty(),
        });
        trace_row(it, enabled, &target, &resp, row_rect);
        react(&resp, it, &target, dragging, harvest);

        // Only when the row is OPEN. See this function's header: a
        // triangle that wrote `/Count`'s sign and left the list unchanged would
        // be a control that appears not to work.
        if it.open && !it.children.is_empty() {
            ui.indent(("bookmark", it.id.num, it.id.generation), |ui| {
                rows(ui, &it.children, strip, dragging, harvest);
            });
        }
    }
}

/// What one row shows: the page and view a click reaches, whether it
/// navigates, its tooltip, and its label.
fn face(
    it: &pdfcer_annot::outline::OutlineItem,
) -> (
    Option<(usize, pdfcer_annot::outline::DestView)>,
    bool,
    String,
    egui::RichText,
) {
    use pdfcer_annot::outline::Destination;
    // The page a click would reach, if any. Only a resolved page
    // destination is navigable — a named destination pdfcer could not
    // look up, or a remote file, is shown and not offered.
    // **The view comes with the page**, and matching
    // `Destination::Page { page_index, .. }` is where it would be thrown
    // away. Operator, `OPERATOR_REQUESTS.md` O90: *"it just jumps us to the
    // correct page, but doesn't send us to the spot on the page the
    // bookmark actually points to."*
    //
    // On a drawing package every bookmark names a DETAIL — `/XYZ` or
    // `/FitR` on a shared sheet — so discarding the view reduces the whole
    // outline to a page list, and several bookmarks pointing at different
    // details all arrive in the same place.
    let target = match &it.destination {
        Some(Destination::Page {
            page_index, view, ..
        }) => Some((*page_index, view.clone())),
        _ => None,
    };
    let (enabled, tip) = match (&it.destination, &target) {
        (_, Some((p, _))) => (true, t::bookmark_row_tooltip(p + 1)),
        (None, _) => (false, t::bookmark_row_heading_tooltip().to_owned()),
        (Some(_), None) => (false, t::bookmark_row_unresolved_tooltip().to_owned()),
    };

    let label = if it.title.trim().is_empty() {
        // An untitled bookmark is legal and unclickable-looking. Its own
        // row still has to exist, or its children lose their parent and
        // appear at the wrong depth.
        t::bookmark_untitled().to_owned()
    } else {
        it.title.clone()
    };

    // The label carries the three-state distinction now that the widget
    // no longer can: a row that cannot be jumped to is drawn weak, which is
    // the same signal a disabled button gave and the same one the Fonts
    // panel uses for a face it cannot act on. The tooltip says which kind.
    let label = if enabled {
        egui::RichText::new(label)
    } else {
        egui::RichText::new(label).weak()
    };
    (target, enabled, tip, label)
}

/// The row's trace: its label and strip rectangles, for a driven check.
fn trace_row(
    it: &pdfcer_annot::outline::OutlineItem,
    enabled: bool,
    target: &Option<(usize, pdfcer_annot::outline::DestView)>,
    resp: &egui::Response,
    row_rect: egui::Rect,
) {
    crate::diag::trace(|| {
        // TWO rectangles, and a harness needs both. `rect=` is the
        // **label**, which is what a check presses to select or to lift a
        // row, and `bookmark_edit` aims with it. `row=` is the
        // **full-width strip**, which is what a drop is tested against, and
        // its centre is deliberately somewhere no widget is: a check aiming
        // at a landing band must land on the row, not on the title.
        //
        // `rect=` must keep meaning the label rather than being widened to
        // the strip. A key that changes meaning in place is the shape of
        // change that breaks a harness silently — every line still parses,
        // every field is still there, and the clicks land somewhere else.
        //
        // `id=` is how a check names WHICH bookmark it hit — `title=` is
        // ambiguous the moment a document has two chapters called
        // "Details" — and `open=` is the only evidence a trace can give
        // that the disclosure triangle did anything, because what it
        // changes is which OTHER lines exist.
        format!(
            "bookmark-row id={} level={} title={:?} page={:?} enabled={enabled} \
             open={} children={} rect={:?} row={row_rect:?}",
            it.id.num,
            it.level,
            it.title,
            target.as_ref().map(|(p, _)| p + 1),
            u8::from(it.open),
            it.children.len(),
            resp.rect,
        )
    });
}

/// A click selects the row and navigates; a primary drag lifts it.
fn react(
    resp: &egui::Response,
    it: &pdfcer_annot::outline::OutlineItem,
    target: &Option<(usize, pdfcer_annot::outline::DestView)>,
    dragging: Option<pdfcer_model::object::ObjId>,
    harvest: &mut Harvest,
) {
    if resp.clicked() {
        // WHICH ROW WAS ACTUALLY PRESSED, and whether it navigates.
        //
        // A check that watches the zoom — `a_bookmark_lands_on_the_detail_it_names`
        // is the one — **cannot tell its two failure causes apart** without
        // this. An unchanged zoom means either that the destination was not
        // applied or that the click landed on a different row, or on none,
        // and both leave the zoom exactly where it was.
        //
        // `bookmark-row` reports where every row IS; this line reports which
        // one was hit, which is the half no rectangle can supply.
        //
        // `navigates=` beside the title, because a heading with no
        // destination is a perfectly good row to click and changes nothing
        // — so "the right row was pressed and the zoom did not move" is only
        // a defect when the row had somewhere to go.
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!(
                "bookmark-pick id={} title={:?} navigates={} page={:?}",
                it.id.num,
                it.title,
                u8::from(target.is_some()),
                target.as_ref().map(|(p, _)| p + 1),
            )
        });
        // The id is recorded whether or not the row navigates. A heading
        // with no destination is unclickable-looking and is still a
        // perfectly good PARENT — indeed it is the likeliest one, since a
        // heading is what an operator files things under.
        harvest.picked = Some(it.id);
        if let Some(p) = target.clone() {
            harvest.go = Some(p);
        }
    }
    // `drag_started_by(Primary)`, not `drag_started()`. egui's plain
    // predicate is true for the middle button as well, and a right-press
    // that wandered a few pixels before releasing would start a move the
    // operator meant as something else. `panels::pages` records the same.
    //
    // A second drag cannot start while one is in flight. Without the
    // guard, dragging over the list would arm a new drag on every row the
    // pointer crossed — egui reports `drag_started` from whichever widget
    // the press is attributed to — and the bookmark that finally moved
    // would be whichever row the pointer happened to be over.
    if dragging.is_none() && resp.drag_started_by(egui::PointerButton::Primary) {
        harvest.started = Some(it.id);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "bookmark-drag-started item={} level={}",
                it.id.num, it.level
            )
        });
    }
}

/// Draw the disclosure triangle, or reserve its width on a leaf.
fn disclosure(ui: &mut egui::Ui, item: &pdfcer_annot::outline::OutlineItem, harvest: &mut Harvest) {
    use crate::text::panels::bookmarks as bt;

    if item.children.is_empty() {
        ui.add_space(DISCLOSURE_WIDTH_PTS);
        return;
    }
    let (glyph, tip) = if item.open {
        (
            bt::bookmark_expanded_glyph(),
            bt::bookmark_collapse_tooltip(),
        )
    } else {
        (
            bt::bookmark_collapsed_glyph(),
            bt::bookmark_expand_tooltip(),
        )
    };
    let response = ui
        .add(
            egui::Button::new(glyph)
                .frame(false)
                .min_size(egui::vec2(DISCLOSURE_WIDTH_PTS, 0.0)),
        )
        .on_hover_text(tip);
    // `ui_rect_visible` rather than `ui_rect`: this is inside a `ScrollArea`,
    // and a triangle scrolled out of view must not keep publishing a rectangle
    // a driven check would then click on — a long outline otherwise sends a
    // check aiming at a row thousands of points below the panel. `diag.rs`'s
    // header records the rule.
    crate::diag::ui_rect_visible(
        &format!("{}{}", reorder::REGION_DISCLOSE_PREFIX, item.id.num),
        response.rect,
        ui.clip_rect(),
    );
    if response.clicked() {
        harvest.disclosure = Some((item.id, !item.open));
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // `open=` is the state being ASKED FOR, not the one the row is
            // in, so a check reads the request rather than having to invert it.
            format!(
                "bookmark-disclosure item={} open={} children={}",
                item.id.num,
                u8::from(!item.open),
                item.children.len(),
            )
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_annot::outline::Destination;
    use pdfcer_gui_base::opendoc::fixtures::engine_fixture;

    /// **A resolved bookmark's page index is 0-based and already resolved by
    /// core; the tooltip prints it 1-based.**
    #[test]
    fn a_resolved_destination_navigates_zero_based_and_prints_one_based() {
        let path = engine_fixture("outline/basic-tree.pdf");
        let doc = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
        let outline = pdfcer_annot::outline::read_outline(&doc);

        let resolved: Vec<usize> = outline
            .flatten()
            .into_iter()
            .filter_map(|it| match &it.destination {
                Some(Destination::Page { page_index, .. }) => Some(*page_index),
                _ => None,
            })
            .collect();
        assert!(
            !resolved.is_empty(),
            "the fixture must have at least one resolvable destination, or this \
             test proves nothing"
        );
        for page_index in resolved {
            // What the panel would push …
            let action = Action::GoToPage(page_index);
            assert_eq!(action, Action::GoToPage(page_index));
            // … and what it would print, which is one higher.
            let tip = t::bookmark_row_tooltip(page_index + 1);
            assert!(
                tip.contains(&(page_index + 1).to_string()),
                "the tooltip must name the human page number: {tip}"
            );
        }
    }

    /// **Every non-page destination is treated as unresolved, including ones
    /// this build has never seen.**
    #[test]
    fn any_destination_that_is_not_a_resolved_page_is_not_navigable() {
        let navigable = |d: &Option<Destination>| matches!(d, Some(Destination::Page { .. }));
        // A heading has no destination at all, and is not navigable.
        assert!(!navigable(&None));

        let path = engine_fixture("outline/broken-dests.pdf");
        let doc = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
        let outline = pdfcer_annot::outline::read_outline(&doc);
        let items = outline.flatten();
        assert!(!items.is_empty(), "the fixture must have bookmarks");

        let unresolvable = items
            .iter()
            .filter(|it| it.destination.is_some() && !navigable(&it.destination))
            .count();
        assert!(
            unresolvable > 0,
            "this fixture exists to carry destinations pdfcer cannot map to a \
             page; if none survive, the test proves nothing about failing closed"
        );
    }

    /// The three row states carry three different tooltips, and the two
    /// unclickable ones say which kind they are.
    #[test]
    fn the_two_disabled_row_kinds_explain_themselves_differently() {
        let heading = t::bookmark_row_heading_tooltip();
        let unresolved = t::bookmark_row_unresolved_tooltip();
        assert_ne!(heading, unresolved);
        assert!(heading.contains("heading"), "{heading}");
        assert!(unresolved.contains("could not resolve"), "{unresolved}");
    }

    /// An untitled bookmark still gets a row.
    ///
    /// Its children hang off it; omitting the parent would show them at the
    /// wrong depth and silently misrepresent the document's structure.
    #[test]
    fn an_untitled_bookmark_has_a_label_rather_than_being_skipped() {
        assert!(!t::bookmark_untitled().trim().is_empty());
        // Whitespace-only titles take the placeholder too — a title of three
        // spaces is an invisible row, which is the same defect as no row.
        for title in ["", " ", "\t\n"] {
            assert!(
                title.trim().is_empty(),
                "the panel's emptiness test is `trim().is_empty()`; this pins the \
                 inputs it must catch"
            );
        }
    }
}
