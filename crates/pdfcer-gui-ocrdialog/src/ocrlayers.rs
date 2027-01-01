//! # `ocrlayers` — OCR text layers pdfcer wrote: the re-run policy
//! and File ▸ Remove OCR text
//!
//! The engine marks every layer it writes (`pdfcer_ocr::marker`), so a
//! re-run can replace the old one and a removal can find it. Layers written by
//! other software carry no marker and are never touched.
//!
//! Contract:
//! - [`options`] is what `Action::ApplyOcr` writes with:
//!   `ExistingLayers::Replace`, so a re-run is one copy of every word, the
//!   recogniser's key in the marker, and the dialog's `OcrOutput`. Totals of
//!   the editable output are traced `ocr-layer-output editable= visible=
//!   suspect= images-rewritten=`.
//! - [`recognised_disclosures`] adds one sentence totalling `layers_replaced`
//!   ahead of the engine's per-page lines, and traces
//!   `ocr-layer-structure lines= blocks= structure=`: the reading structure
//!   the writer laid the words out in, and whether the engine reported it or
//!   pdfcer inferred it from the word boxes.
//! - [`apply`] is `Action::ApplyOcr`: the words written on the layer
//!   (optional-content group) named [`t::group_name`], so they are a Layers
//!   panel row; the layer is reused, or made in the same undo step. Blocks a
//!   layout model read from a region (`OcrBlock::region`) other than body
//!   text go on a layer per region group, [`t::region_group_name`], nested in
//!   it, reused or made the same way.
//! - [`remove`] is `Action::RemoveOcrLayers`: every marked layer the
//!   page and engine filters name comes off, and each layer (group) that
//!   leaves with nothing on it is deleted, as ONE undo entry
//!   (`CommandKind::RemoveOcrLayer`), through the application's funnel
//!   ([`Funnel`]).
//! - Editable layers (`OcrLayerRef::editable`) never come off: their words
//!   are no longer in the scan. Remove leaves them, says so, and traces
//!   `remove-ocr-layers-editable-left n=`; when nothing else matched it is
//!   refused.
//! - `LayerPresent`, `LayerNotFound`, `EditableLayerPresent`,
//!   `ImageEncodeFailed` and "none found" reach the status bar as
//!   [`crate::text::ocr::OcrLayerRefusal`] sentences.
//! - [`WriteError`] and [`RemoveError`] are the refusals; the application
//!   implements its encryption test on them.

use pdfcer_attach::layer_edit::{LayerContentPolicy, LayerEdit};
use pdfcer_core::edit::EditSession;
use pdfcer_edit_error::EditError;
use pdfcer_model::object::ObjId;
use pdfcer_ocr::editable::OcrOutput;
use pdfcer_ocr::layer::OcrPageLayer;
use pdfcer_ocr::layer::{ExistingLayers, OcrLayerError, OcrLayerOptions, OcrLayerReport};
use pdfcer_ocr::layout::{LayoutClass, RegionGroup};
use pdfcer_ocr::marker::OcrLayerRef;
use pdfcer_ocr::{OcrPage, OcrStructureSource};
use pdfcer_session::kind::CommandKind;

use crate::funnel::Funnel;
use crate::text::ocr::{self as t, OcrLayerRefusal};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::layerorder as order;
use pdfcer_gui_base::opendoc::OpenDoc;

/// The options a recognition by `engine` is applied with.
fn options(engine: &str, output: OcrOutput) -> OcrLayerOptions {
    OcrLayerOptions::new()
        .with_existing(ExistingLayers::Replace)
        .with_engine(engine)
        .with_output(output)
}

/// Why a recognition was not applied.
pub enum WriteError {
    Group(EditError),
    Layer(OcrLayerError),
}

impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Group(e) => write!(f, "{e}"),
            Self::Layer(e) => write!(f, "{e}"),
        }
    }
}

/// `Action::ApplyOcr`: the run's words written on the
/// [`t::group_name`] layer, made when the document has none, as one undo step.
pub fn apply(
    doc: &mut OpenDoc,
    funnel: Funnel<WriteError>,
    pages: &[(usize, OcrPage)],
    engine: &str,
    output: OcrOutput,
) {
    let first = pages.first().map_or(0, |(index, _)| *index);
    funnel.run(doc, "ocr-layer", first, pages.len(), |session| {
        write(session, pages, engine, output, funnel.decline).inspect_err(|e| {
            if matches!(e, WriteError::Group(EditError::LayerDataNotEditable { .. })) {
                (funnel.decline)(Declined::OcrLayer(OcrLayerRefusal::LayerListNotEditable));
            }
        })
    });
}

fn write(
    session: &mut EditSession,
    pages: &[(usize, OcrPage)],
    engine: &str,
    output: OcrOutput,
    decline: fn(Declined),
) -> Result<Vec<String>, WriteError> {
    let layers: Vec<OcrPageLayer<'_>> = pages
        .iter()
        .map(|(index, recognised)| OcrPageLayer {
            page_index: *index,
            recognised,
        })
        .collect();
    // Every group this write made is one undo entry, folded with the write.
    let mut made = 0;
    let mut main_made = find_group(session, t::group_name()).is_none();
    let mut group = group_named(session, t::group_name(), &mut made)?;
    let (regions, fresh) = region_groups(session, pages, &mut made)?;
    let with = |group| {
        regions
            .iter()
            .fold(options(engine, output).on_layer(group), |o, (r, id)| {
                o.on_region_layer(*r, *id)
            })
    };
    let mut written = session.text_mut().add_ocr_layer(&layers, &with(group));
    // A same-named group outside `/OCGs` is not a layer the writer accepts.
    if !main_made && matches!(written, Err(OcrLayerError::NotALayerGroup { .. })) {
        group = make_group(session, t::group_name(), &mut made)?;
        main_made = true;
        written = session.text_mut().add_ocr_layer(&layers, &with(group));
    }
    let reports = match written {
        Ok(reports) => reports,
        Err(e) => {
            for _ in 0..made {
                session.history_mut().undo();
            }
            word_refusal(&e, decline);
            return Err(WriteError::Layer(e));
        }
    };
    let nested = nest(session, group, &fresh);
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace(|| format!("ocr-layer-nested n={nested} of={}", fresh.len()));
    let folded = made + 1 + nested;
    if folded > 1
        && !session
            .history_mut()
            .coalesce_last(folded, CommandKind::AddOcrLayer)
    {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        crate::diag::trace(|| format!("ocr-layer-unfolded n={folded}"));
    }
    trace_groups(group, main_made, made, &regions);
    let mut out = recognised_disclosures(&reports);
    if !regions.is_empty() {
        let names: Vec<String> = regions
            .iter()
            .map(|(r, _)| t::region_group_name(*r))
            .collect();
        out.insert(0, t::regions_layered(&names));
    }
    if main_made {
        out.insert(0, t::group_made());
    }
    Ok(out)
}

/// `ocr-layer-group id= made=<bool> groups-made=<n>` (whether the
/// recognised-text layer was made; how many layers this write made) and
/// `ocr-layer-regions groups=<group:id,…>`.
fn trace_groups(group: ObjId, main_made: bool, made: usize, regions: &[(RegionGroup, ObjId)]) {
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace(|| {
        format!(
            "ocr-layer-group id={}_{} made={main_made} groups-made={made}",
            group.num, group.generation
        )
    });
    let listed: Vec<String> = regions
        .iter()
        .map(|(r, id)| format!("{}:{}_{}", r.as_str(), id.num, id.generation))
        .collect();
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace(|| format!("ocr-layer-regions groups={}", listed.join(",")));
}

/// Puts each layer in `fresh` under `main` in the Layers panel, last among its
/// sublayers; returns how many moved (one undo entry each). A layer the
/// operator already has is left where he put it. A move the engine declines
/// leaves that layer at the top level, traced `ocr-layer-unnested`.
fn nest(session: &mut EditSession, main: ObjId, fresh: &[ObjId]) -> usize {
    let mut moved = 0;
    for id in fresh {
        let tree = order::tree(&pdfcer_core::layers::read_layers(&session.view()).order);
        let (Some(from), Some(parent)) = (
            order::path_of_layer(&tree, *id),
            order::path_of_layer(&tree, main),
        ) else {
            continue;
        };
        let index = order::node_at(&tree, &parent).map_or(0, |n| n.children.len());
        let m = order::Move {
            from,
            parent,
            index,
        };
        let order::Resolved::Engine { parent, index } = order::engine_move(&tree, &m) else {
            continue;
        };
        match session
            .layers_mut()
            .move_layer_node(&m.from, &parent, index)
        {
            Ok(_) => moved += 1,
            Err(e) => {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                crate::diag::trace(|| {
                    format!("ocr-layer-unnested id={}_{} why={e}", id.num, id.generation)
                });
            }
        }
    }
    moved
}

/// Each region group's layer.
type RegionLayers = Vec<(RegionGroup, ObjId)>;

/// The layer for every region group other than body text that any block of
/// the run was read from, found by [`t::region_group_name`] or made; and the
/// ones this call made.
fn region_groups(
    session: &mut EditSession,
    pages: &[(usize, OcrPage)],
    made: &mut usize,
) -> Result<(RegionLayers, Vec<ObjId>), WriteError> {
    let mut present: Vec<RegionGroup> = pages
        .iter()
        .flat_map(|(_, page)| page.blocks.iter())
        .filter_map(|b| b.region.map(LayoutClass::group))
        .filter(|g| *g != RegionGroup::Text)
        .collect();
    present.sort_unstable();
    present.dedup();
    let mut groups = Vec::new();
    let mut fresh = Vec::new();
    for r in present {
        let before = *made;
        let id = group_named(session, &t::region_group_name(r), made)?;
        if *made > before {
            fresh.push(id);
        }
        groups.push((r, id));
    }
    Ok((groups, fresh))
}

/// The first layer named `name`, if any.
fn find_group(session: &EditSession, name: &str) -> Option<ObjId> {
    pdfcer_core::layers::read_layers(&session.view())
        .layers
        .into_iter()
        .find(|l| l.name == name)
        .map(|l| l.id)
}

/// The layer named `name`, made (and counted in `made`) when there is none.
fn group_named(
    session: &mut EditSession,
    name: &str,
    made: &mut usize,
) -> Result<ObjId, WriteError> {
    match find_group(session, name) {
        Some(id) => Ok(id),
        None => make_group(session, name, made),
    }
}

fn make_group(
    session: &mut EditSession,
    name: &str,
    made: &mut usize,
) -> Result<ObjId, WriteError> {
    let id = session
        .layers_mut()
        .add_layer(name, &LayerEdit::new())
        .map_err(WriteError::Group)?;
    *made += 1;
    Ok(id)
}

/// Every page's engine disclosures, preceded by one run-wide total of the
/// earlier layers the write replaced (none when it replaced nothing).
fn recognised_disclosures(reports: &[OcrLayerReport]) -> Vec<String> {
    let layers: usize = reports.iter().map(|r| r.layers_replaced).sum();
    let pages = reports.iter().filter(|r| r.layers_replaced > 0).count();
    crate::diag::trace(|| {
        let structure = reports
            .iter()
            .map(|r| structure_key(r.structure))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "ocr-layer-structure lines={} blocks={} structure={structure}",
            reports.iter().map(|r| r.lines_written).sum::<usize>(),
            reports.iter().map(|r| r.blocks_written).sum::<usize>(),
        )
    });
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "ocr-layer-output editable={} visible={} suspect={} images-rewritten={}",
            reports.iter().filter(|r| r.editable).count(),
            reports.iter().map(|r| r.words_visible).sum::<usize>(),
            reports.iter().map(|r| r.words_suspect).sum::<usize>(),
            reports
                .iter()
                .map(|r| r.images_rewritten.len())
                .sum::<usize>(),
        )
    });
    let mut out = Vec::new();
    if layers > 0 {
        out.push(t::layers_replaced(layers, pages));
    }
    out.extend(reports.iter().flat_map(OcrLayerReport::disclosures));
    out
}

/// The trace token for where a page's lines and blocks came from.
const fn structure_key(source: OcrStructureSource) -> &'static str {
    match source {
        OcrStructureSource::Reported => "reported",
        OcrStructureSource::BlocksInferred => "blocks-inferred",
        OcrStructureSource::Inferred => "inferred",
        _ => "other",
    }
}

/// Word the refusals this shell can name; the rest take the funnel's generic
/// sentence and keep the engine's words on the trace.
fn word_refusal(error: &OcrLayerError, decline: fn(Declined)) {
    let why = match error {
        OcrLayerError::LayerPresent { .. } => OcrLayerRefusal::AlreadyPresent,
        OcrLayerError::LayerNotFound { .. } => OcrLayerRefusal::LayerGone,
        OcrLayerError::EditableLayerPresent { .. } => OcrLayerRefusal::EditableText,
        OcrLayerError::ImageEncodeFailed => OcrLayerRefusal::ImageNotRewritten,
        _ => return,
    };
    decline(Declined::OcrLayer(why));
}

/// Why a removal run stopped with nothing removed.
pub enum RemoveError {
    PageTree(pdfcer_model::page_tree::PageTreeError),
    Layer(OcrLayerError),
    NoneFound,
    /// Every matching layer is editable output, which cannot come off.
    OnlyEditable,
}

impl std::fmt::Display for RemoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PageTree(e) => write!(f, "{e}"),
            Self::Layer(e) => write!(f, "{e}"),
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::NoneFound => f.write_str("no pdfcer OCR layer in the document"),
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            Self::OnlyEditable => f.write_str("every OCR layer found is editable output"),
        }
    }
}

/// File ▸ Remove OCR text: remove the layers pdfcer wrote on `pages` by
/// `engines` (`None`: no filter), as one undo step.
pub fn remove(
    doc: &mut OpenDoc,
    funnel: Funnel<RemoveError>,
    pages: Option<&[usize]>,
    engines: Option<&[Option<String>]>,
) {
    let decline = funnel.decline;
    funnel.run(doc, "remove-ocr-layers", 0, 0, |session| {
        remove_in(session, pages, engines).inspect_err(|e| match e {
            RemoveError::NoneFound => decline(Declined::OcrLayer(OcrLayerRefusal::NoneFound)),
            RemoveError::OnlyEditable => {
                decline(Declined::OcrLayer(OcrLayerRefusal::EditableText));
            }
            RemoveError::Layer(e) => word_refusal(e, decline),
            RemoveError::PageTree(_) => {}
        })
    });
}

fn remove_in(
    session: &mut EditSession,
    on: Option<&[usize]>,
    by: Option<&[Option<String>]>,
) -> Result<Vec<String>, RemoveError> {
    let (editable, layers) = select(session, on, by)?;
    let mut pages: Vec<usize> = Vec::new();
    let mut emptied: Vec<ObjId> = Vec::new();
    let mut removed = 0usize;
    let mut failure = None;
    for layer in &layers {
        match session.text_mut().remove_ocr_layer(layer) {
            Ok(removal) => {
                removed += 1;
                if let Some(group) = removal.optional_content.filter(|_| removal.group_emptied)
                    && !emptied.contains(&group)
                {
                    emptied.push(group);
                }
                if !pages.contains(&layer.page_index) {
                    pages.push(layer.page_index);
                }
            }
            // Nothing committed yet: an ordinary refusal.
            Err(e) if removed == 0 => return Err(RemoveError::Layer(e)),
            Err(e) => {
                failure = Some(e);
                break;
            }
        }
    }
    let mut groups = delete_groups(session, &emptied);
    groups.extend(delete_empty_regions(session));
    // Committed commands must reach the epoch bump, so a partial run is an
    // `Ok` that says what stayed. The fold is checked; a `false` leaves the
    // removals applied as separate undo steps.
    if !session
        .history_mut()
        .coalesce_last(removed + groups.len(), CommandKind::RemoveOcrLayer)
    {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("remove-ocr-layers-unfolded n={removed}")
        });
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "remove-ocr-layers-applied removed={removed} pages={} groups-deleted={}",
            pages.len(),
            groups.len()
        )
    });
    let mut out = vec![match failure {
        None => t::layers_removed(removed, pages.len()),
        Some(e) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "remove-ocr-layers-partial removed={removed} of={} why={e}",
                    layers.len()
                )
            });
            t::layers_removed_partly(removed, layers.len())
        }
    }];
    if !groups.is_empty() {
        out.push(t::groups_deleted(&groups));
    }
    if editable > 0 {
        out.push(t::editable_left(editable));
    }
    Ok(out)
}

/// The layers `on`/`by` match that can be removed, and how many pages carry a
/// matched editable layer, which is never removed: its words were taken out of
/// the scan, so the layer is the page's only copy of them.
fn select(
    session: &EditSession,
    on: Option<&[usize]>,
    by: Option<&[Option<String>]>,
) -> Result<(usize, Vec<OcrLayerRef>), RemoveError> {
    let (editable, layers): (Vec<_>, Vec<_>) = session
        .text()
        .find_ocr_layers()
        .map_err(RemoveError::PageTree)?
        .into_iter()
        .filter(|l| on.is_none_or(|p| p.contains(&l.page_index)))
        .filter(|l| by.is_none_or(|e| e.contains(&l.engine)))
        .partition(|l| l.editable);
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace(|| format!("remove-ocr-layers-editable-left n={}", editable.len()));
    if layers.is_empty() {
        return Err(if editable.is_empty() {
            RemoveError::NoneFound
        } else {
            RemoveError::OnlyEditable
        });
    }
    let mut pages: Vec<usize> = editable.iter().map(|l| l.page_index).collect();
    pages.sort_unstable();
    pages.dedup();
    Ok((pages.len(), layers))
}

/// Delete each layer the removal left with nothing on it, returning the names
/// of those deleted. A refusal leaves that layer, traced.
/// Deletes every region layer ([`t::is_region_group_name`]) the removal left
/// with no content, returning their names. The engine's removal outcome names
/// only the main group (G173), so each is deleted on trial: a deletion that
/// had to unwrap a section, an annotation or an XObject was not empty and is
/// undone. Content the engine cannot decode refuses the deletion outright.
fn delete_empty_regions(session: &mut EditSession) -> Vec<String> {
    let regions: Vec<_> = pdfcer_core::layers::read_layers(&session.view())
        .layers
        .into_iter()
        .filter(|l| t::is_region_group_name(&l.name))
        .collect();
    let mut deleted = Vec::new();
    for layer in regions {
        match session
            .layers_mut()
            .delete_layer(layer.id, LayerContentPolicy::KeepUnlayered)
        {
            Ok(o) if o.sections + o.annotations + o.xobjects == 0 => {
                if o.changed {
                    deleted.push(layer.name);
                }
            }
            Ok(o) => {
                if o.changed {
                    session.history_mut().undo();
                }
            }
            Err(_) => {}
        }
    }
    deleted
}

fn delete_groups(session: &mut EditSession, emptied: &[ObjId]) -> Vec<String> {
    let names = pdfcer_core::layers::read_layers(&session.view()).layers;
    let mut deleted = Vec::new();
    for &group in emptied {
        let name = names
            .iter()
            .find(|l| l.id == group)
            .map_or_else(String::new, |l| l.name.clone());
        match session
            .layers_mut()
            .delete_layer(group, LayerContentPolicy::KeepUnlayered)
        {
            Ok(_) => deleted.push(name),
            Err(e) => crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "remove-ocr-layers-group-kept id={}_{} why={e}",
                    group.num, group.generation
                )
            }),
        }
    }
    deleted
}
