//! The 3D viewer's self-contained parts: navigation input, the sun disc,
//! shadows, panoramas, the GPU lens and uniforms, and wording only the
//! viewer shows. `pdfcer-gui`'s `dialogs::model3d` owns the window and
//! imports these at their old paths. See `DESIGNS.md`, Stage 4.

pub mod bindings;
pub mod drone;
pub mod gimbal;
pub mod gpu_lens;
pub mod gpu_uniforms;
pub mod panorama;
pub mod shadow;
pub mod stick;
pub mod sundisc;
pub mod text;
