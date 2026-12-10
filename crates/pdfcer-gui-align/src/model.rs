//! What the app tells the panel, what the panel remembers, and what it asks for.

use pdfcer_align::{
    AlignOptions, Axis, Ellipse, Fill, GridOptions, GripPoint, Place, Point, PointTarget,
    Reference, Spot, Spread,
};

/// Largest length in points the form accepts.
pub(crate) const MAX_LENGTH: f64 = 1e5;

/// A read-only snapshot of the document and selection.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelView {
    /// Movable objects selected.
    pub selected: usize,
    /// Of those, how many have a text anchor.
    pub text_selected: usize,
    /// Path points selected.
    pub points_selected: usize,
    /// Whether the point-editing tool is active.
    pub point_mode: bool,
    /// Whether there is a page box to line up with.
    pub has_page: bool,
    /// Whether the page has any contents to line up with.
    pub has_drawing: bool,
    /// Whether the selection can be rotated.
    pub can_turn: bool,
    /// Selected paths recognised as ellipses.
    pub selected_ellipses: usize,
    /// The ring's centre until the user types one, in points.
    pub page_center: Point,
    /// Whether the canvas shows the line-up handles.
    pub handles_on: bool,
    /// Short name of the display unit, such as `"mm"`.
    pub unit_label: &'static str,
    /// Points in one display unit. A value that is not a positive number is read as 1.
    pub points_per_unit: f64,
}

impl Default for PanelView {
    /// Nothing selected, measurements in points.
    fn default() -> Self {
        Self {
            selected: 0,
            text_selected: 0,
            points_selected: 0,
            point_mode: false,
            has_page: false,
            has_drawing: false,
            can_turn: false,
            selected_ellipses: 0,
            page_center: Point::new(0.0, 0.0),
            handles_on: false,
            unit_label: "pt",
            points_per_unit: 1.0,
        }
    }
}

/// The panel's remembered settings. Lengths are points, angles degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelForm {
    /// What objects line up with.
    pub reference: Reference,
    /// Keep the objects' arrangement when lining up.
    pub as_group: bool,
    /// Use [`PanelForm::fixed_gap`] when making gaps equal.
    pub use_fixed_gap: bool,
    /// The set gap; negative overlaps.
    pub fixed_gap: f64,
    /// Least gap across when removing overlaps, ≥ 0.
    pub overlap_x: f64,
    /// Least gap down when removing overlaps, ≥ 0.
    pub overlap_y: f64,
    /// Shuffle across.
    pub scatter_x: bool,
    /// Shuffle down.
    pub scatter_y: bool,
    /// What path points line up with.
    pub point_target: PointTarget,
    /// Grid settings.
    pub grid: GridForm,
    /// Ring settings.
    pub ring: RingForm,
}

impl Default for PanelForm {
    fn default() -> Self {
        Self {
            reference: Reference::Selection,
            as_group: false,
            use_fixed_gap: false,
            fixed_gap: 10.0,
            overlap_x: 6.0,
            overlap_y: 6.0,
            scatter_x: true,
            scatter_y: true,
            point_target: PointTarget::Middle,
            grid: GridForm::default(),
            ring: RingForm::default(),
        }
    }
}

impl PanelForm {
    /// The options that line objects up as this form says, for a command
    /// outside the panel.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::PanelForm;
    /// use pdfcer_gui_align::pdfcer_align::Place;
    /// let options = PanelForm::default().align_options(Some(Place::Start), None);
    /// assert_eq!((options.x, options.y), (Some(Place::Start), None));
    /// ```
    pub fn align_options(&self, x: Option<Place>, y: Option<Place>) -> AlignOptions {
        AlignOptions {
            x,
            y,
            reference: self.reference,
            as_group: self.moves_as_group(),
        }
    }

    /// Whether objects line up as one piece: ticked, and not matching the
    /// selection itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::PanelForm;
    /// let form = PanelForm { as_group: true, ..Default::default() };
    /// assert!(!form.moves_as_group());
    /// ```
    pub fn moves_as_group(&self) -> bool {
        self.as_group && self.reference != Reference::Selection
    }

    /// Clamps every number to its valid range; a non-finite one returns to its
    /// default, and an unusable ring centre becomes the page centre.
    ///
    /// # Examples
    ///
    /// ```
    /// use pdfcer_gui_align::PanelForm;
    /// let mut form = PanelForm { overlap_x: -4.0, fixed_gap: f64::NAN, ..Default::default() };
    /// form.sanitize();
    /// assert_eq!((form.overlap_x, form.fixed_gap), (0.0, 10.0));
    /// ```
    pub fn sanitize(&mut self) {
        let fresh = Self::default();
        let signed = -MAX_LENGTH..=MAX_LENGTH;
        let positive = 0.0..=MAX_LENGTH;
        let degrees = -360.0..=360.0;
        clamp(&mut self.fixed_gap, &signed, fresh.fixed_gap);
        clamp(&mut self.overlap_x, &positive, fresh.overlap_x);
        clamp(&mut self.overlap_y, &positive, fresh.overlap_y);
        clamp(&mut self.grid.gap_x, &signed, fresh.grid.gap_x);
        clamp(&mut self.grid.gap_y, &signed, fresh.grid.gap_y);
        self.grid.count = self.grid.count.max(1);
        clamp(&mut self.ring.rx, &positive, fresh.ring.rx);
        clamp(&mut self.ring.ry, &positive, fresh.ring.ry);
        if self.ring.keep_round {
            self.ring.ry = self.ring.rx;
        }
        clamp(&mut self.ring.start_deg, &degrees, fresh.ring.start_deg);
        clamp(&mut self.ring.end_deg, &degrees, fresh.ring.end_deg);
        self.ring.center = self.ring.center.filter(|c| c.is_valid());
    }
}

fn clamp(value: &mut f64, range: &std::ops::RangeInclusive<f64>, fallback: f64) {
    *value = if value.is_finite() {
        value.clamp(*range.start(), *range.end())
    } else {
        fallback
    };
}

/// Settings of the Grid section.
#[derive(Debug, Clone, PartialEq)]
pub struct GridForm {
    /// `count` is a number of columns; otherwise rows.
    pub fix_columns: bool,
    /// Columns or rows wanted, ≥ 1. Never more than the selected objects are used.
    pub count: usize,
    /// Which object goes first.
    pub order: OrderChoice,
    /// Fill along rows or down columns.
    pub fill: Fill,
    /// Every column as wide as the widest.
    pub same_widths: bool,
    /// Every row as tall as the tallest.
    pub same_heights: bool,
    /// Place in the cell, across.
    pub cell_x: Spot,
    /// Place in the cell, down.
    pub cell_y: Spot,
    /// Spread over the area now occupied, instead of using the gaps.
    pub fit: bool,
    /// Gap between columns.
    pub gap_x: f64,
    /// Gap between rows.
    pub gap_y: f64,
}

impl Default for GridForm {
    fn default() -> Self {
        Self {
            fix_columns: true,
            count: 3,
            order: OrderChoice::Spatial,
            fill: Fill::ByRow,
            same_widths: false,
            same_heights: false,
            cell_x: Spot::Mid,
            cell_y: Spot::Mid,
            fit: false,
            gap_x: 12.0,
            gap_y: 12.0,
        }
    }
}

/// Settings of the Ring section.
#[derive(Debug, Clone, PartialEq)]
pub struct RingForm {
    /// Typed size or a selected ellipse.
    pub source: RingSource,
    /// Centre; `None` is the page centre.
    pub center: Option<Point>,
    /// Half the width.
    pub rx: f64,
    /// Half the height; follows `rx` while `keep_round`.
    pub ry: f64,
    /// Keep width and height equal.
    pub keep_round: bool,
    /// Use the whole ring; otherwise `start_deg` to `end_deg`.
    pub full_turn: bool,
    /// Where the first object goes: 0 is right, clockwise.
    pub start_deg: f64,
    /// Where the last object goes on a partial ring.
    pub end_deg: f64,
    /// Which point of each object lands on the ring.
    pub grip: GripPoint,
    /// Turn each object to face outward.
    pub follow: bool,
    /// Which object goes first.
    pub order: OrderChoice,
}

impl Default for RingForm {
    fn default() -> Self {
        Self {
            source: RingSource::Numbers,
            center: None,
            rx: 150.0,
            ry: 150.0,
            keep_round: true,
            full_turn: true,
            start_deg: -90.0,
            end_deg: 90.0,
            grip: GripPoint::Box {
                x: Spot::Mid,
                y: Spot::Mid,
            },
            follow: false,
            order: OrderChoice::Selection,
        }
    }
}

/// Which object is taken first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderChoice {
    /// In the order they were selected.
    Selection,
    /// Back to front; the app supplies the stacking order.
    Stacking,
    /// As placed on the page, in reading order.
    Spatial,
}

/// Which object's place each one takes in a swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CycleChoice {
    /// The next one selected.
    Selection,
    /// The one in front; the app supplies the stacking order.
    Stacking,
    /// The next one clockwise.
    Clockwise,
}

/// Where the ring's size comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RingSource {
    /// Typed numbers.
    Numbers,
    /// The one selected path recognised as an ellipse.
    SelectedEllipse,
}

/// The ring to place objects on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RingShape {
    /// This ellipse.
    Numbers(Ellipse),
    /// The selected ellipse; the app finds it and leaves it out of the items.
    SelectedEllipse,
}

/// One thing the user asked for, to be performed as a single undo step.
#[derive(Debug, Clone, PartialEq)]
pub enum PanelAction {
    /// Line up the selected objects.
    Align(AlignOptions),
    /// Line up text anchors.
    AlignText {
        /// `X` shares the start, `Y` the baseline.
        axis: Axis,
        /// What the others line up with.
        reference: Reference,
    },
    /// Space out the selected objects.
    Distribute {
        /// Direction of travel.
        axis: Axis,
        /// What to make even.
        how: Spread,
    },
    /// Space out text anchors.
    DistributeText {
        /// Direction of travel.
        axis: Axis,
    },
    /// Swap positions around a cycle.
    Exchange(CycleChoice),
    /// Scatter inside the current area. The app supplies a fresh seed.
    Randomize {
        /// Scatter across.
        along_x: bool,
        /// Scatter down.
        along_y: bool,
    },
    /// Nudge spacing towards even.
    EvenOut,
    /// Move apart until nothing overlaps.
    Separate {
        /// Least gap across.
        gap_x: f64,
        /// Least gap down.
        gap_y: f64,
    },
    /// Line up path points.
    LineUpPoints {
        /// `X` makes one upright line, `Y` one level line.
        axis: Axis,
        /// Where the line goes.
        to: PointTarget,
    },
    /// Space out path points.
    SpacePoints {
        /// Direction of travel.
        axis: Axis,
    },
    /// Arrange in rows and columns.
    Grid {
        /// Which object goes first.
        order: OrderChoice,
        /// The grid.
        options: GridOptions,
    },
    /// Arrange around a ring.
    Ring {
        /// Which object goes first.
        order: OrderChoice,
        /// The ring.
        shape: RingShape,
        /// First object's angle in radians; 0 is right, clockwise.
        start: f64,
        /// Angle covered in radians; a whole turn is 2π.
        sweep: f64,
        /// Which point of each object lands on the ring.
        grip: GripPoint,
        /// Turn each object to face outward.
        follow: bool,
    },
    /// Show or hide the on-canvas handles.
    SetHandles(bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_survive_sanitize() {
        let mut form = PanelForm::default();
        form.sanitize();
        assert_eq!(form, PanelForm::default());
    }

    #[test]
    fn sanitize_repairs_everything() {
        let mut form = PanelForm {
            fixed_gap: f64::INFINITY,
            overlap_y: -1.0,
            ..PanelForm::default()
        };
        form.grid.count = 0;
        form.grid.gap_x = f64::NAN;
        form.ring.rx = -5.0;
        form.ring.end_deg = 9999.0;
        form.ring.center = Some(Point::new(f64::NAN, 0.0));
        form.sanitize();
        assert_eq!(form.fixed_gap, 10.0);
        assert_eq!(form.overlap_y, 0.0);
        assert_eq!(form.grid.count, 1);
        assert_eq!(form.grid.gap_x, 12.0);
        assert_eq!((form.ring.rx, form.ring.ry), (0.0, 0.0));
        assert_eq!(form.ring.end_deg, 360.0);
        assert_eq!(form.ring.center, None);
    }
}
