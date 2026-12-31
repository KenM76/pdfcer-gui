//! 3D model files: a PRC model's data assembled into the meshes the viewer
//! draws and the exporter writes ([`assembly`]), and glTF converted to PRC for
//! Insert 3D model ([`gltf`]). No window and no drawing.

#![forbid(unsafe_code)]

pub mod assembly;
/// glTF models converted to PRC for Insert 3D model.
pub mod gltf;
