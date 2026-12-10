//! What a [`PanelAction`] does to the objects or points it acts on.

use pdfcer_align::{
    Areas, Cycle, EVEN_OUT_PASSES, Ellipse, Item, Move, Order, Placement, Point, RingOptions,
    align, align_text, arrange_grid, arrange_ring, distribute, distribute_text, even_out, exchange,
    line_up_points, randomize, separate, space_points,
};

use crate::model::{CycleChoice, OrderChoice, PanelAction, RingShape};

/// The selection a [`PanelAction`] acts on.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    /// The selected objects, in selection order.
    pub items: &'a [Item],
    /// The page and drawing boxes.
    pub areas: Areas,
    /// Each item's stacking height, higher in front; same length as `items`.
    pub depth: &'a [i64],
    /// Seed for a shuffle.
    pub seed: u64,
    /// The one selected ellipse and its index in `items`.
    pub ellipse: Option<(usize, Ellipse)>,
}

/// Where the objects of a [`Subject`] go, one entry per item.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Each moves without turning.
    Moves(Vec<Move>),
    /// Each turns, then moves.
    Placements(Vec<Placement>),
    /// A ring on the selected ellipse was asked for and there is none.
    NoEllipse,
}

impl PanelAction {
    /// Short word naming the kind of change.
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(pdfcer_gui_align::PanelAction::EvenOut.gesture(), "rearrange");
    /// ```
    pub const fn gesture(&self) -> &'static str {
        match self {
            Self::Align(_) | Self::AlignText { .. } | Self::LineUpPoints { .. } => "align",
            Self::Distribute { .. } | Self::DistributeText { .. } | Self::SpacePoints { .. } => {
                "distribute"
            }
            Self::Exchange(_) | Self::Randomize { .. } | Self::EvenOut => "rearrange",
            Self::Separate { .. } => "separate",
            Self::Grid { .. } => "grid",
            Self::Ring { .. } => "ring",
            Self::SetHandles(_) => "handles",
        }
    }

    /// What this does to objects; `None` for an action on points or settings.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::pdfcer_align::{Areas, Item, Rect};
    /// use pdfcer_gui_align::{CycleChoice, Outcome, PanelAction, Subject};
    /// let items = [0.0, 50.0].map(|x| Item::new(Rect::new(x, 0.0, x + 4.0, 4.0)));
    /// let subject = Subject {
    ///     items: &items, areas: Areas::default(), depth: &[0, 1], seed: 1, ellipse: None,
    /// };
    /// let swap = PanelAction::Exchange(CycleChoice::Selection);
    /// let Some(Outcome::Moves(moves)) = swap.on_objects(&subject) else { panic!() };
    /// assert_eq!((moves[0].dx, moves[1].dx), (50.0, -50.0));
    /// ```
    pub fn on_objects(&self, subject: &Subject<'_>) -> Option<Outcome> {
        let items = subject.items;
        Some(Outcome::Moves(match *self {
            Self::Align(ref options) => align(items, options, &subject.areas),
            Self::AlignText { axis, reference } => align_text(items, axis, reference),
            Self::Distribute { axis, how } => distribute(items, axis, how),
            Self::DistributeText { axis } => distribute_text(items, axis),
            Self::Exchange(choice) => exchange(items, cycle(choice, subject.depth)),
            Self::Randomize { along_x, along_y } => {
                randomize(items, subject.seed, along_x, along_y)
            }
            Self::EvenOut => even_out(items, EVEN_OUT_PASSES),
            Self::Separate { gap_x, gap_y } => separate(items, gap_x, gap_y),
            Self::Grid {
                order: choice,
                ref options,
            } => arrange_grid(items, order(choice, subject.depth), options),
            Self::Ring { .. } => return Some(self.ring(subject)),
            Self::LineUpPoints { .. } | Self::SpacePoints { .. } | Self::SetHandles(_) => {
                return None;
            }
        }))
    }

    /// What this does to path points; `None` for any other action.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::PanelAction;
    /// use pdfcer_gui_align::pdfcer_align::{Axis, Point};
    /// let points = [0.0, 1.0, 10.0].map(|x| Point::new(x, 0.0));
    /// let moves = PanelAction::SpacePoints { axis: Axis::X }.on_points(&points);
    /// assert_eq!(moves.map(|m| m[1].dx), Some(4.0));
    /// ```
    pub fn on_points(&self, points: &[Point]) -> Option<Vec<Move>> {
        match *self {
            Self::LineUpPoints { axis, to } => Some(line_up_points(points, axis, to)),
            Self::SpacePoints { axis } => Some(space_points(points, axis)),
            _ => None,
        }
    }

    /// The Ring arm: a selected ellipse stays put and the others go on it.
    fn ring(&self, subject: &Subject<'_>) -> Outcome {
        let Self::Ring {
            order: choice,
            shape,
            start,
            sweep,
            grip,
            follow,
        } = *self
        else {
            return Outcome::NoEllipse;
        };
        let (ellipse, host) = match shape {
            RingShape::Numbers(ellipse) => (ellipse, None),
            RingShape::SelectedEllipse => match subject.ellipse {
                Some((index, ellipse)) if index < subject.items.len() => (ellipse, Some(index)),
                _ => return Outcome::NoEllipse,
            },
        };
        let mut items = subject.items.to_vec();
        let mut depth = subject.depth.to_vec();
        if let Some(index) = host {
            items.remove(index);
            if index < depth.len() {
                depth.remove(index);
            }
        }
        let options = RingOptions {
            ellipse,
            start,
            sweep,
            grip,
            follow,
        };
        let mut placed = arrange_ring(&items, order(choice, &depth), &options);
        if let Some(index) = host {
            placed.insert(index, STAY);
        }
        if follow {
            Outcome::Placements(placed)
        } else {
            Outcome::Moves(placed.into_iter().map(|p| p.shift).collect())
        }
    }
}

const STAY: Placement = Placement {
    pivot: Point::new(0.0, 0.0),
    turn: 0.0,
    shift: Move { dx: 0.0, dy: 0.0 },
};

const fn cycle(choice: CycleChoice, depth: &[i64]) -> Cycle<'_> {
    match choice {
        CycleChoice::Selection => Cycle::Selection,
        CycleChoice::Stacking => Cycle::Stacking(depth),
        CycleChoice::Clockwise => Cycle::Clockwise,
    }
}

const fn order(choice: OrderChoice, depth: &[i64]) -> Order<'_> {
    match choice {
        OrderChoice::Selection => Order::Selection,
        OrderChoice::Stacking => Order::Stacking(depth),
        OrderChoice::Spatial => Order::Spatial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_align::{GripPoint, Rect, Spot};

    fn squares() -> Vec<Item> {
        [0.0, 40.0, 100.0]
            .map(|x| Item::new(Rect::new(x, 0.0, x + 10.0, 10.0)))
            .to_vec()
    }

    fn ring(shape: RingShape, follow: bool) -> PanelAction {
        PanelAction::Ring {
            order: OrderChoice::Selection,
            shape,
            start: 0.0,
            sweep: std::f64::consts::TAU,
            grip: GripPoint::Box {
                x: Spot::Mid,
                y: Spot::Mid,
            },
            follow,
        }
    }

    fn subject<'a>(
        items: &'a [Item],
        depth: &'a [i64],
        ellipse: Option<(usize, Ellipse)>,
    ) -> Subject<'a> {
        Subject {
            items,
            areas: Areas::default(),
            depth,
            seed: 7,
            ellipse,
        }
    }

    const CIRCLE: Ellipse = Ellipse {
        center: Point::new(45.0, 5.0),
        rx: 50.0,
        ry: 50.0,
        rotation: 0.0,
    };

    #[test]
    fn a_selected_ellipse_stays_put_and_the_others_go_on_it() {
        let items = squares();
        let subject = subject(&items, &[0, 1, 2], Some((1, CIRCLE)));
        let Some(Outcome::Moves(moves)) =
            ring(RingShape::SelectedEllipse, false).on_objects(&subject)
        else {
            panic!("a ring that does not turn is moves");
        };
        assert_eq!(moves.len(), 3);
        assert_eq!(moves[1], STAY.shift);
        assert!((moves[0].dx - 90.0).abs() < 1e-6, "{moves:?}");
    }

    #[test]
    fn no_ellipse_selected_is_said() {
        let items = squares();
        let subject = subject(&items, &[0, 1, 2], None);
        let outcome = ring(RingShape::SelectedEllipse, false).on_objects(&subject);
        assert_eq!(outcome, Some(Outcome::NoEllipse));
    }

    #[test]
    fn a_following_ring_turns() {
        let items = squares();
        let subject = subject(&items, &[0, 1, 2], None);
        let outcome = ring(RingShape::Numbers(CIRCLE), true).on_objects(&subject);
        let Some(Outcome::Placements(placed)) = outcome else {
            panic!("a following ring is placements");
        };
        assert!(placed.iter().any(|p| p.turn != 0.0));
    }

    #[test]
    fn stacking_swaps_use_the_heights_given() {
        let items = squares();
        let swap = PanelAction::Exchange(CycleChoice::Stacking);
        let ascending = swap.on_objects(&subject(&items, &[0, 1, 2], None));
        let descending = swap.on_objects(&subject(&items, &[2, 1, 0], None));
        assert_ne!(ascending, descending);
    }

    #[test]
    fn points_and_settings_do_nothing_to_objects() {
        let items = squares();
        let action = PanelAction::SetHandles(true);
        assert_eq!(action.on_objects(&subject(&items, &[0, 1, 2], None)), None);
        assert_eq!(action.on_points(&[]), None);
    }
}
