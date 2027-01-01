//! **Drawing one side** — its frame, side splitter, columns and column/stack splitters.

use egui::{Rect, Vec2};

use super::ctx::{Ctx, Intent};
use super::splitter::{self, Axis};
use super::{
    ColumnAddr, Dock, DockFrameReport, DockLayout, DockSide, PanelId, StackAddr, banner, collapse,
    overflow_probe, plan, preview, rail, report,
};

impl Dock<'_> {
    /// Draw one side.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_side(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &mut Ctx<'_>,
        layout: &DockLayout,
        side: DockSide,
        width: f32,
        rail_peek: &mut crate::peek::Peek,
        report: &mut DockFrameReport,
        body: &mut impl FnMut(&PanelId, &mut egui::Ui),
    ) {
        let panel = match side {
            DockSide::Left => egui::Panel::left(egui::Id::new(("egui-shell-dock", side.key()))),
            DockSide::Right => egui::Panel::right(egui::Id::new(("egui-shell-dock", side.key()))),
        };

        // The parent's `available_rect_before_wrap` is CONSTANT on frames
        // where `.frame` below moves 0.3–0.4 pt, so the movement comes from
        // inside egui's `Panel::show` and not from the space this call is
        // handed.
        let shown = panel
            // `exact_size`, and only `exact_size`. See the module
            // header's R128 section: this is the one API that makes the
            // dock's outer width content-independent, and therefore the
            // one that keeps a fit-to-viewport zoom next door from
            // oscillating. `resizable` is off because the dock supplies
            // its own splitter, whose drag writes to the layout the
            // application saves — `egui`'s own resize handle would store
            // the width in `egui`'s memory, where nothing can persist it.
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(ctx.theme.palette.panel))
            .show(ui, |ui| {
                // Any `ScrollArea` a panel body creates inherits this.
                //
                // `D:/dev/rag/egui/scrollstyle_solid_draws_the_handle_in_bg_fill_which_is_invisible_on_a_light_panel.md`:
                // the default is `floating()` — a 2 pt sliver with
                // `dormant_handle_opacity: 0.0`, i.e. fully transparent
                // until hovered — and `solid()` alone still draws the
                // handle from `widgets.inactive.bg_fill`, which on a
                // light panel is near-white on near-white. Both halves
                // are fixed here, once, for every panel body, rather
                // than being rediscovered per panel.
                let mut scroll = egui::style::ScrollStyle::solid();
                scroll.foreground_color = true;
                scroll.bar_width = 10.0;
                // No edge fade: it would tint a picture in the panel.
                scroll.fade.strength = 0.0;
                ui.style_mut().spacing.scroll = scroll;

                let area = ui.max_rect();
                ctx.reporter.report(ui, area, || report::side(side));
                // The banner is reserved off the TOP before the columns are
                // resolved, so a side with one takes its height from the
                // stacks once rather than painting over them. See
                // [`banner`]'s header for why it is chrome and not a stack.
                let area = banner::draw(ui, ctx, side, area, self.banner.as_mut());
                // Reserved off the OUTER edge, for the banner's reason.
                let area = rail::draw(ui, ctx, side, area, self.rail.as_mut(), rail_peek);
                ctx.chevron = Some(collapse::chevron_rect(side, area));
                self.draw_side_contents(ui, ctx, layout, side, area, report, body);
                ctx.chevron = None;
                // The collapse chevron, drawn LAST and OVER the columns.
                //
                // Over rather than inside, because inserting it into the column
                // layout would take height from a panel body on every frame —
                // and it is dock chrome, not a panel's content.
                collapse::draw_collapse(ctx, ui, side, area);
                // The union of everything drawn in the body — what egui's
                // frame takes back as the panel's rect.
                ctx.reporter.report(ui, ui.min_rect(), || {
                    format!("{}.body_min", report::side(side))
                });
            });
        // The rect egui ALLOCATED for this side, and — on a frame where it
        // crosses the window's edge — the widgets that pushed it there. See
        // [`overflow_probe`] for the mechanism and the retirement plan.
        overflow_probe::publish(ui, ctx, side, shown.response.rect);
    }

    /// Lay out the side splitter and the columns within a side's rect.
    #[allow(clippy::too_many_arguments)]
    fn draw_side_contents(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &mut Ctx<'_>,
        layout: &DockLayout,
        side: DockSide,
        area: Rect,
        report: &mut DockFrameReport,
        body: &mut impl FnMut(&PanelId, &mut egui::Ui),
    ) {
        let columns_rect = side_splitter(ui, ctx, side, area);

        ctx.geometry.push_side(side, columns_rect);

        let side_layout = layout.side(side);
        let shares: Vec<f32> = side_layout.columns.iter().map(|c| c.share).collect();
        // The same walk a drop preview replays. See [`preview`].
        let rects = preview::columns_across(columns_rect, &shares);

        for (i, rect) in rects.iter().copied().enumerate() {
            ctx.reporter.report(ui, rect, || report::column(side, i));
            ctx.geometry.push_column(ColumnAddr::new(side, i), rect);
            self.draw_column(ui, ctx, layout, side, i, rect, report, body);
            if i + 1 < rects.len() {
                column_splitter(ui, ctx, side, i, rect, columns_rect);
            }
        }
    }

    /// Lay out the stacks within one column's rect.
    #[allow(clippy::too_many_arguments)]
    fn draw_column(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &mut Ctx<'_>,
        layout: &DockLayout,
        side: DockSide,
        column: usize,
        rect: Rect,
        report: &mut DockFrameReport,
        body: &mut impl FnMut(&PanelId, &mut egui::Ui),
    ) {
        let stacks = &layout.side(side).columns[column].stacks;
        let shares: Vec<f32> = stacks.iter().map(|s| s.share).collect();
        // The same walk a drop preview replays. See [`preview`].
        let rects = preview::stacks_down(rect, &shares);

        for (i, stack_rect) in rects.iter().copied().enumerate() {
            ctx.reporter
                .report(ui, stack_rect, || report::stack(side, column, i));
            ctx.geometry
                .push_stack(StackAddr::new(side, column, i), stack_rect);
            self.draw_stack(
                ui, ctx, side, column, i, &stacks[i], stack_rect, report, body,
            );

            if i + 1 < rects.len() {
                let split = Rect::from_min_size(
                    egui::pos2(rect.left(), stack_rect.bottom()),
                    Vec2::new(rect.width(), plan::SPLITTER_THICKNESS),
                );
                let outcome = splitter::splitter(
                    ui,
                    ctx.id("row-split", side, column, i),
                    split,
                    Axis::Vertical,
                    &ctx.theme,
                );
                ctx.reporter
                    .report(ui, split, || report::stack_splitter(side, column, i));
                if outcome.equalize {
                    ctx.intents.push(Intent::EqualizeStacks {
                        side,
                        column,
                        boundary: i,
                    });
                } else if outcome.changed() {
                    ctx.intents.push(Intent::DragStacks {
                        side,
                        column,
                        boundary: i,
                        delta: outcome.delta,
                    });
                }
            }
        }
    }
}

/// Draw the side's own width handle and return the rect left for the columns.
fn side_splitter(ui: &mut egui::Ui, ctx: &mut Ctx<'_>, side: DockSide, area: Rect) -> Rect {
    // The side's own width handle sits on the INNER edge — the one
    // facing the application's content — because that is the edge the
    // operator is dragging *against*. A handle on the window edge
    // would sit under the OS resize border, which is failure mode #1
    // (*never nest a drag handle under OS chrome that looks the
    // same*) reproduced exactly.
    let t = plan::SPLITTER_THICKNESS;
    let (columns_rect, handle_rect) = match side {
        DockSide::Left => (
            Rect::from_min_max(area.min, egui::pos2(area.right() - t, area.bottom())),
            Rect::from_min_max(egui::pos2(area.right() - t, area.top()), area.max),
        ),
        DockSide::Right => (
            Rect::from_min_max(egui::pos2(area.left() + t, area.top()), area.max),
            Rect::from_min_max(area.min, egui::pos2(area.left() + t, area.bottom())),
        ),
    };

    let outcome = splitter::splitter(
        ui,
        ctx.id("side-split", side, 0, 0),
        handle_rect,
        Axis::Horizontal,
        &ctx.theme,
    );
    ctx.reporter
        .report(ui, handle_rect, || report::side_splitter(side));
    if outcome.changed() {
        // Dragging the right dock's handle rightwards makes it
        // NARROWER. Getting this sign wrong produces a dock that runs
        // away from the pointer, which is the kind of defect that is
        // obvious in one second of use and invisible to every
        // headless test — hence the sign lives here, once, beside its
        // reason.
        let delta = match side {
            DockSide::Left => outcome.delta,
            DockSide::Right => -outcome.delta,
        };
        ctx.intents.push(Intent::DragSide { side, delta });
    }
    columns_rect
}

/// Draw the splitter after column `i` and record its drag or equalize intent.
fn column_splitter(
    ui: &mut egui::Ui,
    ctx: &mut Ctx<'_>,
    side: DockSide,
    i: usize,
    rect: Rect,
    columns_rect: Rect,
) {
    let split = Rect::from_min_size(
        egui::pos2(rect.right(), columns_rect.top()),
        Vec2::new(plan::SPLITTER_THICKNESS, columns_rect.height()),
    );
    let outcome = splitter::splitter(
        ui,
        ctx.id("col-split", side, i, 0),
        split,
        Axis::Horizontal,
        &ctx.theme,
    );
    ctx.reporter
        .report(ui, split, || report::column_splitter(side, i));
    // A double-click and a drag are different gestures, so
    // they are different intents — never both in one frame.
    if outcome.equalize {
        ctx.intents
            .push(Intent::EqualizeColumns { side, boundary: i });
    } else if outcome.changed() {
        ctx.intents.push(Intent::DragColumns {
            side,
            boundary: i,
            delta: outcome.delta,
        });
    }
}
