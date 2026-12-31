//! The verbs that change the marks on a page ([`actions`]), which pictures two
//! of them act on ([`replaceable`], [`shrinkable`]), and the Insert-image
//! window ([`insert_image`]) with its offer to point at the page ([`placing`]),
//! which asks the application for the canvas through [`host::Host`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/lib.md`.

#![forbid(unsafe_code)]

pub mod actions;
pub mod host;
pub mod insert_image;
pub mod placing;
/// The one picture Replace image acts on.
pub mod replaceable;
/// Which selected pictures Make pictures smaller acts on.
pub mod shrinkable;
/// This crate's wording.
pub mod text;
