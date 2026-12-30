//! # `pdfcer-gui-xcut` — the GUI's cross-cutting coverage matrix
//!
//! The GUI's cross-cutting coverage matrix: for every engine
//! [`ObjectKind`] and every GUI operation, what the operator gets.
//!
//! Each operation is one exhaustive `match` in [`ops`] with no wildcard arm,
//! so a kind the engine adds fails this crate's build until every operation
//! has decided it. A test renders the matrix and keeps the committed
//! `docs/cross-cutting.md` equal to it; a second requires every
//! [`Cell::Driven`] to name a check `ui-verify` defines.
//!
//! The engine's half is its own generated `docs/cross-cutting.md`, keyed by
//! the same [`ObjectKind::id`].

#![forbid(unsafe_code)]

pub mod ops;

pub use pdfcer_core::xcut::ObjectKind;

/// What one GUI operation does with one kind of object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// The operator reaches it, and the named `ui-verify` check drives it.
    Driven { check: &'static str },
    /// The GUI refuses it and says why off-canvas; `why` names the cause.
    Refused { why: &'static str },
    /// The operation has no meaning for the kind.
    NotApplicable { why: &'static str },
    /// Not yet decided by a driven check, a refusal or a reason.
    Unaudited,
}

impl Cell {
    /// The cell as the generated matrix writes it.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Driven { check } => format!("driven:{check}"),
            Self::Refused { why } => format!("refused:{why}"),
            Self::NotApplicable { why } => format!("n/a:\"{why}\""),
            Self::Unaudited => "unaudited".to_owned(),
        }
    }
}

/// A GUI operation: one column of the matrix.
#[derive(Clone, Copy, Debug)]
pub struct GuiOp {
    /// The column heading, stable.
    pub id: &'static str,
    /// The operation's cell for `kind`.
    pub cell: fn(ObjectKind) -> Cell,
}

/// Every GUI operation, in matrix column order.
pub const OPS: &[GuiOp] = &[
    GuiOp {
        id: "select",
        cell: ops::select,
    },
    GuiOp {
        id: "copy",
        cell: ops::copy,
    },
    GuiOp {
        id: "cut",
        cell: ops::cut,
    },
    GuiOp {
        id: "paste",
        cell: ops::paste,
    },
    GuiOp {
        id: "duplicate",
        cell: ops::duplicate,
    },
    GuiOp {
        id: "delete",
        cell: ops::delete,
    },
    GuiOp {
        id: "move",
        cell: ops::move_nudge,
    },
    GuiOp {
        id: "align",
        cell: ops::align,
    },
    GuiOp {
        id: "z-order",
        cell: ops::z_order,
    },
    GuiOp {
        id: "group",
        cell: ops::group,
    },
    GuiOp {
        id: "layer",
        cell: ops::layer,
    },
    GuiOp {
        id: "properties",
        cell: ops::properties,
    },
    GuiOp {
        id: "undo-label",
        cell: ops::undo_label,
    },
    GuiOp {
        id: "context-menu",
        cell: ops::context_menu,
    },
];

#[cfg(test)]
mod tests;
