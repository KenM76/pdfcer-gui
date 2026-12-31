//! A 3D model's data assembled into meshes the viewer draws.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-modelfile/assembly.md`.

use pdfcer_gui_base::text::panels::models as t;

/// What [`mesh_bytes`] decoded.
pub struct Meshed {
    pub bytes: Vec<u8>,
    pub meshes: usize,
    pub triangles: usize,
    pub skipped: usize,
    pub best_fit: usize,
    pub placed: bool,
}

/// A PRC model's triangles, each part placed where its assembly puts it.
pub struct Assembled {
    /// The engine's placed model: its meshes (one per placed part, or one
    /// per colour of a part), their colours and textures, drawn whole by
    /// `pdfcer_3d::render_model`.
    pub drawn: pdfcer_3d::AssembledModel,
    pub triangles: usize,
    /// Tessellations pdfcer does not draw: markups and compressed meshes it
    /// could not rebuild. Wires are drawn, as lines.
    pub skipped: usize,
    /// Compressed meshes only a best-fit search rebuilt: another shape could
    /// consume the same stored values.
    pub best_fit: usize,
    /// Placements an assembly's entity references recoloured, read with the
    /// engine's default reach (ISO 14739-1 leaves it open).
    pub overridden: usize,
    /// `false` when the assembly tree could not be read and each mesh is
    /// where its file stores it.
    pub placed: bool,
    /// The annotation's width over height, the aspect a view written into
    /// the file is framed for; set by [`load_view`].
    pub aspect: Option<f64>,
    /// The file's opening view (`default_3d_view`), set by [`load_view`].
    pub opening: Option<pdfcer_threed::ThreeDSavedView>,
    /// Every saved view and the file's default (`saved_3d_views`), set by
    /// [`load_view`].
    pub saved: pdfcer_threed::SavedViews,
    /// The assembly tree (`PrcFile::model_tree`), set by [`load_view`].
    pub tree: Vec<pdfcer_3d::ModelNode>,
    /// Why [`Self::tree`] could not be read, set by [`load_view`].
    pub tree_error: Option<String>,
    /// The PRC bytes it was assembled from, kept by [`load_view`] so the
    /// viewer can assemble them again under another [`Self::fit`].
    pub data: Vec<u8>,
    /// How far the assembly went to draw a compressed mesh the arrays do not
    /// determine; [`pdfcer_3d::AssembledModel`]'s `partial` fields count
    /// what it drew in part.
    pub fit: pdfcer_3d::MeshFit,
    /// The default fit drew nothing, so [`load_view`] opened it in part.
    pub opened_in_part: bool,
}

impl Assembled {
    /// Meshes the model gives neither a colour nor a texture, which draw
    /// grey.
    pub fn uncoloured(&self) -> usize {
        let d = &self.drawn;
        (0..d.meshes.len())
            .filter(|&i| {
                d.colours.get(i).copied().flatten().is_none()
                    && d.mesh_textures.get(i).copied().flatten().is_none()
            })
            .count()
    }
}

/// Why [`assemble`] produced nothing to draw or save.
pub enum Unassembled {
    NotPrc,
    Unreadable(String),
    /// No triangles; `compressed` of the parts were compressed meshes the
    /// engine could not rebuild.
    Empty {
        compressed: usize,
    },
}

/// Decode a PRC model and place and colour its parts with
/// `pdfcer_3d::assemble_with_options`, drawing compressed meshes as far as
/// `fit` allows.
pub fn assemble(data: &[u8], fit: pdfcer_3d::MeshFit) -> Result<Assembled, Unassembled> {
    assemble_as(data, fit, pdfcer_3d::StoredVisibility::Honour)
}

/// [`assemble`], drawing the parts the file stores hidden or suppressed
/// when `stored` is `DrawAll`: the viewer's part list shows and hides them.
pub fn assemble_as(
    data: &[u8],
    fit: pdfcer_3d::MeshFit,
    stored: pdfcer_3d::StoredVisibility,
) -> Result<Assembled, Unassembled> {
    use pdfcer_3d::AssembleError;
    let mut options = pdfcer_3d::AssembleOptions::default();
    options.mesh_fit = fit;
    options.stored_visibility = stored;
    let model = pdfcer_3d::assemble_with_options(data, &options).map_err(|why| match why {
        AssembleError::NotPrc => Unassembled::NotPrc,
        AssembleError::CompressedOnly { count, .. } => Unassembled::Empty { compressed: count },
        AssembleError::NoTriangles => Unassembled::Empty { compressed: 0 },
        other => Unassembled::Unreadable(other.to_string()),
    })?;
    Ok(Assembled {
        skipped: model.markups + model.compressed,
        best_fit: model.best_fit,
        overridden: model.overridden,
        placed: model.unplaced.is_none(),
        triangles: model.triangles,
        drawn: model,
        aspect: None,
        opening: None,
        saved: pdfcer_threed::SavedViews::default(),
        tree: Vec::new(),
        tree_error: None,
        data: Vec::new(),
        fit,
        opened_in_part: false,
    })
}

/// `model` assembled again from its bytes under `fit`, keeping what
/// [`load_view`] read beside the meshes.
pub fn refit(model: &Assembled, fit: pdfcer_3d::MeshFit) -> Result<Assembled, Unassembled> {
    let mut again = assemble_as(&model.data, fit, pdfcer_3d::StoredVisibility::DrawAll)?;
    again.data.clone_from(&model.data);
    again.aspect = model.aspect;
    again.opening.clone_from(&model.opening);
    again.tree.clone_from(&model.tree);
    again.tree_error.clone_from(&model.tree_error);
    Ok(again)
}

/// Decode a PRC model's placed triangle meshes to STL, or OBJ when `obj`.
/// The error is the sentence to show.
pub fn mesh_bytes(data: &[u8], obj: bool) -> Result<Meshed, String> {
    let model = assemble(data, pdfcer_3d::MeshFit::default()).map_err(|why| match why {
        Unassembled::NotPrc => t::mesh_not_prc().to_owned(),
        Unassembled::Unreadable(detail) => t::mesh_unreadable(&detail),
        Unassembled::Empty { compressed } => t::mesh_empty(compressed),
    })?;
    let bytes = if obj {
        pdfcer_3d::to_obj(&model.drawn.meshes).into_bytes()
    } else {
        pdfcer_3d::to_stl(&model.drawn.meshes).map_err(|e| t::mesh_unreadable(&e.to_string()))?
    };
    Ok(Meshed {
        bytes,
        meshes: model.drawn.meshes.len(),
        triangles: model.triangles,
        skipped: model.skipped + model.drawn.wires,
        best_fit: model.best_fit,
        placed: model.placed,
    })
}

/// Re-list `artwork`, read its data and assemble it for the viewer. The
/// error is the sentence to show.
pub fn load_view(
    doc: &pdfcer_gui_base::opendoc::OpenDoc,
    artwork: &pdfcer_threed::ThreeDArtwork,
) -> Result<Assembled, String> {
    if !pdfcer_threed::list_3d_with_notes(&*doc.session)
        .0
        .contains(artwork)
    {
        return Err(t::gone().to_owned());
    }
    let view = doc.session.view();
    let data = pdfcer_threed::extract_3d(&view, artwork)
        .map_err(|e| t::extract_failed(&e.to_string()))?
        .data;
    let mut model = assemble_for_view(&data).map_err(|why| match why {
        Unassembled::NotPrc => t::view_not_prc().to_owned(),
        Unassembled::Unreadable(detail) => t::mesh_unreadable(&detail),
        Unassembled::Empty { compressed } => t::view_empty(compressed),
    })?;
    model.opening = pdfcer_threed::default_3d_view(&view, artwork);
    model.saved = pdfcer_threed::saved_3d_views(&view, artwork);
    model.aspect = annot_aspect(doc, artwork);
    match pdfcer_3d::PrcFile::parse(&data).and_then(|prc| prc.model_tree()) {
        Ok(tree) => model.tree = tree,
        Err(why) => model.tree_error = Some(why.to_string()),
    }
    model.data = data;
    Ok(model)
}

/// [`assemble_as`] with every part drawn, the stored-hidden ones too, at the default fit, or, when that draws nothing because
/// every mesh is compressed, in part, so the viewer has something to show
/// and says how it was drawn.
fn assemble_for_view(data: &[u8]) -> Result<Assembled, Unassembled> {
    use pdfcer_3d::StoredVisibility::DrawAll;
    match assemble_as(data, pdfcer_3d::MeshFit::default(), DrawAll) {
        Err(Unassembled::Empty { compressed }) if compressed > 0 => {
            let mut model = assemble_as(data, pdfcer_3d::MeshFit::Partial, DrawAll)
                .map_err(|_| Unassembled::Empty { compressed })?;
            model.opened_in_part = true;
            Ok(model)
        }
        other => other,
    }
}

/// The annotation's width over height, when its `/Rect` has an area.
fn annot_aspect(
    doc: &pdfcer_gui_base::opendoc::OpenDoc,
    artwork: &pdfcer_threed::ThreeDArtwork,
) -> Option<f64> {
    let page_id = doc.pages.get(artwork.page_index)?.id;
    let id = artwork.annot_id?;
    let rect = pdfcer_annot::annot::page_annotations(&doc.session.graph(), page_id)
        .into_iter()
        .find(|a| a.id == Some(id))?
        .rect?;
    let aspect = rect.width() / rect.height();
    (aspect.is_finite() && aspect > 0.0).then_some(aspect)
}
