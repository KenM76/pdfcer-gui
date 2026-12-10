//! Pure geometry for aligning, distributing and arranging objects on a page.
//!
//! Contract shared by every function:
//!
//! - Coordinates are `f64` points, **y grows downward**, positive angles turn clockwise on screen.
//! - A slice's order is the selection order: index 0 was selected first.
//! - Results hold one entry per input at the same index; a [`Move`] is added to the position.
//! - An invalid item (non-finite, beyond `1e8`, or inverted) is ignored and gets the zero move.
//! - A non-finite setting makes the call a no-op. Nothing panics; all moves are finite.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod align;
mod distribute;
mod ellipse;
mod geom;
mod grid;
mod handles;
mod nodes;
mod order;
mod rearrange;
mod ring;
mod rng;
mod separate;
mod util;

pub use align::{
    AlignOptions, Areas, Place, Reference, align, align_text, reference_item, reference_rect,
};
pub use distribute::{Spread, distribute, distribute_text};
pub use ellipse::{Ellipse, PathAnchor, ellipse_from_anchors};
pub use geom::{Axis, Item, Move, Point, Rect, Spot, bounds};
pub use grid::{GridOptions, GridShape, GridSpacing, arrange_grid};
pub use handles::{
    CanvasMode, HANDLE_HIT_RADIUS, HANDLE_MIN_SPAN, HandleSpot, handle_box, hit_handle,
};
pub use nodes::{PointTarget, line_up_points, space_points};
pub use order::{Fill, Order, ordered, spatial_order};
pub use rearrange::{Cycle, EVEN_OUT_PASSES, even_out, exchange, randomize};
pub use ring::{GripPoint, Placement, RingOptions, arrange_ring};
pub use rng::SplitMix64;
pub use separate::{OVERLAP_TOLERANCE, any_overlap, separate};
