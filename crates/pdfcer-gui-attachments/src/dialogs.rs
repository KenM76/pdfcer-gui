//! # `dialogs` — the 3D model windows
//!
//! [`insert_model`] is Insert ▸ 3D model…; [`model_trust`] is the prompt a
//! 3D annotation raises while Play 3D content is off. Each queues an
//! `Action`; `pdfcer-gui` owns their slots and reaches them as `dialogs::*`.

pub mod insert_model;
#[cfg(feature = "3d")]
pub mod model_trust;
