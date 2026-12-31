//! # pdfcer-gui-touch — how a hand scrolls the canvas
//!
//! Reading a mouse or finger pan off egui's input, a finger's touch slop, axis
//! lock and fling, and the offset range that holds the pages in view and
//! centres them on an axis they fit. Depends on egui and the page types alone; `pdfcer-gui` calls
//! it from the canvas's offset decision and hands back its own geometry.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-touch/lib.md`.

#![forbid(unsafe_code)]

/// How long a flick glides: the setting, its file key and its slider.
pub mod glide;

/// Reading a pan off the pointer: a middle drag, or a primary drag where the
/// tool pans, begun on and still over the canvas's own layer.
pub mod hand;

/// One finger's scroll as a pure model: touch slop, axis lock, the release
/// velocity and the fling, with Android's constants.
pub mod kinetic;

/// The canvas's adapter: a finger's pan and fling held to the pages.
pub mod pages;

/// Pressed strokes as egui events, for the scripted-pointer channel.
pub mod stroke;

/// Every string the user can see.
pub mod text;
