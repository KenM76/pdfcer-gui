//! The Pages panel's grid: rows of tiles, each drawn and read for clicks and drags.

use egui_shell::HandlerToken;

use super::drag::{self, DropTarget};
use super::thumbnails::TileState;
use super::{
    CAPTION_HEIGHT_PTS, CURRENT_RING_PTS, MIN_TILE_WIDTH_PTS, PAGES_ROW, PagesUi,
    SELECTION_MAT_PTS, TILE_REGION_PREFIX, columns_at, tile_height_for, tile_width_for,
};
use crate::app::state::OpenDoc;
use crate::shell::menus::MenuHost;
use crate::text::pages as t;

/// What every tile in one layout pass is drawn against.
pub(super) struct GridCtx<'a, 'm> {
    pub(super) doc: &'a OpenDoc,
    pub(super) current: usize,
    pub(super) host: Option<&'a MenuHost<'m>>,
    pub(super) here: &'a crate::pagedrag::ActiveDocument,
}

/// What one layout pass collects: the tiles drawn, navigation, menu tokens, the drop.
#[derive(Default)]
pub(super) struct GridOut {
    pub(super) visible: Vec<usize>,
    pub(super) go: Option<usize>,
    pub(super) tokens: Vec<HandlerToken>,
    pub(super) drop: Option<DropTarget>,
}

/// Lay the grid out row by row, drawing only the rows that are on screen.
pub(super) fn grid_rows(
    ui: &mut egui::Ui,
    g: &GridCtx<'_, '_>,
    pages: &mut PagesUi,
    out: &mut GridOut,
) {
    let spacing = ui.spacing().item_spacing.x;
    let full_width = ui.available_width();
    let columns = columns_at(
        full_width,
        spacing,
        MIN_TILE_WIDTH_PTS * pages.zoom.factor(),
    );
    let tile_width = tile_width_for(full_width, spacing, columns);
    pages.cache.set_tile_width(tile_width);

    let mut first = 0usize;
    while first < g.doc.pages.len() {
        let last = (first + columns).min(g.doc.pages.len());
        let row = first..last;

        // The row's height is the tallest sheet in it, so a landscape A1
        // beside a portrait A4 sit on one baseline instead of stepping.
        let thumb_height = row
            .clone()
            .filter_map(|i| g.doc.pages.get(i))
            .map(|p| tile_height_for(p, tile_width))
            .fold(1.0f32, f32::max);
        let row_height = thumb_height + CAPTION_HEIGHT_PTS;

        let (row_rect, _) =
            ui.allocate_exact_size(egui::vec2(full_width, row_height), egui::Sense::hover());
        if ui.is_rect_visible(row_rect) {
            for (column, page_index) in row.clone().enumerate() {
                let Some(page) = g.doc.pages.get(page_index) else {
                    continue;
                };
                out.visible.push(page_index);
                let height = tile_height_for(page, tile_width);
                let origin = egui::pos2(
                    row_rect.left() + column as f32 * (tile_width + spacing),
                    // Bottom-aligned within the row, so the captions line up
                    // and the sheets stand on a common baseline.
                    row_rect.top() + (thumb_height - height),
                );
                let rect = egui::Rect::from_min_size(origin, egui::vec2(tile_width, height));
                tile(ui, g, pages, out, page_index, rect);
            }
        }
        first = last;
    }
}

/// Draw one tile and read whatever the operator did to it.
fn tile(
    ui: &mut egui::Ui,
    g: &GridCtx<'_, '_>,
    pages: &mut PagesUi,
    out: &mut GridOut,
    page_index: usize,
    rect: egui::Rect,
) {
    let id = ui.id().with(("pages-tile", page_index));
    // `click_and_drag`, not `click`. A click-only tile senses nothing of the
    // gesture every operator tries first, and reordering is then two ribbon
    // buttons that move one place at a time.
    let response = ui.interact(rect, id, egui::Sense::click_and_drag());
    paint_sheet(ui, pages, page_index, rect);

    // Every visible tile publishes its rectangle, so a driven check can aim
    // at a page rather than at a guess. Without it only the container regions
    // (`panel-pages`, `panel-pages-grid`) and the one current tile are
    // addressable, and a drag needs two arbitrary tiles — one to lift and one
    // to land beside.
    //
    // `ui_rect_visible` rather than `ui_rect`: this is inside a `ScrollArea`,
    // and a tile scrolled out of view must not keep publishing a rectangle a
    // check would then click on. `diag.rs`'s own header records the
    // false-failure that rule exists for.
    crate::diag::ui_rect_visible(
        // ui-text-exempt: trace region name, never displayed
        &format!("{TILE_REGION_PREFIX}{page_index}"),
        rect,
        ui.clip_rect(),
    );

    paint_marks(ui, g.doc, page_index, g.current, rect);

    let (width_pts, height_pts) = g
        .doc
        .pages
        .get(page_index)
        .map_or((0.0, 0.0), crate::viewer::page_extent_pts);
    let response = response.on_hover_text(t::page_tile_tooltip(
        page_index,
        f64::from(width_pts),
        f64::from(height_pts),
    ));

    // `drag_started_by(Primary)`, not `drag_started()`. egui's plain predicate
    // is true for the middle button as well, and a right-press that wandered a
    // few pixels before releasing would start a reorder the operator meant as
    // a context menu — the gesture they use to reach the very commands this
    // one replaces.
    if response.drag_started_by(egui::PointerButton::Primary) {
        drag::begin(ui, pages, page_index, g.current, g.doc.pages.len(), g.here);
    }

    if let Some(target) = drag::resolve(ui, rect, page_index, g.here) {
        out.drop = Some(target);
    }

    read_clicks(ui, pages, &response, page_index, &mut out.go);
    if let Some(host) = g.host {
        out.tokens.extend(host.attach(&response, PAGES_ROW));
    }
}

/// Paint the selection mat, the paper, and the picture or the words standing in for it.
fn paint_sheet(ui: &egui::Ui, pages: &PagesUi, page_index: usize, rect: egui::Rect) {
    let visuals = ui.visuals().clone();
    let painter = ui.painter();
    // The selection mat, painted first so everything else sits on top of it.
    if pages.selection.contains(page_index) {
        painter.rect_filled(
            rect.expand(SELECTION_MAT_PTS),
            2.0,
            // The content-area selection wash by its role name, never
            // `visuals.selection.bg_fill`. That is `egui`'s selected-WIDGET
            // fill, this theme points it at the accent plate, and painting a
            // thumbnail mat with it would flood the tile. A thumbnail is
            // document content, so it takes the content channel.
            egui_shell::theme::Theme::canvas_selection_fill(ui.ctx()),
        );
    }
    // The sheet itself: paper, then a hairline, then either the picture or
    // the words that say why there is not one.
    painter.rect_filled(rect, 2.0, visuals.extreme_bg_color);
    painter.rect_stroke(
        rect,
        2.0,
        visuals.widgets.noninteractive.bg_stroke,
        egui::StrokeKind::Inside,
    );

    match pages.cache.state(page_index) {
        TileState::Ready | TileState::Stale => {
            if let Some(texture) = pages.cache.texture(page_index) {
                egui::Image::from_texture(texture)
                    .fit_to_exact_size(rect.size())
                    .paint_at(ui, rect);
            }
        }
        state => {
            // Words, never a blank rectangle. See this module's header and
            // `crate::text::pages`': paper-coloured emptiness is a picture of
            // an empty page, and an empty page is a thing a PDF can contain.
            let words = match state {
                // ui-text-exempt: a panic message for an arm the match above
                // already took; never rendered.
                TileState::Ready | TileState::Stale => unreachable!("handled above"),
                TileState::NotDrawnYet => t::thumbnail_not_drawn_yet(),
                TileState::PreviewsOff => t::thumbnail_previews_off(),
                TileState::Abandoned => t::thumbnail_abandoned(),
                TileState::Failed => t::thumbnail_failed(),
            };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                words,
                egui::TextStyle::Small.resolve(ui.style()),
                visuals.weak_text_color(),
            );
        }
    }
}

/// Paint the current page's ring and the page-number caption.
fn paint_marks(ui: &egui::Ui, doc: &OpenDoc, page_index: usize, current: usize, rect: egui::Rect) {
    let visuals = ui.visuals().clone();
    // The current page's ring, outside the sheet so it cannot hide a hairline
    // of the picture. "Which page am I on" must be answerable at a glance,
    // and it must be answerable on an undrawn tile too — which is why it is
    // drawn after the words rather than only over a picture.
    if page_index == current {
        ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(
                CURRENT_RING_PTS,
                egui_shell::theme::Theme::canvas_selection_fill(ui.ctx()),
            ),
            egui::StrokeKind::Outside,
        );
        crate::diag::ui_rect("panel-pages-current-tile", rect);
    }

    // The caption. Always drawn, for every state — the number and the sheet's
    // shape both come from the page tree rather than from rendering, so a
    // tile is never a row that says nothing.
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() + 2.0),
        egui::Align2::CENTER_TOP,
        t::page_caption(page_index, doc.page_label(page_index).as_deref()),
        egui::TextStyle::Small.resolve(ui.style()),
        if page_index == current {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        },
    );
}

/// Apply a click or a right-click on a tile to the selection.
fn read_clicks(
    ui: &egui::Ui,
    pages: &mut PagesUi,
    response: &egui::Response,
    page_index: usize,
    go: &mut Option<usize>,
) {
    if response.clicked() {
        let modifiers = ui.input(|i| i.modifiers);
        // `command` rather than `ctrl`: it is Ctrl everywhere and Cmd on
        // macOS, which is what an operator's hand expects on the machine
        // they are using.
        let outcome = pages
            .selection
            .click(page_index, modifiers.command, modifiers.shift);
        if outcome.navigate {
            *go = Some(page_index);
        }
        crate::diag::trace(|| {
            format!(
                "pages-tile-click page={} ctrl={} shift={} navigate={} selected={}",
                page_index + 1,
                u8::from(modifiers.command),
                u8::from(modifiers.shift),
                u8::from(outcome.navigate),
                pages.selection.len(),
            )
        });
    }
    // The operand rule, before the attach: a menu's verbs must apply to the
    // tile the operator pointed at. See `select::PageSelection::right_click`.
    if response.secondary_clicked() && pages.selection.right_click(page_index) {
        crate::diag::trace(|| {
            format!(
                "pages-tile-right-click page={} selected={}",
                page_index + 1,
                pages.selection.len(),
            )
        });
    }
}
