//! # `panels::pages` — the document's pages, as pictures
//!
//! The thumbnail grid — `FEATURES.md`'s Phase 3 row, and one of the surfaces
//! `MODES_AND_PANELS.md` Part 1's table gives **all three** modes.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/panels/pages/mod.md`.

/// **A drawing dropped on the thumbnails becomes pages in this one** —
/// `OPERATOR_REQUESTS.md` O67. The panel's half of `app::filedrag`'s claim
/// protocol; every refusal in it is a fall-through to the ordinary meaning of
/// a drop rather than a message.
mod drag;
pub mod import;
pub use pdfcer_gui_base::pageops as ops;
pub mod previews;
pub use pdfcer_gui_base::pageselection as select;
#[cfg(test)]
mod select_tests;
pub mod thumbnails;
mod tile;
pub mod zoom;

use egui_shell::HandlerToken;

use crate::app::actions::Action;
use crate::app::state::OpenDoc;
use crate::panels::PanelsState;
use crate::shell::menus::MenuHost;
use crate::text::pages as t;
use drag::DropTarget;
use tile::{GridCtx, GridOut};

/// Right-click on a page tile in the Pages panel.
pub const PAGES_ROW: &str = "pages.row"; // ui-text-exempt: a menu context id, never displayed

/// The narrowest a tile may be drawn before the grid drops to one column.
const MIN_TILE_WIDTH_PTS: f32 = 112.0;

/// The height reserved under each tile for its page number.
const CAPTION_HEIGHT_PTS: f32 = 16.0;

/// How thick the ring around the current page is drawn.
const CURRENT_RING_PTS: f32 = 2.0;

/// How much coloured mat a selected tile gets on each side.
const SELECTION_MAT_PTS: f32 = 3.0;

/// Draw the Pages panel.
#[must_use]
pub fn body(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    state: &mut PanelsState,
    host: Option<&MenuHost<'_>>,
    actions: &mut Vec<Action>,
) -> Vec<HandlerToken> {
    let pixels_per_point = ui.ctx().pixels_per_point();
    let page_count = doc.pages.len();
    let current = doc.view.page_index;
    // **Which document this panel is drawing**, as a tab position and a label.
    //
    // A panel is handed a `&OpenDoc` and no idea which tab it belongs to, so
    // the answer comes from the context — see `crate::pagedrag::ActiveDocument`
    // for why that is published rather than threaded, and for the
    // `Theme::of` precedent it follows.
    //
    // `unwrap_or_default()` is slot 0 with no label, which is what a unit test
    // that calls this body directly gets. It is never what a running
    // application gets: the frame publishes it before any surface draws.
    let here = crate::pagedrag::active(ui.ctx()).unwrap_or_default();
    let pages = state.pages_mut();

    if !header(ui, doc, pages, pixels_per_point, actions) {
        return Vec::new();
    }

    let ctx = GridCtx {
        doc,
        current,
        host,
        here: &here,
    };
    let mut out = GridOut::default();
    // Where a drag in flight would land, resolved during the layout pass
    // because that is the only place a tile's rectangle exists. `None` when no
    // drag is in flight, or when the pointer is over no tile at all.
    let grid = egui::ScrollArea::vertical()
        .id_salt("pages-grid")
        .show(ui, |ui| {
            tile::grid_rows(ui, &ctx, pages, &mut out);
            // Painted INSIDE the scroll area and AFTER the rows, which is what
            // puts it on top of the tiles rather than under them — egui paints
            // in call order. Outside the closure the caret would be in the
            // parent's coordinate space and would not scroll with the grid it
            // is pointing into.
            drag::paint_caret(ui, out.drop.as_ref());
        });
    pages.zoom.wheel(ui, grid.inner_rect);
    let GridOut {
        visible,
        go,
        tokens,
        drop,
    } = out;

    finish_drag(ui, doc, pages, drop.as_ref(), &here, actions);

    // The two named regions a pixel check aims at. The panel's own rect comes
    // from the `Ui` rather than from a response, because the body is a column
    // of widgets and not a single one.
    crate::diag::ui_rect("panel-pages", ui.min_rect());
    crate::diag::ui_rect("panel-pages-grid", grid.inner_rect);

    drive_previews(ui, doc, pages, &visible, current);
    trace_panel(pages, page_count, current, &visible);

    if let Some(page) = go {
        actions.push(Action::GoToPage(page));
    }
    tokens
}

/// Sync the cache and selection and draw the header rows; `false` when there are no pages.
fn header(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    pages: &mut PagesUi,
    pixels_per_point: f32,
    actions: &mut Vec<Action>,
) -> bool {
    let page_count = doc.pages.len();
    // Everything that must be true before a tile is drawn, in one place:
    // the cache describes this revision at this density, and no picked page
    // names a sheet that has stopped existing.
    pages.cache.sync(&doc.page_epochs, pixels_per_point);
    pages.selection.retain_below(page_count);

    ui.label(t::pages_count(page_count));
    if page_count == 0 {
        // Reachable: a damaged `/Pages` node can flatten to nothing while the
        // file still opens. An empty grid would read as a panel that failed.
        ui.label(t::pages_none());
        return false;
    }
    if !pages.selection.is_empty() {
        ui.label(t::pages_selected(pages.selection.len()));
    }
    // **THE DRAG CAPTION IS NOT DRAWN HERE, AND THAT IS A MEASURED
    // CONSTRAINT RATHER THAN A PREFERENCE.**
    //
    // A label above the grid saying where the drop would land is the obvious
    // place to put it: the words belong beside the caret they describe.
    //
    // It **moves the grid under the pointer while the drag is in flight.**
    // Measured by `pages_drag_shows_where_it_lands`, from the trace:
    //
    // ```text
    // before the drag   panel-pages-tile.1 rect=[[132 251.1] - [260 333.9]]
    // mid-drag          panel-pages-tile.1 rect=[[132 300.1] - [260 382.9]]   +49
    // mid-drag          panel-pages-tile.1 rect=[[132 285.1] - [260 367.9]]   +34
    // after the release panel-pages-tile.1 rect=[[132 251.1] - [260 333.9]]
    // ```
    //
    // Forty-nine points, then thirty-four, then back — because the caption is a
    // wrapping label in a 260 pt panel and **its own height depends on its own
    // wording**, which changes as the pointer moves between gaps and as Shift
    // goes down. So the sheet the operator is aiming at slides out from under
    // them, by a distance that is a function of the sentence describing what
    // they are aiming at.
    //
    // That is R128's feedback loop, and the rule it yields is more general than
    // R128's own wording: **a surface may not change size in response to a
    // gesture that is aimed at it.**
    //
    // The status bar carries the sentence instead. It has a fixed height by
    // construction (`app::status`'s `exact_size` plus its own `set_min_height`,
    // both for R128), it is on screen in every mode including Read, and it is
    // where rule 4 puts off-canvas disclosure anyway.

    // The previews row and its disclosure, in `previews.rs` — a
    // self-contained subject (one instruction from the operator, one number,
    // one sentence explaining a skipped tile) whose whole state lives on
    // `ThumbnailCache`. Nothing above or below it in this function reads what
    // it writes.
    previews::row(ui, pages, actions);
    pages.zoom.buttons(ui);
    ui.separator();
    true
}

/// Publish the drop landing, settle a page drag, and claim a file drop.
fn finish_drag(
    ui: &egui::Ui,
    doc: &OpenDoc,
    pages: &mut PagesUi,
    drop: Option<&DropTarget>,
    here: &crate::pagedrag::ActiveDocument,
    actions: &mut Vec<Action>,
) {
    let page_count = doc.pages.len();
    // The release is read from RAW POINTER INPUT, not from the tile's own
    // `Response`.
    //
    // The same discipline `canvas::guides::release` uses, and for the same
    // reason: a drag that began on a tile may end anywhere — over the header,
    // outside the panel, past the end of the last row — and a `Response` only
    // knows about releases inside the widget that produced it. Reading the
    // input means a drag always ends, which is the property that stops a
    // half-finished drag surviving into the next frame as a caret nobody can
    // get rid of.
    //
    // It runs AFTER the grid because `drop` is what the grid resolved.
    // Recorded BEFORE the settle, which consumes the drag: the header reads it
    // on the next frame, and a drag that has just ended must leave nothing for
    // it to read.
    // Publish where the drop would go, for the caption on the NEXT frame —
    // `DropLanding`'s own docs carry the one-frame argument, which is
    // `PagesUi::drag_landing`'s verbatim and unchanged by the move into
    // memory: a gap has no position until the rows have been placed, and the
    // rows are placed below the header.
    //
    // Written only when this panel actually resolved one. Not clearing it
    // otherwise is deliberate and is the whole reason the slot is rotated once
    // per frame instead: a panel can say *"the pointer is not over one of my
    // tiles"*, and cannot say whether it is over the page view instead. See
    // `crate::pagedrag::landing_shown_key`.
    if let Some(d) = drop {
        crate::pagedrag::set_landing(
            ui.ctx(),
            crate::pagedrag::DropLanding {
                target_slot: here.slot,
                gap: d.gap,
                page_count,
                lands: d.lands,
            },
        );
    }
    drag::settle_drag(ui, doc, pages, drop, here, actions);

    // **A file dropped on this panel imports its pages** —
    // `OPERATOR_REQUESTS.md` O67. Immediately after the page drag settles,
    // because the two are the same gesture with different operands and a
    // reader comparing them should find them together.
    //
    // The gap comes from whatever the grid resolved this frame, which for a
    // file drag was resolved from `app::filedrag`'s pointer rather than the
    // toolkit's — see `tile`. `None` means the pointer was on the panel but
    // over no tile, and `import::claim` reads that as the end of the document.
    import::claim(
        ui.ctx(),
        ui.min_rect(),
        drop.map(|d| d.gap),
        page_count,
        actions,
    );
}

/// Drive the background preview renders for the tiles on screen.
fn drive_previews(
    ui: &egui::Ui,
    doc: &OpenDoc,
    pages: &mut PagesUi,
    visible: &[usize],
    current: usize,
) {
    // Previews render on the worker's background slot, one page at a time,
    // nearest the current page first, and never hold this frame. A new one is
    // not started until `SETTLE_AFTER_EDIT` after an edit, because an edit is
    // usually followed by another and the work would be thrown away; the old
    // picture stays on its tile meanwhile.
    let settling = doc
        .last_edit_at
        .is_some_and(|at| at.elapsed() < SETTLE_AFTER_EDIT);
    if settling {
        crate::diag::trace_changed(DEFER_SLOT, || {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "pages-thumbnail-deferred settling=1".to_owned()
        });
        ui.ctx().request_repaint_after(SETTLE_AFTER_EDIT);
    }
    if let Some((page_index, elapsed)) =
        pages
            .cache
            .drive(ui.ctx(), doc, visible, current, !settling)
    {
        crate::diag::trace(|| {
            format!(
                "pages-thumbnail page={} ms={} state={:?} grade={} cached={}",
                page_index + 1,
                elapsed.as_millis(),
                pages.cache.state(page_index),
                match pages.cache.grade(page_index) {
                    Some(thumbnails::Grade::Fine(w)) => format!("fine:{w}"),
                    Some(thumbnails::Grade::Draft) => "draft".to_owned(),
                    None => "none".to_owned(),
                },
                pages.cache.ready_count(),
            )
        });
        ui.ctx().request_repaint();
    }
}

/// Trace the panel summary and the visible tiles' census, each once per change.
fn trace_panel(pages: &PagesUi, page_count: usize, current: usize, visible: &[usize]) {
    crate::diag::trace_changed(PANEL_SLOT, || {
        format!(
            "pages-panel pages={page_count} current={} selected={} visible={} \
             drawn={} previews={} budget_ms={}",
            current + 1,
            pages.selection.len(),
            visible.len(),
            pages.cache.ready_count(),
            u8::from(pages.cache.previews_on()),
            // `0` for *no limit*, which is the operator's own notation and
            // the one the preferences file uses — so a harness reading this
            // field and a reader opening the file meet the same number
            // (`OPERATOR_REQUESTS.md` O187).
            thumbnails::millis_from_budget(pages.cache.budget()),
        )
    });

    let census = pages.cache.census(visible);
    crate::diag::trace_changed(TILES_SLOT, || {
        format!(
            "pages-tiles visible={} ready={} fine={} stale={} pending={} blank={}",
            visible.len(),
            census.ready,
            census.fine,
            census.stale,
            census.pending,
            census.blank,
        )
    });
}

/// Trace slot for the panel's once-per-change summary.
const PANEL_SLOT: &str = "pages-panel"; // ui-text-exempt: trace slot name, never displayed

/// Trace slot for the visible tiles' census, [`thumbnails::Census`].
const TILES_SLOT: &str = "pages-tiles"; // ui-text-exempt: trace slot name, never displayed

/// Trace slot for the deferral line — `OPERATOR_REQUESTS.md` O74.
const DEFER_SLOT: &str = "pages-thumbnail-deferred"; // ui-text-exempt: trace slot name, never displayed

/// **How long after an edit the page rail stays out of the way** — O74.
const SETTLE_AFTER_EDIT: std::time::Duration = std::time::Duration::from_millis(250);

/// The prefix of the per-tile region names; the 0-based page index is appended.
///
/// Indexed by **page index**, not by position in the visible set, so a check
/// that scrolls or reorders keeps naming the same sheet.
const TILE_REGION_PREFIX: &str = "panel-pages-tile."; // ui-text-exempt: trace region name, never displayed

/// How many columns of the default narrowest tile fit in `available` points.
#[must_use]
pub fn columns_for(available: f32, spacing: f32) -> usize {
    columns_at(available, spacing, MIN_TILE_WIDTH_PTS)
}

/// How many columns at least `min_tile` points wide fit in `available`.
#[must_use]
pub fn columns_at(available: f32, spacing: f32, min_tile: f32) -> usize {
    if !available.is_finite() || available <= 0.0 {
        return 1;
    }
    let per_column = min_tile + spacing;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is clamped to at least 1.0 and bounded above by a \
                  window width in points, so it cannot exceed a few hundred" // ui-text-exempt: clippy lint justification, never displayed
    )]
    let columns = (((available + spacing) / per_column).floor() as usize).max(1);
    columns
}

/// How wide each tile is, once `columns` of them and their gaps share
/// `available`.
#[must_use]
pub fn tile_width_for(available: f32, spacing: f32, columns: usize) -> f32 {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a column count is at most a few hundred and is exact in f32" // ui-text-exempt: clippy lint justification, never displayed
    )]
    let n = columns as f32;
    let gaps = spacing * (n - 1.0);
    // A floor of one point rather than zero: a zero-width rect makes egui lay
    // nothing out and the panel goes blank, which reads as a crash.
    ((available - gaps) / n).max(1.0)
}

/// How tall a tile is, from its page's own aspect ratio.
#[must_use]
pub fn tile_height_for(page: &pdfcer_core::page_tree::Page, tile_width: f32) -> f32 {
    let (width, height) = crate::viewer::page_extent_pts(page);
    if width > 0.0 && height > 0.0 {
        (tile_width * height / width).max(1.0)
    } else {
        // A degenerate `/CropBox`. Square is a visibly odd shape rather than
        // a plausible-looking wrong one, which is the right failure for a
        // page whose geometry the file did not state.
        tile_width
    }
}

/// The page at the middle of what is on screen — the centre eviction
/// measures distance from.
#[must_use]
pub fn viewport_centre(visible: &[usize], current: usize) -> usize {
    if visible.is_empty() {
        return current;
    }
    visible[visible.len() / 2]
}

/// The Pages panel's own state, between frames.
#[derive(Default)]
pub struct PagesUi {
    /// Which pages the operator has picked.
    pub selection: select::PageSelection,
    /// The pictures, and the policy that fills them.
    pub cache: thumbnails::ThumbnailCache,
    /// How large the tiles are drawn.
    pub zoom: zoom::ThumbZoom,
}

impl std::fmt::Debug for PagesUi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PagesUi")
            .field("selection", &self.selection.len())
            .field("cache", &self.cache)
            .field("zoom", &self.zoom.factor())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dock's default navigator width fits **two** columns, which is the
    /// number `crate::app::modes::defaults::NAVIGATOR_WIDTH`'s own doc comment claims.
    #[test]
    fn the_default_navigator_width_fits_two_columns() {
        // The dock's 280 pt, less the panel's own margins and the scroll bar
        // this panel reserves 10 pt for.
        assert_eq!(columns_for(250.0, 8.0), 2);
        assert_eq!(columns_for(120.0, 8.0), 1, "a narrow dock is one column");
        assert!(
            columns_for(500.0, 8.0) >= 4,
            "a wide dock must use the width it was given"
        );
    }

    /// A larger thumbnail size gives fewer, wider columns; the largest fills a
    /// default dock with one.
    #[test]
    fn a_larger_size_gives_fewer_columns() {
        assert_eq!(columns_at(250.0, 8.0, MIN_TILE_WIDTH_PTS), 2);
        assert_eq!(columns_at(250.0, 8.0, MIN_TILE_WIDTH_PTS * 0.5), 4);
        assert_eq!(columns_at(250.0, 8.0, MIN_TILE_WIDTH_PTS * 4.0), 1);
    }

    /// A dock dragged to nothing still asks for one column.
    #[test]
    fn a_degenerate_width_still_produces_a_usable_grid() {
        for available in [0.0, -5.0, f32::NAN, 1.0] {
            let columns = columns_for(available, 8.0);
            assert!(columns >= 1, "{available} gave {columns} columns");
            let width = tile_width_for(available, 8.0, columns);
            assert!(width.is_finite() && width > 0.0, "{available} gave {width}");
        }
    }

    /// The columns and their gaps fill the width they were given, and never
    /// exceed it.
    #[test]
    fn the_columns_and_their_gaps_exactly_fill_the_width() {
        for available in [250.0f32, 300.0, 512.0, 1000.0] {
            let spacing = 8.0;
            let columns = columns_for(available, spacing);
            let width = tile_width_for(available, spacing, columns);
            #[allow(
                clippy::cast_precision_loss,
                reason = "a small column count is exact in f32" // ui-text-exempt: clippy lint justification, never displayed
            )]
            let used = width * columns as f32 + spacing * (columns as f32 - 1.0);
            assert!(
                (used - available).abs() < 0.01,
                "{columns} columns of {width} used {used} of {available}"
            );
        }
    }

    /// **A tile is the shape of its page before any picture exists.**
    #[test]
    fn a_tile_takes_its_shape_from_the_page_tree() {
        use crate::panels::objects::test_support::engine_fixture;
        let path = engine_fixture("pageops/four-pages.pdf");
        let doc = pdfcer_core::document::Document::load(&path).expect("the fixture loads");
        let pages = pdfcer_core::page_tree::pages(&doc).expect("a page tree");
        assert!(!pages.is_empty());
        for page in &pages {
            let (w, h) = crate::viewer::page_extent_pts(page);
            let height = tile_height_for(page, 120.0);
            assert!(height.is_finite() && height > 0.0);
            assert!(
                (height - 120.0 * h / w).abs() < 0.01,
                "a tile must be the page's own shape, not a fixed box"
            );
        }
    }

    /// The eviction centre is the middle of what is on screen, and falls back
    /// to the current page when nothing is.
    #[test]
    fn the_viewport_centre_is_the_middle_of_what_is_on_screen() {
        assert_eq!(viewport_centre(&[10, 11, 12, 13, 14], 0), 12);
        assert_eq!(
            viewport_centre(&[], 7),
            7,
            "a panel with no height must still name a centre"
        );
    }

    /// **The menu context this panel attaches is spelled once, and is
    /// now defined.**
    #[test]
    fn the_page_tile_menu_context_is_named_and_defined() {
        assert_eq!(PAGES_ROW, "pages.row");
        assert_eq!(
            PAGES_ROW,
            crate::shell::menus::PAGES_ROW,
            "the two spellings of this context id have drifted apart, which detaches every tile's menu with no error anywhere"
        );
        let menus = crate::shell::menus::built_in();
        assert!(
            menus.get(PAGES_ROW).is_some(),
            "`{PAGES_ROW}` is attached by every tile and defined by nothing, so the right-click opens nothing"
        );
        assert!(
            crate::shell::menus::CONTEXTS.contains(&PAGES_ROW),
            "the context list and the menu document disagree"
        );
    }

    /// **Every page verb this panel means to offer is a registered
    /// command.**
    #[test]
    fn every_page_verb_the_menu_would_offer_is_registered() {
        use egui_shell::CommandRegistry;
        let mut registry = CommandRegistry::new();
        crate::shell::commands::register(&mut registry);
        for id in [
            "pages.rotate_left",
            "pages.rotate_right",
            "pages.delete",
            "pages.extract",
            "pages.move_up",
            "pages.move_down",
        ] {
            assert!(
                registry.get(id).is_some(),
                "`{id}` is not registered, so a menu row for it would render \
                 nothing at all"
            );
        }
        // …and the two the menu deliberately leaves out are absent from that
        // list rather than forgotten: `pages.merge_into` and `pages.split` are
        // document-level verbs that act on the whole file rather than on the
        // sheets pointed at. Both stay on the ribbon's Pages tab.
        for id in ["pages.merge_into", "pages.split"] {
            assert!(
                registry.get(id).is_some(),
                "`{id}` is expected to exist on the ribbon even though the \
                 tile menu does not offer it"
            );
        }
    }

    /// **The measurement behind this panel's policy, on the real
    /// documents.**
    ///
    /// Ignored by default: it rasterizes whole pages and takes seconds, which
    /// is not a unit test's job. It is kept because the numbers in
    /// [`thumbnails`]' header are the entire argument for the design, and a
    /// claim about performance with no way to re-run it is a claim that
    /// quietly stops being true.
    ///
    /// ```text
    /// cargo test -p pdfcer-gui -- --ignored --nocapture thumbnail_cost
    /// ```
    #[test]
    #[ignore = "measurement: rasterizes real pages, takes seconds"]
    fn thumbnail_cost_on_the_benchmark_documents() {
        use std::path::PathBuf;
        use std::time::Instant;

        let candidates = [
            PathBuf::from(r"D:\Dev\temp\pdfcer\ncored-benchmark-cad-drawing.pdf"),
            PathBuf::from(r"D:\Dev\temp\pdfcer\SW41177.pdf"),
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/a1-titleblock.pdf"),
            crate::panels::objects::test_support::engine_fixture("pageops/four-pages.pdf"),
        ];

        for path in candidates {
            if !path.exists() {
                println!("skipped (absent): {}", path.display());
                continue;
            }
            let document = pdfcer_core::document::Document::load(&path).expect("loads");
            let pages = pdfcer_core::page_tree::pages(&document).expect("a page tree");
            let session = pdfcer_core::edit::EditSession::new(document);
            let view = session.view();
            let mut options = pdfcer_render::RenderOptions::default();
            options.annotations = true;

            for (index, page) in pages.iter().enumerate().take(4) {
                let scale = thumbnails::raster_scale_for(page, 2.0);
                let started = Instant::now();
                let outcome = pdfcer_render::render_page_with_view(&view, page, scale, &options);
                let ms = started.elapsed().as_millis();
                let size = outcome
                    .as_ref()
                    .map(|r| format!("{}x{}", r.pixmap.width(), r.pixmap.height()))
                    .unwrap_or_else(|e| e.to_string());
                println!(
                    "{}  page {} scale {scale:.3}  {ms} ms  {size}",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    index + 1,
                );
            }
        }
    }
}
