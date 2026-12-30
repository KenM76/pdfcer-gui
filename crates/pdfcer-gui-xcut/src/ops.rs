//! One exhaustive `match` per GUI operation over every engine
//! [`ObjectKind`](super::ObjectKind). No arm is a wildcard: a kind the engine
//! adds stops the build here until each operation has decided it.

mod arrange;
mod edit;
mod panel;

pub use arrange::{align, group, layer, move_nudge, z_order};
pub use edit::{copy, cut, delete, duplicate, paste, select};
pub use panel::{context_menu, properties, undo_label};

use super::Cell;

/// Not drawn on a page, so the canvas-arranging operations cannot reach it.
const OFF_PAGE: Cell = Cell::NotApplicable {
    why: "not drawn on a page", // ui-text-exempt: a generated-matrix reason, never shown
};
