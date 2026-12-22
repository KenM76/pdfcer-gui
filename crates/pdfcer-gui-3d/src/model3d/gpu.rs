//! The live picture drawn by the graphics card: the engine's draw data and
//! GLSL ES 3.00 shaders, through `native_mesh`, in an `egui_glow` paint
//! callback. The CPU renderer still draws every picture written out, and the
//! live one when this cannot start (the driver refused the shaders or an
//! offscreen buffer); `PDFCER_3D_CPU=1` forces it, for comparison.
//!
//! A camera move costs only new uniforms; the vertices are rebuilt when the
//! shown or highlighted parts or the lighting change, and the pictures when
//! the model does. The shadow maps are redrawn when the engine's shadows for
//! the frame change or the vertices do; ambient occlusion runs every picture.
//! A paint with nothing new copies the last picture again.
//!
//! The card draws everything the engine's shaders do: the model's own
//! lights, lamp shadows, every directional caster, see-through shadows,
//! material finishes, the emissive repeat, lines and points of any width,
//! and a fisheye lens, its faces drawn as `gpu_lens` sets out. A frame whose
//! points are wider than the card's widest is declined, and the viewer
//! draws it on the processor and says so under the picture. The passes
//! themselves are `gpu_paint`'s.

use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui_glow;
use native_mesh::{Draw, Mesh, Value, Wrap};
use pdfcer_3d::RenderOptions as ModelRenderOptions;
use pdfcer_3d::{
    AssembledModel, Camera, DrawData, FrameAmbientOcclusion, FrameBounce, FrameExtraShadows,
    FrameLampShadows, FrameLights, FrameShadow, ModelLight, PreparedModel, RenderError, RenderMode,
    ShininessScale, TextureWrap,
};

use super::effects::Effects;
use super::gpu_lens::LensPlan;
use super::gpu_uniforms as u;
use super::{ModelView, Rendered};
use crate::text::model3dlook::{CardPart, ProcessorReason};

/// GL objects of viewers closed since the last paint; the next paint of any
/// viewer deletes them, since only a paint holds the context.
pub(super) static RETIRED: Mutex<Vec<Mesh>> = Mutex::new(Vec::new());

/// The viewer's side of the GPU picture.
pub(super) struct Gpu {
    shared: Arc<Mutex<Shared>>,
    /// Kept for the model's life; dropped when a mesh fit replaces it.
    prepared: Option<Arc<PreparedModel>>,
    /// The bounce light's builds.
    bounce: super::gpu_bounce::Bounces,
    /// What the uploaded draws were built for.
    built: Option<Built>,
    /// `PDFCER_3D_CPU` asked for the CPU renderer.
    forced_off: bool,
    /// The failure was traced.
    told: bool,
    /// What the uploaded draws hold that the frame's passes depend on.
    facts: Facts,
    /// Why the last frame was left to the processor.
    declined: Option<ProcessorReason>,
    /// What the operator lets the card draw.
    pub(super) card: super::card::CardParts,
}

/// What the uploaded draws hold that the frame's passes depend on.
#[derive(Debug, Clone, Default)]
struct Facts {
    /// A translucent draw, which casts under see-through shadows.
    translucent: bool,
    /// The emissive repeat's share; 0 for none.
    emissive: f32,
    /// The points' size in pixels, when there are points.
    point_size: Option<f32>,
    /// The line and point programs' uniforms past the camera's.
    lines: u::Uniforms,
}

/// What a set of draws depends on besides the model.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Built {
    parts: u32,
    accent: egui::Color32,
    lighting: pdfcer_3d::LightingScheme,
    mode: RenderMode,
    shininess: ShininessScale,
    /// The exposure a glow stating its luminance is drawn against
    /// (`RenderOptions::emissive_white_lux`), as bits.
    glow: Option<u64>,
}

impl Built {
    /// The scene key of a frame `wanted` drawn at the exposed `options`.
    fn of(wanted: &Rendered, options: &ModelRenderOptions) -> Self {
        Self {
            parts: wanted.parts,
            accent: wanted.accent,
            lighting: wanted.look.lighting,
            mode: options.render_mode,
            shininess: options.shininess,
            glow: options.emissive_white_lux.map(f64::to_bits),
        }
    }
}

/// What the paint callback reads, written by the viewer each frame.
#[derive(Default)]
pub(super) struct Shared {
    pub(super) mesh: Option<Mesh>,
    pub(super) failed: Option<String>,
    /// Vertices, and pictures when the model changed, for the next paint.
    pub(super) upload: Option<(Vec<f32>, Option<Vec<Owned>>)>,
    /// The line segments' and points' vertices, for the next paint.
    pub(super) overlay_upload: Option<[Vec<f32>; 2]>,
    /// Instanced segments drawn.
    pub(super) segments: i32,
    /// Points drawn.
    pub(super) points: i32,
    pub(super) draws: Vec<Draw>,
    pub(super) uniforms: u::Uniforms,
    /// The line and point programs' uniforms but `u_viewport`: the lens
    /// programs' when [`Shared::lens`] is set.
    pub(super) line_uniforms: u::Uniforms,
    /// The fisheye's faces, when the frame is drawn through one.
    pub(super) lens: Option<LensPlan>,
    pub(super) background: [f32; 4],
    /// `u_lights`, `pdfcer_3d::LIGHT_TABLE_WIDTH` texels a row.
    pub(super) light_table: Vec<f32>,
    /// `u_bounce_atlas`, when the frame has bounce light.
    pub(super) bounce: Option<Arc<FrameBounce>>,
    /// `u_lamp_tiles`, when the frame's lamps are listed per tile.
    pub(super) lamp_tiles: Option<pdfcer_3d::FloatTexture>,
    /// The key light's shadow, when one is cast.
    pub(super) shadow: Option<FrameShadow>,
    /// The further directional casters.
    pub(super) extra: Option<FrameExtraShadows>,
    /// The lamps' cube shadows.
    pub(super) lamps: Option<FrameLampShadows>,
    /// The alpha range a translucent caster's solid depth keeps, when
    /// translucent draws cast.
    pub(super) keep: Option<[f32; 2]>,
    /// The alpha range drawn into the see-through layers, when any.
    pub(super) veil: Option<[f32; 2]>,
    /// The directional maps changed since last drawn.
    pub(super) directional_redraw: bool,
    /// The lamp cubes changed since last drawn.
    pub(super) lamp_redraw: bool,
    /// The faces are drawn after a depth prepass.
    pub(super) prepass: bool,
    /// The frame's ambient occlusion, when drawn.
    pub(super) occlusion: Option<FrameAmbientOcclusion>,
    /// The emissive repeat's uniforms and share.
    pub(super) repeat: Option<(u::Uniforms, f32)>,
    /// The widest point the card draws, pixels; 0 before the first paint.
    pub(super) widest_point: f32,
    /// The trace line's head, when the picture is new.
    pub(super) trace: Option<String>,
    /// The mesh holds the picture of everything above: set by a draw,
    /// cleared by the viewer's every write. A paint while it is set copies
    /// that picture again, so a repaint of the window around an unmoved
    /// model costs a blit rather than every pass.
    pub(super) drawn: bool,
    /// Bounce builds the paint traces on the card.
    pub(super) card: super::gpu_bounce_card::CardQueue,
}

/// A texture's pixels, held until the paint uploads them.
pub(super) struct Owned {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
    pub(super) wrap: [Wrap; 2],
}

/// The shadow inputs of one frame, before they reach [`Shared`].
struct Casters {
    shadow: Option<FrameShadow>,
    extra: Option<FrameExtraShadows>,
    lamps: Option<FrameLampShadows>,
    keep: Option<[f32; 2]>,
    veil: Option<[f32; 2]>,
}

impl Default for Gpu {
    fn default() -> Self {
        let bounce = super::gpu_bounce::Bounces::default();
        Self {
            shared: Arc::new(Mutex::new(Shared {
                card: bounce.card(),
                ..Shared::default()
            })),
            prepared: None,
            bounce,
            built: None,
            forced_off: super::card::forced_by_environment(),
            told: false,
            card: super::card::CardParts::default(),
            facts: Facts::default(),
            declined: None,
        }
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        self.bounce.close();
        let mesh = lock(&self.shared).mesh.take();
        if let Some(mesh) = mesh {
            RETIRED
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(mesh);
        }
    }
}

impl Gpu {
    /// Whether the GPU draws the live picture.
    pub(super) fn live(&mut self) -> bool {
        if self.forced_off || !self.card.picture {
            return false;
        }
        let failed = lock(&self.shared).failed.clone();
        if let Some(error) = failed {
            if !self.told {
                self.told = true;
                pdfcer_gui_base::diag::trace(|| format!("model-view-gpu failed error={error:?}")); // ui-text-exempt: diagnostic trace, never displayed
            }
            return false;
        }
        true
    }

    /// Whether the card draws, or will try to: not forced off, not failed.
    pub(super) fn drawing(&self) -> bool {
        !self.forced_off && self.card.picture && lock(&self.shared).failed.is_none()
    }

    /// The widest point the card draws, pixels; 0 before the first paint.
    pub(super) fn widest_point(&self) -> f32 {
        lock(&self.shared).widest_point
    }

    /// `PDFCER_3D_CPU=1` keeps the card off for the session.
    pub(super) fn forced_off(&self) -> bool {
        self.forced_off
    }

    /// The operator switched the card off for the whole picture.
    pub(super) fn turned_off(&self) -> bool {
        !self.forced_off && !self.card.picture
    }

    /// The driver's words when the card failed.
    pub(super) fn failure(&self) -> Option<String> {
        lock(&self.shared).failed.clone()
    }

    /// Whether the card failed, so the processor draws every frame.
    pub(super) fn failed(&self) -> bool {
        !self.forced_off && lock(&self.shared).failed.is_some()
    }

    /// A bounce build is in flight, so the picture shows direct light only.
    pub(super) fn bounce_waiting(&self) -> bool {
        self.bounce.waiting()
    }

    /// The bounce build failed, so the picture shows direct light only.
    pub(super) fn bounce_failed(&self) -> bool {
        self.bounce.failed()
    }

    /// Why the last frame was left to the processor.
    pub(super) fn declined(&self) -> Option<ProcessorReason> {
        self.declined
    }

    /// The queue a light meter's bounce is built through: only while the
    /// card draws the picture, since a paint is what advances it.
    pub(super) fn meter_card(&mut self) -> Option<super::gpu_bounce_card::CardQueue> {
        (self.live() && self.declined.is_none()).then(|| self.bounce.card())
    }

    /// The queue a light map is measured through: while the card draws or
    /// will try to, since a paint is what advances it ([`Self::paint_work`]
    /// while the picture is the processor's).
    pub(super) fn map_card(&self) -> Option<super::gpu_bounce_card::CardQueue> {
        self.drawing().then(|| self.bounce.card())
    }

    /// While the processor's picture is shown and the card has work
    /// queued, a paint that only advances that work.
    pub(super) fn paint_work(&self, painter: &egui::Painter, rect: egui::Rect) {
        if !self.bounce.card_busy() {
            return;
        }
        let shared = Arc::clone(&self.shared);
        let callback = egui_glow::CallbackFn::new(move |_info, painter| {
            let gl = painter.gl();
            let card = lock(&shared).card.clone();
            card.set_supported(native_mesh::compute::Compute::supported(gl));
            super::gpu_bounce_card::advance(gl, &card);
        });
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
    }

    /// The model was replaced: rebuild everything from it.
    pub(super) fn forget_model(&mut self) {
        self.prepared = None;
        self.built = None;
        self.bounce.forget();
    }

    /// Take a finished bounce build, `true` when the frame must be drawn
    /// again for it; while one is in flight, look again shortly.
    pub(super) fn bounce_arrived(&mut self, ctx: &egui::Context) -> bool {
        let arrived = self.bounce.poll();
        if self.bounce.card_busy() {
            // Each paint advances the card build by one time budget.
            ctx.request_repaint();
        } else if self.bounce.waiting() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        arrived
    }

    /// Queue the picture for `rect`, drawn when egui paints.
    pub(super) fn paint(&self, painter: &egui::Painter, rect: egui::Rect) {
        let shared = Arc::clone(&self.shared);
        let callback = egui_glow::CallbackFn::new(move |info, painter| {
            super::gpu_paint::draw(&shared, &info, painter);
        });
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
    }

    /// Why the card cannot draw the uploaded draws: points wider than its
    /// widest, once a paint has measured it.
    fn decline(&self) -> Option<ProcessorReason> {
        let widest = lock(&self.shared).widest_point;
        let size = self.facts.point_size?;
        (widest > 0.0 && size > widest).then_some(ProcessorReason::WidePoints)
    }
}

impl ModelView {
    /// Set the GPU picture up for `wanted`: new draws when the parts,
    /// lighting, render mode or highlights changed, new uniforms always,
    /// and the trace line's head. `false` declines the frame: it shows
    /// what the card does not draw, and the processor must draw it.
    pub(super) fn gpu_frame(&mut self, wanted: Rendered) -> Result<bool, RenderError> {
        let mut options = wanted.look.options();
        // The engine culls lamps out of view at the frame's own size.
        [options.width, options.height] = wanted.size;
        // The trace and the bounce key are worked from the look's options;
        // everything drawn from the lights and options it is exposed at.
        let metered = options;
        let (lights, options) = self.exposed(wanted.look.exposure, options);
        let built = Built::of(&wanted, &options);
        if self.gpu.built != Some(built) {
            self.gpu_scene(&options, wanted.accent);
            self.gpu.built = Some(built);
        }
        let [width, height] = wanted.size;
        let aspect = f64::from(width) / f64::from(height.max(1));
        let camera = self.view_camera(aspect)?;
        self.gpu.declined = self.gpu.decline();
        if self.gpu.declined.is_some() {
            return Ok(false);
        }
        let fisheye = pdfcer_3d_nav::is_fisheye(&camera);
        let lights = lights.as_slice();
        // A fisheye's occlusion is each face's own (`gpu_lens`).
        let effects = if fisheye {
            Effects {
                shadow: FrameShadow::for_model(&camera, &options, &self.bounds, lights)?,
                occlusion: None,
            }
        } else {
            Effects::new(&camera, &options, &self.bounds, lights, wanted.size)?
        };
        let mut frame_lights = FrameLights::for_model(&camera, &options, lights)?;
        let casters = self.casters(&camera, &options, lights, effects.shadow)?;
        let occlusion = effects.occlusion.is_some() || (fisheye && options.ambient_occlusion);
        if let Some(part) = self.refused_part(&casters, occlusion, fisheye) {
            self.gpu.declined = Some(ProcessorReason::TurnedOff(part));
            return Ok(false);
        }
        if let Some(lamps) = &casters.lamps {
            frame_lights.use_lamp_shadows(lamps);
        }
        let background = wanted.background.to_normalized_gamma_f32();
        let (view, lens, line_uniforms) =
            self.frame_view(&camera, &frame_lights, &options, (wanted.size, background))?;
        let bounce = self.frame_bounce(&metered, &wanted, camera);
        let mut uniforms = frame_uniforms(view, &frame_lights, &casters);
        uniforms.extend(super::gpu_bounce::uniforms(bounce.as_deref()));
        let (tile_uniforms, lamp_tiles, tiles_trace) = lamp_tiles(&frame_lights.tiles);
        uniforms.extend(tile_uniforms);
        let emissive = self.gpu.facts.emissive;
        let repeat = if emissive > 0.0 {
            Some((u::repeat_uniforms(&camera, &options)?, emissive))
        } else {
            None
        };
        let head = self.trace_head(&wanted, Ok(&camera), &metered)
            + &casters.trace()
            + &super::gpu_bounce::trace(bounce.as_deref(), &self.gpu.bounce)
            + &tiles_trace;
        let mut shared = lock(&self.gpu.shared);
        shared.uniforms = uniforms;
        shared.line_uniforms = line_uniforms;
        shared.lens = lens;
        shared.light_table = frame_lights.light_table();
        shared.bounce = bounce;
        shared.lamp_tiles = lamp_tiles;
        shared.set_casters(casters);
        shared.occlusion = effects.occlusion;
        shared.repeat = repeat;
        shared.prepass = wanted.look.extras.skip_hidden;
        shared.background = background;
        shared.trace = pdfcer_gui_base::diag::enabled().then_some(head);
        shared.drawn = false;
        Ok(true)
    }

    /// The first part this frame draws that the card is switched off for.
    fn refused_part(&self, casters: &Casters, occlusion: bool, fisheye: bool) -> Option<CardPart> {
        self.gpu.card.refused(|part| match part {
            CardPart::Shadows => casters.shadow.is_some() || casters.extra.is_some(),
            CardPart::LampShadows => casters.lamps.is_some(),
            CardPart::SeeThrough => casters.veil.is_some(),
            CardPart::Occlusion => occlusion,
            CardPart::Fisheye => fisheye,
            CardPart::Glow => self.gpu.facts.emissive > 0.0,
            CardPart::Lines => {
                self.gpu.facts.point_size.is_some() || lock(&self.gpu.shared).segments > 0
            }
        })
    }

    /// The camera's uniforms for the faces, the fisheye's faces when it is
    /// one (the faces' cameras then carry the view), and the line and point
    /// programs' uniforms, for a `size` picture over `background`.
    fn frame_view(
        &self,
        camera: &Camera,
        lights: &FrameLights,
        options: &ModelRenderOptions,
        (size, background): ([u32; 2], [f32; 4]),
    ) -> Result<(u::Uniforms, Option<LensPlan>, u::Uniforms), RenderError> {
        let lines = &self.gpu.facts.lines;
        if pdfcer_3d_nav::is_fisheye(camera) {
            let (plan, lens) =
                super::gpu_lens::plan(camera, lights, options, &self.bounds, (size, background))?;
            let lines = super::gpu_lens::line_uniforms(camera, &lens, &self.bounds, lines)?;
            return Ok((Vec::new(), Some(plan), lines));
        }
        let aspect = f64::from(size[0]) / f64::from(size[1].max(1));
        let view = u::camera_uniforms(camera, lights, aspect, &self.bounds)?;
        let mut all = view.clone();
        all.extend(lines.iter().cloned());
        Ok((view, None, all))
    }

    /// The frame's shadow casters past the key light's `shadow`: further
    /// directional lights only beside it, lamps on their own, and the
    /// see-through ranges when a translucent draw casts.
    fn casters(
        &self,
        camera: &Camera,
        options: &ModelRenderOptions,
        lights: &[ModelLight],
        shadow: Option<FrameShadow>,
    ) -> Result<Casters, RenderError> {
        let extra = match shadow {
            Some(_) => FrameExtraShadows::for_model(camera, options, &self.bounds, lights)?,
            None => None,
        };
        // Last frame's casters keep their slots while they rank near the
        // top, so walking past a crowd of lamps does not flicker shadows.
        let previous = lock(&self.gpu.shared).lamps;
        let lamps = FrameLampShadows::for_model_after(
            camera,
            options,
            &self.bounds,
            lights,
            previous.as_ref(),
        )?;
        let casting = (shadow.is_some() || lamps.is_some()) && self.gpu.facts.translucent;
        Ok(Casters {
            shadow,
            extra,
            lamps,
            keep: options.shadow_alpha.solid_range().filter(|_| casting),
            veil: options.shadow_alpha.veil_range().filter(|_| casting),
        })
    }

    /// The frame's bounce light, building it off the frame loop when what
    /// it depends on changed.
    fn frame_bounce(
        &mut self,
        options: &ModelRenderOptions,
        wanted: &Rendered,
        camera: Camera,
    ) -> Option<Arc<FrameBounce>> {
        let key =
            super::gpu_bounce::key(options, wanted.look.exposure, wanted.parts, wanted.accent);
        let Self {
            gpu, parts, model, ..
        } = self;
        let accent = wanted.accent.to_array();
        gpu.bounce.for_frame(key, camera, || {
            let prepared = gpu
                .prepared
                .get_or_insert_with(|| Arc::new(PreparedModel::new(&model.drawn)))
                .clone();
            let painted = parts.painted(&mut model.drawn, Some(accent), |m| m.clone());
            (painted, prepared)
        })
    }

    /// What a light reading is worked out from: the model painted for the
    /// parts' state, with nothing highlighted, and its prepared form.
    pub(super) fn meter_inputs(&mut self) -> (AssembledModel, Arc<PreparedModel>) {
        let prepared = self
            .gpu
            .prepared
            .get_or_insert_with(|| Arc::new(PreparedModel::new(&self.model.drawn)))
            .clone();
        let painted = self
            .parts
            .painted(&mut self.model.drawn, None, |model| model.clone());
        (painted, prepared)
    }

    /// Rebuild the draws from the model painted for the parts' state.
    fn gpu_scene(&mut self, options: &ModelRenderOptions, accent: egui::Color32) {
        let pictures = self
            .gpu
            .prepared
            .is_none()
            .then(|| owned_pictures(&self.model.drawn));
        let prepared = self
            .gpu
            .prepared
            .get_or_insert_with(|| Arc::new(PreparedModel::new(&self.model.drawn)));
        let data = self
            .parts
            .painted(&mut self.model.drawn, Some(accent.to_array()), |model| {
                prepared.draw_data(model, options)
            });
        self.gpu.facts = Facts {
            translucent: data.draws.iter().any(|d| d.translucent),
            emissive: data.emissive,
            point_size: (!data.points.is_empty()).then_some(data.point_size),
            lines: u::line_uniforms(&data),
        };
        let draws = self.gpu_draws(&data);
        let mut shared = lock(&self.gpu.shared);
        shared.draws = draws;
        shared.segments = (data.lines.len() / (2 * pdfcer_3d::LINE_VERTEX_FLOATS)) as i32;
        shared.points = (data.points.len() / pdfcer_3d::LINE_VERTEX_FLOATS) as i32;
        shared.overlay_upload = Some([data.lines, data.points]);
        shared.upload = Some((data.vertices, pictures));
    }

    /// The mesh's draws for `data`, each with its own uniforms.
    fn gpu_draws(&self, data: &DrawData) -> Vec<Draw> {
        let textures = &self.model.drawn.textures;
        data.draws
            .iter()
            .map(|d| {
                let picture = d.texture.filter(|&t| t < textures.len());
                let (function, blend) = picture
                    .and_then(|t| textures.get(t))
                    .map_or((0, [0.0; 4]), |t| t.function.shader_code());
                Draw {
                    first: d.first as i32,
                    count: d.count as i32,
                    picture,
                    translucent: d.translucent,
                    uniforms: [
                        ("u_colour", Value::Vec4(d.colour)),
                        ("u_textured", Value::Int(i32::from(picture.is_some()))),
                        ("u_function", Value::Int(function)),
                        ("u_blend_colour", Value::Vec4(blend)),
                    ]
                    .into_iter()
                    .chain(u::finish_uniforms(d.finish.as_ref()))
                    .collect(),
                }
            })
            .collect()
    }
}

/// The frame's lamp-tile uniforms and table ([`u::lamp_tiles`]) and the
/// render trace's fields for them: the tiles drawn with, 0 when the shader
/// visits every lamp, and the lamps a tile lists at most.
fn lamp_tiles(
    tiles: &pdfcer_3d::LampTiles,
) -> (u::Uniforms, Option<pdfcer_3d::FloatTexture>, String) {
    let (uniforms, table) = u::lamp_tiles(tiles);
    let count = if table.is_some() {
        tiles.lists.len()
    } else {
        0
    };
    let most = tiles.lists.iter().map(Vec::len).max().unwrap_or(0);
    // ui-text-exempt: diagnostic trace, never displayed
    let trace = format!(" lamp-tiles={count} lamp-tile-most={most}");
    (uniforms, table, trace)
}

impl Casters {
    /// The render trace's fields for the card's casters.
    fn trace(&self) -> String {
        let extra = self.extra.map_or(0, |e| e.count);
        let lamps = self
            .lamps
            .map_or(0, |l| l.far.iter().filter(|&&f| f > 0.0).count());
        let veil = u8::from(self.veil.is_some());
        format!(
            // ui-text-exempt: diagnostic trace, never displayed
            " gpu-extra={extra} gpu-lamps={lamps} gpu-veil={veil}"
        )
    }
}

impl Shared {
    /// Take the frame's casters, marking the maps whose inputs changed.
    fn set_casters(&mut self, c: Casters) {
        let directional = (self.shadow, self.extra, self.keep, self.veil);
        self.directional_redraw |= directional != (c.shadow, c.extra, c.keep, c.veil);
        let lamp = (self.lamps, self.keep, self.veil);
        self.lamp_redraw |= lamp != (c.lamps, c.keep, c.veil);
        self.shadow = c.shadow;
        self.extra = c.extra;
        self.lamps = c.lamps;
        self.keep = c.keep;
        self.veil = c.veil;
    }
}

/// The frame's uniforms: `view`, then the lights, the shadow casters and the
/// see-through ranges.
fn frame_uniforms(view: u::Uniforms, lights: &FrameLights, casters: &Casters) -> u::Uniforms {
    let mut uniforms = view;
    uniforms.extend(u::light_uniforms(lights));
    uniforms.extend(u::shadow_uniforms(casters.shadow.as_ref()));
    uniforms.extend(u::extra_uniforms(casters.extra.as_ref()));
    uniforms.extend(u::lamp_uniforms(casters.lamps.as_ref()));
    let veiled = casters.veil.is_some();
    uniforms.extend(u::veil_uniforms(
        veiled && casters.shadow.is_some(),
        veiled && casters.lamps.is_some(),
    ));
    uniforms
}

/// Every texture of `model`, copied for the upload.
fn owned_pictures(model: &AssembledModel) -> Vec<Owned> {
    let wrap = |w: TextureWrap| match w {
        TextureWrap::Clamp => Wrap::Clamp,
        TextureWrap::MirroredRepeat => Wrap::Mirrored,
        _ => Wrap::Repeat,
    };
    model
        .textures
        .iter()
        .map(|t| Owned {
            width: t.width,
            height: t.height,
            rgba: t.rgba.clone(),
            wrap: t.wrap.map(wrap),
        })
        .collect()
}

pub(super) fn lock(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
