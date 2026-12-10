//! The "Grid" section.

use egui::Ui;
use pdfcer_align::{Fill, GridOptions, GridShape, GridSpacing};

use crate::controls::{Deck, Number};
use crate::icons::AlignIcon;
use crate::model::{GridForm, MAX_LENGTH, PanelAction, PanelForm};
use crate::{rules, text};

#[rustfmt::skip]
const CELL_IDS: [&str; 9] = [
    "grid.cell.0", "grid.cell.1", "grid.cell.2",
    "grid.cell.3", "grid.cell.4", "grid.cell.5",
    "grid.cell.6", "grid.cell.7", "grid.cell.8",
];
const ORDER_IDS: [&str; 3] = ["grid.order.placed", "grid.order.picked", "grid.order.stack"];

pub(crate) fn show(ui: &mut Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    let max = deck.view.selected.max(1);
    let rule = rules::two(deck.view, form);
    let grid = &mut form.grid;
    ui.horizontal_wrapped(|ui| {
        let columns = (text::COLUMNS, "");
        deck.choice(ui, "grid.columns", &mut grid.fix_columns, true, columns);
        let rows = (text::ROWS, "");
        deck.choice(ui, "grid.rows", &mut grid.fix_columns, false, rows);
    });
    deck.stepper(ui, "grid.count", &mut grid.count, max);
    deck.order(ui, ORDER_IDS, &mut grid.order);
    layout(ui, deck, grid);
    spacing(ui, deck, grid);
    let (order, options) = (grid.order, options(grid, max));
    deck.command(ui, AlignIcon::Grid, text::MAKE_GRID, rule, || {
        PanelAction::Grid { order, options }
    });
}

fn layout(ui: &mut Ui, deck: &mut Deck<'_>, grid: &mut GridForm) {
    ui.horizontal_wrapped(|ui| {
        ui.label(text::FILL);
        let rows = (text::FILL_ROWS, "");
        deck.choice(ui, "grid.fill.rows", &mut grid.fill, Fill::ByRow, rows);
        let columns = (text::FILL_COLUMNS, "");
        deck.choice(
            ui,
            "grid.fill.columns",
            &mut grid.fill,
            Fill::ByColumn,
            columns,
        );
    });
    ui.horizontal(|ui| {
        ui.label(text::PLACE_IN_CELL);
        let current = Some((grid.cell_x, grid.cell_y));
        if let Some((x, y)) = deck.nine_dots(ui, CELL_IDS, current) {
            (grid.cell_x, grid.cell_y) = (x, y);
        }
    });
    let widths = (text::SAME_WIDTHS, text::SAME_WIDTHS_TIP);
    deck.check(
        ui,
        "grid.same-widths",
        &mut grid.same_widths,
        widths,
        Ok(()),
    );
    let heights = (text::SAME_HEIGHTS, text::SAME_HEIGHTS_TIP);
    deck.check(
        ui,
        "grid.same-heights",
        &mut grid.same_heights,
        heights,
        Ok(()),
    );
}

fn spacing(ui: &mut Ui, deck: &mut Deck<'_>, grid: &mut GridForm) {
    ui.horizontal_wrapped(|ui| {
        let fit = (text::FIT, text::FIT_TIP);
        deck.choice(ui, "grid.fit", &mut grid.fit, true, fit);
        let gaps = (text::SET_GAPS, "");
        deck.choice(ui, "grid.set-gaps", &mut grid.fit, false, gaps);
    });
    if !grid.fit {
        let range = -MAX_LENGTH..=MAX_LENGTH;
        let across = Number::length(deck.view, "grid.gap-x", text::GAP_ACROSS, range.clone());
        let down = Number::length(deck.view, "grid.gap-y", text::GAP_DOWN, range);
        deck.number(ui, &across, &mut grid.gap_x);
        deck.number(ui, &down, &mut grid.gap_y);
    }
}

fn options(grid: &GridForm, max: usize) -> GridOptions {
    let count = grid.count.clamp(1, max);
    GridOptions {
        shape: if grid.fix_columns {
            GridShape::Columns(count)
        } else {
            GridShape::Rows(count)
        },
        fill: grid.fill,
        same_widths: grid.same_widths,
        same_heights: grid.same_heights,
        cell_x: grid.cell_x,
        cell_y: grid.cell_y,
        spacing: if grid.fit {
            GridSpacing::Fit(None)
        } else {
            GridSpacing::Gap {
                x: grid.gap_x,
                y: grid.gap_y,
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_is_limited_to_the_selection() {
        let mut grid = GridForm {
            count: 9,
            ..GridForm::default()
        };
        assert_eq!(options(&grid, 4).shape, GridShape::Columns(4));
        grid.fix_columns = false;
        grid.count = 2;
        assert_eq!(options(&grid, 4).shape, GridShape::Rows(2));
    }

    #[test]
    fn spacing_follows_the_choice() {
        let mut grid = GridForm::default();
        let gaps = GridSpacing::Gap { x: 12.0, y: 12.0 };
        assert_eq!(options(&grid, 4).spacing, gaps);
        grid.fit = true;
        assert_eq!(options(&grid, 4).spacing, GridSpacing::Fit(None));
    }
}
