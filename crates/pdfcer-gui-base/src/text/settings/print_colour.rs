//! # `text::settings::print_colour` — the copy for the two print-ready colour
//! controls, and the field wash
//!
//!
//! ## What is here, and why these three together
//!
//! Two of them are one subject from two sides — *what overprints a spot colour*
//! and *what a spot colour is* — and both are reached by the same symptom: white
//! behaving unexpectedly on a print-ready drawing. Keeping their copy adjacent is
//! the same argument that puts their controls adjacent in the window.
//!
//! The third, the **field wash**, is here because it arrived in the same
//! commit and pushed the same file over the line. That is an honest reason and a
//! weak one, and it is stated rather than dressed up: if this module grows, the
//! wash is the entry to move out, because it is a *display* preference and has
//! nothing to do with ink.
//!
//! ## The rule this copy follows
//!
//! Every setting answers three obligations — a **title**, what happens if you
//! **never touch it**, and what it **costs or does not affect**. `super`'s
//! header carries the argument; the catalog test enforces it mechanically.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/print_colour.md`.

/// **Whether a spot ink keeps its own plate, or is mixed down first.**
#[must_use]
pub const fn spot_model_title() -> &'static str {
    "Spot inks in print-ready files"
}
