# `pdfcer-gui/pdfcer-gui-3d/model3d`

**The 3D model viewer.** Opened by *View…* on a PRC row of the Attachments
panel's 3D models section, or by a click on the model's annotation on the page
in Read or Review (`canvas::models3d`, the same `AttachmentAction::ViewModel`;
Edit selects it instead) (feature `3d`). Holds the placed meshes
(`pdfcer_gui_3d::assembly::Assembled`) and a camera, and shows the engine's
software rendering (`pdfcer_3d::render_model`: each mesh in its own colour or
texture picture, grey where the file gives neither) as a texture.

## Camera

Navigation is the engine's GUI-free crate `pdfcer_3d_nav`; the viewer keeps
only the egui side and the glue to `pdfcer-core`'s saved views
(`pdfcer_gui_3d::model3d::fileview`). `Orbit { yaw, pitch, zoom, pan, perspective,
framed, anchor }` is relative to a fitted view, measured in `Orbit::axes`, a
front and an up: yaw 0, pitch 0 looks along front, yaw turns about up, pitch
looks down from it, clamped to `PITCH_LIMIT` so up never lines up with the
view.

- Named views use the operator's `Upright`: *Up* (`model3d.up`) picks any
  signed axis, *Front looks along* (`model3d.front`) one of the four
  perpendicular to it; items are `<region>.<index in Axis::ALL>`. The default
  is z up, Front along +y, as the engine's `3d-render` treats a model with no
  view of its own. A new up keeps a Front that is still perpendicular, else
  takes the convention for that up (along -z for y up, along +y otherwise).
  A change re-applies the named view last chosen and traces
  `model-view-axes up= front= view=`. Per window; the file's own view keeps
  its own axes.
- Named views, in button order (`fileview::NAMED`, matching `t::view_names`):
  Isometric, Front, Right, Top, Back, as `pdfcer_3d::NamedView` gives them
  to `Orbit::named`. Top looks down at `PITCH_LIMIT`. *Fit* resets zoom and
  pan, drops the file's framing and keeps the side.
- The file's opening view (`pdfcer_core::threed::default_3d_view`: the
  annotation's `/3DV`, else the stream's `/DV`, else its first `/VA`) opens
  as `Orbit::saved` when it carries a `/C2W` camera. `fileview::saved_aim`
  reads it into a `SavedAim`: direction and up from
  `ThreeDSavedView::aim`, position from the matrix's translation, `framed`
  when the aim is `ViewFit::Framed`. Its up is the turning axis, kept even
  when not square to the direction; a view whose two coincide is not
  offered. `framed` holds only for an orthographic view.
- `Orbit::camera(bounds, reach, aspect, frame)` frames the sphere of
  `pdfcer_3d_nav::reach` (the farthest drawn vertex from the box centre; a
  distance past the float range counts as the largest float). While
  `framed` and orthographic, the `ViewFrame` that `fileview::frame` reads from
  the followed view at the picture's aspect moves the camera onto the view's
  own centre and height. Zoom divides the eye's distance (perspective) or
  the view height (orthographic); pan shifts eye and target along the
  image's right and up by `pan × radius`.
- Every drag's pan goes through `navorbit::drag_pan`, which ignores a pan
  that is not finite and holds each part within ±1000 model radii
  (`PAN_LIMIT`); `Orbit::pan` itself has no bound.
- A perspective view whose camera stands inside the model's box opens
  walking from there (`SavedAim::eye_inside`, traced
  `file-view-eye=inside|outside|none`).
- *File's view* (`model3d.view.file`), first in the row and drawn only when
  the file's view carries a camera, returns to `Orbit::saved`. The viewer
  opens there; without one, at Isometric.
- While the file's framing applies, the line under the hint discloses it:
  *Shown from* `SavedViewAim::source`, which names the view and says its
  orthographic scale was read as the bound side spanning 1/scale camera
  units, an interpretation the standard leaves open.

Primary drag turns (0.01 rad a point), secondary or middle drag pans, scroll
over the picture zooms (0.05×–50×).

## Rendering

The picture is rendered at the image area's pixel size, capped at 1600 a side
(the renderer is CPU-bound; its cost grows with area), on the theme's
`extreme_bg_color`. It is re-rendered only when the orbit, the size or the
background changes. A render error replaces the picture with its sentence.

Below the picture: the census, the colour note (naming how many parts are
grey), the textured-part count with one line per texture the engine could
only draw in its base colour (`AssembledModel::texture_notes`, its reason and
part count), the placement note when the assembly tree could not be read, and
the skipped-part count.

## Part list

`pdfcer_gui_3d::model3d::parts`, a resizable left panel inside the window (default
180 pt). `Assembled::tree` is `PrcFile::model_tree` read once at open; on an
error `Assembled::tree_error` holds the engine's sentence and stands in for
the list. One row per node in the engine's order, indented 12 pt per depth:
the name, or *unnamed*; weak when the node is not drawn; a hover note when
the name is borrowed from its prototype or part (`NameSource`); *hidden*,
*suppressed* or *not drawn* as stored, and a count of its markups and
views. The viewer assembles with `StoredVisibility::DrawAll`, so every part is
meshed and `ModelNode::placements` with `AssembledModel::mesh_placements`
say which meshes a node draws. `parts::Visibility` holds the hidden set
(opening on the stored state: every node not `drawn`) and one highlighted
node. Each row has a show box and a selectable name that highlights the part;
its context menu isolates it (keeping its ancestors and descendants), shows
every part, or returns to the stored state. `Visibility::painted` lends the
model a paint for one render: hidden meshes alpha 0 (the renderer skips
them), the highlighted node's in the selection colour with its textures
cleared, restored after. Posters and saved pictures take the hiding, never
the highlight. Nothing is written into the file; the trace is
`model-view-parts-state why= hidden= highlight= version=`.

## Lighting for saved views

Beside *Save views in the file*, a list of the engine's lighting schemes
(`ThreeDLighting`, region `model3d.views_lighting`), unset by default. When
set, every view written carries it (`ThreeDSavedView::with_lighting`).

## Use this view on the page; Save picture…

Below the picture, beside *Close*. *Save picture…* is on every model and
queues `AttachmentAction::SaveModelPicture`, which
`pdfcer_gui_attachments::models::save_picture` writes to a file the operator picks, PNG
or, for a 360° picture, JPEG; the document is not changed. *Use this view on the page* is on a model that
is a `/3D` annotation of its own (`panels::attachments::models::has_own_poster`; a RichMedia asset has
no page picture to replace). The press renders the current orbit through
`render_model` at the last rendered picture's shape, 1200 pixels on the
long side, on the engine's default white (the background the engine's own
poster uses, not the theme's) and queues its RGBA samples as
`AttachmentAction::SetModelPoster`; `pdfcer_gui_attachments::models::set_poster`
builds the image with `ImportedImage::from_rgba8` and applies it as one undo
entry. A render failure replaces the picture with its sentence and queues
nothing. Both buttons draw the same picture (`poster`); `PictureFor` says
where it goes, and *Save picture…* alone encodes it (`Shot::encoded`).

*360° picture* on the Picture tab draws the whole sphere round the view's eye
at one of `sphere::SIZES`, 2:1, for a photo viewer to look around in.
`Camera::levelled_panorama` turns the camera onto the model's up first, keeping its eye
and its heading, because a photo viewer takes the picture's top edge as
straight up. `picture::sphere_jpeg` encodes it with the engine's photo sphere
tag: a PNG cannot carry the tag, and a JPEG has no see-through backdrop, so
*Clear* is greyed while the switch is on. The switch and its size are settings
like the others (`memory`, `settingspage`).

## Save views in the file

Below the picture. Builds Isometric, Front, Right, Top and Back about the
window's *Up* and *Front looks along* (`Orbit::named`), each fitted to the
model through `Camera::fit` at the annotation's aspect (`Assembled::aspect`,
from its `/Rect`; the last picture's shape when the rectangle has no area),
and converts each with `ThreeDSavedView::from_camera`. When the view on screen
is not the named view last chosen it is added as *Custom view*. The view on
screen is the default. Queues `AttachmentAction::SetModelViews`, applied by
`pdfcer_gui_attachments::models::set_views`; traces `model-view-views count= default=`.
A view that cannot be formed queues nothing and shows its sentence.

## Mesh fit

A compressed mesh's arrays can admit more than one shape, or none pdfcer's
traversal reads (`pdfcer_3d::MeshFit`). The drop-down picks how far the
assembly goes: *Best fit* (the engine default), *Exact only*
(`MeshFit::Unique`), *In part* (`MeshFit::Partial`: the triangles decoded
before the arrays stopped fitting) and *Continued* (`MeshFit::Continue`).
Picking one assembles the kept PRC bytes again (`models::refit`), keeps the
camera, and re-frames the bounds. A fit that leaves nothing to draw is not
applied; the window says so. When the default draws nothing because every
mesh is compressed, `load_view` opens the model *In part* and says that too.

Everything past *Exact only* is disclosed below the picture in the engine's
wording (`text::panels::meshfit`): best-fit and partial counts, each reason a
mesh stopped fitting or was left out, and the parts each list names. Nothing is
marked on the picture: a partial mesh renders as a whole one would.

## Settings and defaults

A viewer starts from the `model3d_*` keys in the preferences file, or the
built-in value for a key that is absent. A change stays in that viewer. *Save as
default* writes every setting, replacing the keys (`PrefAction::ModelView`), and
the eye height (`PrefAction::WalkEyeHeight`). *Reset to defaults* takes up the
built-in settings in that viewer and writes nothing. Only the options menu's
tab and the window's size are kept as they change
(`PrefAction::ModelViewMerge`).

The Settings window's 3D viewer page (`settingspage`) edits the same keys from a
table of rows, because the settings live in a viewer that has no model to open
there. Its values are read by the next viewer opened; one already open keeps
its own.

The graphics card's switches (`card`) turn the card off for the whole picture or
part by part. A part turned off declines the card for the picture
(`gpu-declined=turned-off` on `model-view-rendered`) and the processor draws it.

## Lifetime

`DialogsState::model3d`, one at a time; opening another model replaces it,
and changing documents closes it.

## Measure

The ruler glyph on the picture (`measure_tab.rs`) turns the tool on; while on, a
tap picks and a double-click no longer centres. The kind is on the options
menu's fifth tab. Picks needed: linear and perpendicular two, angular and radial
three, comment one (`measure.rs`).

- **A pick** is the ray hit under the pointer, moved to the hit triangle's nearest
  corner when that corner is within a snap reach in points, larger on a phone.
  A miss changes nothing but says so off the canvas.
- **The value** is always `ThreeDMeasurement::value_text` of the engine's builder,
  so the shell computes no number of its own. With one pick left, hovering builds
  a measurement from the hover and shows its value under the pointer. A builder's
  `None` is reported off the canvas as a refusal: a perpendicular between two
  points of one plane has no length, so a flat model refuses every one.
- **The unit** is named only when `ModelUnits::from_cad_file` holds and the unit
  has a word; otherwise the units are empty and a sentence says the value is in
  the model's own units.
- **Keeping** appends to the saved view on show, or the first saved view, through
  `SetViewMeasurements`, one undo entry from `EditSession::set_3d_view_measurements`:
  that view's list changes and nothing else in the file does, so a background,
  section or part visibility survives. Deleting takes the same route. With no saved
  view one is made from the camera through `SetModelViews`; *Save views* still
  replaces every view and carries their measurements across (`carry_measurements`).
- **Reading back.** `sync_saved` re-reads the views each time `OpenDoc::edit_epoch`
  moves, which also covers undo and redo. Without it the viewer's own write looks
  like the file having changed, and the next keep is refused.
- **Drawing** (`measure_paint.rs`) is egui over the picture, in screen space through
  `Camera::pixel_of`, and so is in no saved picture. It is a viewer overlay on the
  saved view's content, in the measurement's own colour where it has one. The live
  viewer never draws the 360 panorama, so no seam logic exists. A measurement's
  `node1`/`node2` hiding is not applied.
- **The readout** is in the viewer's notes; at full screen, which has no footer,
  `measure_card` shows the same at the bottom left.

Regions: `model3d.measure.on`, `model3d.measure`, `model3d.measure.kind.N`,
`model3d.measure.keep`, `model3d.measure.again`, `model3d.measure.delete.N`.

## Trace

- `model-measure-on on=`; `model-measure-pick n= at=x,y,z snapped=`;
  `model-measure-missed`; `model-measure-refused`;
  `model-measure-result kind= value= text=`; `model-measure-preview value=`;
  `model-measure-keep view= count=`; `model-measure-delete index=`;
  `model-measure-saved count=`; `model-measure-drawn count= saved=a|b`.
- `model-view-opened page= parts= uncoloured= triangles= skipped= best-fit= overridden= textured= texture-notes= placed= file-view=`
  — `file-view=1` when it opened on the file's view; `uncoloured` counts
  meshes with neither a colour nor a texture.
- `model-view-parts nodes= hidden= suppressed= borrowed= depths= names= error=`
  — `depths` and `names` are `|`-joined in list order, an unnamed node `-`;
  `error=1` when the tree could not be read.
- `model-view-rendered w= h= yaw= pitch= zoom= perspective= framed= dir= up= covered= chromatic= hues= hash=`
  — `dir` and `up` are the camera's unit look direction and up, `x,y,z`;
  `covered` counts non-background pixels, `hash` is FNV-1a of the RGBA.
  `chromatic` counts pixels whose channel spread is at least 48 (a colour,
  not a grey); `hues` counts the twelve 30-degree hue sectors holding at
  least 1% of them. The viewer is an immediate viewport no screenshot
  reaches, so these are a driven check's only view of its colours.
- `model-view-opened` and `model-view-refit` end with `fit= opened-in-part=
  partial= partial-triangles=drawn/total left-out=`; `model-view-refit` also
  carries `parts= triangles= best-fit=`.
- `model-view-refit-refused fit=` — a fit that would leave nothing to draw.
- `model-view-render-failed error=`
- `model-view-poster w= h= yaw= pitch= bytes=` — a picture made for the page.
- Regions: `model3d.image`, `model3d.view.file`, `model3d.view.0`…`4`, `model3d.fit`,
  `model3d.close`, `model3d.use_on_page`, `model3d.save_picture`, `model3d.parts`,
  `model3d.mesh_fit` and its items `model3d.mesh_fit.0`…`3`.

Driven by `ui-verify` checks `a_3d_model_turns_under_the_pointer` (an
uncoloured model is grey), `a_coloured_3d_model_draws_in_its_own_colours`
, `the_3d_viewers_view_becomes_the_page_picture` and
`the_3d_viewer_saves_its_view_as_a_picture`, and
`the_3d_viewer_opens_on_the_files_view` (the file's view and the way back to
it), `the_3d_viewer_draws_a_texture`, `the_3d_viewer_lists_the_model_tree` and
`the_3d_viewer_draws_a_mesh_in_part`.

## Its own window, and closing with its document

The viewer's host is `independent()`: after its opening hold it is a window
of its own, minimised, restored and raised independently of the document's
window. `trace_owner` reads the operating system's owner
(`native_window::owner_of`, `GetWindow(GW_OWNER)`) and traces
`model-view-owner owned=0|1` on change.

It belongs to the document it was opened from, keyed on that document's
path and serial: a re-read keeps the path, Save As keeps the serial, and
`app::quitting::step_model_close` follows either change through `rebind`
(`model-view-owner-moved path= serial=`). When its document is closed by a
route that did not ask, the viewer closes with it, unasked
(`model-view-closed how=document`).

Closing that document's tab, or the program, asks first; see
`dialogs/close_model.md`. Closing the viewer asks nothing and leaves the
document open.

While another document is on screen its writes into the document (a page
picture, saved views, saved measurements) are refused rather than applied to
the wrong document, with a status message and
`model-view-write-refused reason=other-document picture= views= measurements=`.
A picture saved to a file of its own still goes.

## Seams with the app

The window lives in `pdfcer-gui-3d` as `pdfcer_gui_3d::model3d`; `pdfcer-gui`
re-exports it at `dialogs::model3d` under the `3d` feature. The assembly half
of `pdfcer_gui_attachments::models` (`Assembled`, `Unassembled`, `assemble`,
`assemble_as`, `refit`, `mesh_bytes`, `load_view`) is
`pdfcer_gui_3d::assembly`; placing, saving and re-picturing stay in the app.
The crate cannot see the app, so three things cross as arguments:

- `ModelView::open(owner, artwork, own_poster, model, eye_mm, walk)`: the app
  computes `panels::attachments::models::has_own_poster` and passes it in.
- `model3d::closeask::Closing` is `{Tab, Quit}` only. The app keeps the path
  in `DialogsState::close_pending` and asks with its own
  `dialogs::close_model::Closing { Tab(PathBuf), Quit }`.
- `model3d::set_drafting(ctx, bool)` carries the canvas caret into the viewer's
  `model3d::composing`, so the typing guard exempts keys while the operator
  types on the page.

Traces: `model-close-asked reason=tab|quit owner=`,
`model-close-answered reason= choice=close|cancel`,
`model-view-closed how=document`. Driven by
`closing_the_document_asks_about_its_model_window`.
