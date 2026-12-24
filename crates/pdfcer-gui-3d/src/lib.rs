//! The 3D viewer's self-contained parts: navigation input, the walking
//! figure and its gait, the sun disc, shadows, panoramas, the parts tree's
//! guides, the GPU lens and uniforms, and wording only the viewer shows.
//! The viewer window itself is `model3d`; `pdfcer-gui` opens it and applies
//! the actions it returns. See `DESIGNS.md`, Stage 4.

pub mod animate;
pub mod assembly;
pub mod bindings;
pub mod drone;
pub mod figure;
pub mod gimbal;
/// glTF models converted to PRC for Insert 3D model.
pub mod gltf;
pub mod gpu_lens;
pub mod gpu_uniforms;
pub mod model3d;
pub mod panorama;
pub mod partstree;
pub mod shadow;
pub mod stick;
pub mod sundisc;
pub mod text;
