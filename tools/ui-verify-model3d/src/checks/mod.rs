//! The model3d checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// Edit's right dock is one tab bar holding the inspector panels.
pub mod inspector;
/// A 3D model opens from the page and turns about the chosen up.
pub mod model_axes;
/// Walking seen from behind a figure.
pub mod model_behind;
pub mod model_bounce_card;
/// The 3D viewer opens on the file's own saved view, and *File's view* returns
/// to it.
/// Closing a document with its 3D viewer open asks first; the viewer is a
/// window of its own.
pub mod model_close_asks;
/// A part-coloured 3D model draws in its colours, in the viewer and on the page.
pub mod model_colours;
pub mod model_controls;
pub mod model_defaults;
pub mod model_drone;
pub mod model_eye;
/// The 3D viewer draws a compressed mesh in part, under a chosen fit.
pub mod model_fit;
pub mod model_fold;
/// A 3D model placed from the ribbon, listed, and saved back byte for byte.
pub mod model_gltf;
/// The 3D viewer says when an assembly coloured the model.
pub mod model_inferences;
pub mod model_keys;
pub mod model_lamp_cut;
pub mod model_lamp_tiles;
pub mod model_light;
pub mod model_light_map;
pub mod model_light_map_card;
/// The 3D viewer's Measure tab reads the light arriving on a surface.
pub mod model_light_meter;
pub mod model_lighting;
/// The 3D viewer switches a model's lamps and glowing parts off and on.
pub mod model_lights;
/// The 3D viewer saves its named views into the file.
pub mod model_measure;
pub mod model_memory;
pub mod model_meter_card;
/// Insert 3D model's occlusion switch reaches the glTF conversion.
pub mod model_occlusion;
pub mod model_options;
pub mod model_page_still;
pub mod model_panorama;
pub mod model_pick;
pub mod model_picture_size;
pub mod model_pivot;
/// A placed 3D model shows the engine's picture of it on the page.
pub mod model_poster;
pub mod model_render_mode;
pub mod model_saved_view;
/// The 3D viewer's Measure tab measures between two picked surfaces.
pub mod model_select_measure;
/// The 3D viewer's face, edge, corner measure converts, projects and reframes.
pub mod model_select_readout;
pub mod model_shadow_extra;
pub mod model_shadow_lamp;
pub mod model_shadow_sun;
pub mod model_shadows;
/// Skipping hidden surfaces on the card hides nothing visible.
pub mod model_skip_hidden;
pub mod model_sphere;
pub mod model_start;
pub mod model_surface_measure;
pub mod model_tree;
/// The 3D viewer draws at an exposure fixed in lux.
pub mod model_true_light;
/// While Play 3D content is off, View… on a model asks first.
pub mod model_trust;
/// A placed 3D model opened in the viewer turns, pans and zooms under the
/// scripted pointer.
pub mod model_view;
/// The 3D viewer saves the view on screen as a PNG picture.
pub mod model_view_picture;
/// The view chosen in the 3D viewer, or a picture file, becomes the page picture of the model.
pub mod model_view_poster;
/// The 3D viewer zooms about the pointer, fills the screen and comes back.
pub mod model_view_window;
pub mod model_views_saved;
pub mod model_walk;
pub mod model_walk_lens;
pub mod models;
pub mod viewer_options;
