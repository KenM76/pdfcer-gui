//! Placing a 3D model on a page, and saving an embedded one's data out to a file.

use pdfcer_import::image_import::ImportedImage;
use pdfcer_threed::{
    ThreeDArtwork, ThreeDFormat, ThreeDMeasurement, ThreeDSavedView, extract_3d, list_3d_with_notes,
};

use pdfcer_gui_base::opendoc::OpenDoc;

use crate::Host;
use crate::text::panels::models as t;

/// Write `artwork`'s data, as stored, to a file the operator picks.
///
/// The row is re-listed first and acted on only if it is still identical, so
/// an edit since the click is refused rather than saving a different model.
pub fn save(doc: &mut OpenDoc, artwork: &ThreeDArtwork, host: &Host) {
    let epoch = doc.edit_epoch;
    let found = if list_3d_with_notes(&*doc.session).0.contains(artwork) {
        extract_3d(&doc.session.view(), artwork).map_err(|e| t::extract_failed(&e.to_string()))
    } else {
        Err(t::gone().to_owned())
    };
    let extracted = match found {
        Ok(extracted) => extracted,
        Err(said) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("model-save-declined page={}", artwork.page_index)
            });
            crate::record_note(epoch, said);
            return;
        }
    };

    let format = extracted.sniffed.as_ref().or(artwork.declared.as_ref());
    let extension = format.map_or("bin", ThreeDFormat::extension);
    let suggested = suggested(doc, artwork, extension);

    let Some(target) = (host.pick_attachment_target)(&suggested) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "model-save-cancelled".to_owned()
        });
        return;
    };

    match std::fs::write(&target, &extracted.data) {
        Ok(()) => {
            let contradicts = extracted.contradicts(artwork.declared.as_ref());
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "model-saved bytes={} ext={extension} contradicts={contradicts}",
                    extracted.data.len()
                )
            });
            let mut notes = vec![t::saved(&target.display().to_string())];
            match (&extracted.sniffed, &artwork.declared) {
                (Some(found), Some(declared)) if contradicts => {
                    notes.push(t::mismatch(&declared.label(), &found.label()));
                }
                (None, _) => notes.push(t::unrecognised().to_owned()),
                _ => {}
            }
            crate::record_edit_disclosure(Some(crate::EditDisclosure { epoch, notes }));
        }
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("model-save-failed kind={:?}", error.kind())
            });
            crate::record_note(epoch, t::save_failed(&error.to_string()));
        }
    }
}

/// Decode `artwork` and write its triangles as STL or OBJ, chosen by the
/// picked file's ending.
#[cfg(feature = "3d")]
pub fn save_mesh(doc: &mut OpenDoc, artwork: &ThreeDArtwork, host: &Host) {
    let epoch = doc.edit_epoch;
    let data = if list_3d_with_notes(&*doc.session).0.contains(artwork) {
        extract_3d(&doc.session.view(), artwork)
            .map(|e| e.data)
            .map_err(|e| t::extract_failed(&e.to_string()))
    } else {
        Err(t::gone().to_owned())
    };
    let suggested = suggested(doc, artwork, "stl");
    let data = match data {
        Ok(data) => data,
        Err(said) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("mesh-save-declined page={}", artwork.page_index)
            });
            crate::record_note(epoch, said);
            return;
        }
    };
    let Some(target) = (host.pick_mesh_target)(&suggested) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "mesh-save-cancelled".to_owned()
        });
        return;
    };
    let obj = target
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("obj"));
    let meshed = match pdfcer_gui_modelfile::assembly::mesh_bytes(&data, obj) {
        Ok(meshed) => meshed,
        Err(said) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                "mesh-save-refused".to_owned()
            });
            crate::record_note(epoch, said);
            return;
        }
    };
    write_mesh(epoch, &target, obj, &meshed);
}

/// Write `meshed` to `target` and disclose what was written, or why not.
#[cfg(feature = "3d")]
fn write_mesh(
    epoch: u64,
    target: &std::path::Path,
    obj: bool,
    meshed: &pdfcer_gui_modelfile::assembly::Meshed,
) {
    match std::fs::write(target, &meshed.bytes) {
        Ok(()) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "mesh-saved obj={obj} bytes={} meshes={} triangles={} skipped={} best-fit={} placed={}",
                    meshed.bytes.len(),
                    meshed.meshes,
                    meshed.triangles,
                    meshed.skipped,
                    meshed.best_fit,
                    meshed.placed
                )
            });
            let mut notes = vec![
                t::mesh_saved(
                    &target.display().to_string(),
                    meshed.meshes,
                    meshed.triangles,
                ),
                if meshed.placed {
                    t::mesh_placed_note()
                } else {
                    t::mesh_placement_note()
                }
                .to_owned(),
            ];
            if meshed.skipped > 0 {
                notes.push(t::mesh_skipped(meshed.skipped));
            }
            if meshed.best_fit > 0 {
                notes.push(t::mesh_best_fit(meshed.best_fit));
            }
            crate::record_edit_disclosure(Some(crate::EditDisclosure { epoch, notes }));
        }
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("mesh-save-failed kind={:?}", error.kind())
            });
            crate::record_note(epoch, t::save_failed(&error.to_string()));
        }
    }
}

/// Without the `3d` feature the button is not drawn, so this is unreachable
/// from the panel.
#[cfg(not(feature = "3d"))]
pub fn save_mesh(_doc: &mut OpenDoc, _artwork: &ThreeDArtwork, _host: &Host) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        "mesh-save-declined reason=built-without-3d".to_owned()
    });
}

/// `<document> - page N model.<extension>`, beside the document.
fn suggested(doc: &OpenDoc, artwork: &ThreeDArtwork, extension: &str) -> std::path::PathBuf {
    let stem = doc
        .path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let mut suggested = doc.path.clone();
    suggested.set_file_name(format!(
        "{}.{extension}",
        t::suggested_stem(&stem, artwork.page_index)
    ));
    suggested
}

/// Write `bytes`, a picture the 3D viewer drew of `artwork`, to a file the
/// operator picks: a JPEG when it is a 360° picture, else a PNG. The document
/// is not changed.
pub fn save_picture(
    doc: &mut OpenDoc,
    artwork: &ThreeDArtwork,
    bytes: &[u8],
    sphere: bool,
    host: &Host,
) {
    let epoch = doc.edit_epoch;
    let suggested = suggested(doc, artwork, if sphere { "jpg" } else { "png" });
    let Some(target) = (host.pick_picture_target)(&suggested, sphere) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "model-picture-cancelled".to_owned()
        });
        return;
    };
    match std::fs::write(&target, bytes) {
        Ok(()) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "model-picture-saved bytes={} sphere={}",
                    bytes.len(),
                    u8::from(sphere)
                )
            });
            crate::record_note(epoch, t::picture_saved(&target.display().to_string()));
        }
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("model-picture-failed kind={:?}", error.kind())
            });
            crate::record_note(epoch, t::save_failed(&error.to_string()));
        }
    }
}

/// Pick a picture file and make it the page picture of `artwork`.
pub fn pick_poster(doc: &mut OpenDoc, artwork: &ThreeDArtwork, host: &Host) {
    let Some(source) = (host.pick_image_source)(crate::text::images::window_title()) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "model-poster-cancelled".to_owned()
        });
        return;
    };
    match std::fs::read(&source) {
        Ok(picture) => {
            let image = pdfcer_import::image_import::import(&picture).map_err(|e| e.to_string());
            set_poster(doc, artwork, image, host);
        }
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "model-poster-declined reason=unreadable kind={:?}",
                    error.kind()
                )
            });
            crate::record_note(doc.edit_epoch, t::poster_unreadable(&error.to_string()));
        }
    }
}

/// Replace the page picture of `artwork` with `picture`, fitted inside its
/// rectangle: one undo entry. Refused, with a sentence, when the model moved
/// or the picture could not be built (`Err` carries the engine's reason).
pub fn set_poster(
    doc: &mut OpenDoc,
    artwork: &ThreeDArtwork,
    picture: Result<ImportedImage, String>,
    host: &Host,
) {
    let page = artwork.page_index;
    let listed = list_3d_with_notes(&*doc.session).0.contains(artwork);
    let target = artwork.annot_id.filter(|_| listed);
    let ready = match (target, picture) {
        (Some(annot), Ok(image)) => Ok((annot, image)),
        (None, _) => Err(("moved", t::poster_not_set().to_owned())),
        (Some(_), Err(error)) => Err(("picture", t::poster_unreadable(&error))),
    };
    let (annot, image) = match ready {
        Ok(ready) => ready,
        Err((reason, said)) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("model-poster-declined page={page} reason={reason}")
            });
            crate::record_note(doc.edit_epoch, said);
            return;
        }
    };
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "model-poster-requested page={page} annot={} w={} h={} image={}",
            annot.num,
            image.width,
            image.height,
            pdfcer_gui_base::picture::samples_route(&image)
        )
    });
    host.edit.run(doc, "set-3d-poster", page, 1, |session| {
        session
            .annotations_mut()
            .three_d()
            .set_3d_poster(page, annot, &image)
            .map(|_| vec![t::poster_set(page)])
    });
}

/// Give saved view `view_index` of `artwork` these measurements: one undo entry
/// that touches nothing else. Refused, with a sentence, when the model moved
/// since the viewer opened.
pub fn set_view_measurements(
    doc: &mut OpenDoc,
    artwork: &ThreeDArtwork,
    view_index: usize,
    measurements: &[ThreeDMeasurement],
    said: Vec<String>,
    host: &Host,
) {
    let page = artwork.page_index;
    let Some(annot) = artwork.annot_id.filter(|_| still_listed(doc, artwork)) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("model-views-declined page={page} reason=moved")
        });
        crate::record_note(doc.edit_epoch, t::views_not_set().to_owned());
        return;
    };
    host.edit.run(doc, "set-3d-view-measures", page, 1, |session| {
        session
            .annotations_mut().three_d().set_3d_view_measurements(page, annot, view_index, measurements)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "model-view-measures-set page={page} view={view_index} before={} after={} unread={} written={}",
                        outcome.measurements_before,
                        outcome.measurements_after,
                        outcome.unread_entries_kept,
                        u8::from(outcome.written.is_some())
                    )
                });
                let mut notes = said;
                notes.extend(outcome.disclosures);
                notes
            })
    });
}

/// Write `views` into `artwork`'s 3D stream, opening on `default`: one undo
/// entry, replacing the views it held. Refused, with a sentence, when the
/// model moved since the viewer opened.
pub fn set_views(
    doc: &mut OpenDoc,
    artwork: &ThreeDArtwork,
    views: &[ThreeDSavedView],
    default: usize,
    said: Vec<String>,
    host: &Host,
) {
    let page = artwork.page_index;
    let Some(annot) = artwork.annot_id.filter(|_| still_listed(doc, artwork)) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("model-views-declined page={page} reason=moved")
        });
        crate::record_note(doc.edit_epoch, t::views_not_set().to_owned());
        return;
    };
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "model-views-requested page={page} annot={} views={} default={default} before={}",
            annot.num,
            views.len(),
            artwork.view_count
        )
    });
    host.edit.run(doc, "set-3d-views", page, 1, |session| {
        session
            .annotations_mut()
            .three_d()
            .set_3d_views(page, annot, views, Some(default))
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "model-views-set page={page} before={} after={} default={} shared={}",
                        outcome.views_before,
                        outcome.views_after,
                        outcome
                            .default
                            .map_or_else(|| "none".to_owned(), |d| d.to_string()),
                        u8::from(outcome.shared_stream)
                    )
                });
                let mut notes = said;
                if notes.is_empty() {
                    notes.push(t::views_set(
                        page,
                        outcome.views_after,
                        outcome.views_before,
                    ));
                }
                notes.extend(outcome.disclosures);
                notes
            })
    });
}

/// `artwork` is still listed as the same model in the same place. Its view
/// count and poster are not compared: the viewer's own writes change them,
/// and a second write from the same viewer is the same model.
fn still_listed(doc: &OpenDoc, artwork: &ThreeDArtwork) -> bool {
    list_3d_with_notes(&*doc.session).0.iter().any(|row| {
        row.page_index == artwork.page_index
            && row.annot_id == artwork.annot_id
            && row.stream_id == artwork.stream_id
            && row.source == artwork.source
    })
}

#[cfg(test)]
mod tests {
    use pdfcer_core::edit::EditSession;
    use pdfcer_model::page_tree::Rect;
    use pdfcer_threed::{ThreeDFormat, ThreeDSpec, extract_3d, list_3d_with_notes};
    use pdfcer_vector::markup_options::MarkupOptions;

    /// **A model put in is listed once and reads back byte for byte** — the
    /// pair the section and the save verb rely on.
    #[test]
    fn an_inserted_model_is_listed_and_extracts_unchanged() {
        let (doc, _pages) = pdfcer_gui_base::blank::document().expect("the template parses");
        let mut session = EditSession::new(doc);
        let data = b"PRC\x08\x00 not a real model".to_vec();
        let rect = Rect {
            llx: 72.0,
            lly: 72.0,
            urx: 288.0,
            ury: 288.0,
        };
        let spec = ThreeDSpec::new(rect, data.clone()).expect("the PRC magic is recognised");
        session
            .annotations_mut()
            .three_d()
            .add_3d_annotation(0, &spec, &MarkupOptions::default())
            .expect("a blank page takes a model");

        let (listed, notes) = list_3d_with_notes(&session);
        assert_eq!(listed.len(), 1);
        assert_eq!(notes, Default::default());
        assert_eq!(listed[0].declared, Some(ThreeDFormat::Prc));
        let extracted = extract_3d(&session.view(), &listed[0]).expect("it reads back");
        assert_eq!(extracted.data, data);
        assert!(!extracted.contradicts(listed[0].declared.as_ref()));
    }

    /// **The engine's square fixture meshes to a well-formed binary STL**, and
    /// a non-PRC model is refused rather than written empty.
    #[cfg(feature = "3d")]
    #[test]
    fn a_prc_square_meshes_and_u3d_is_refused() {
        let Ok(square) = std::fs::read("D:/Dev/pdfcer/fixtures/synthetic/prc/square.prc") else {
            return; // The engine corpus is absent on this machine.
        };
        let stl =
            pdfcer_gui_modelfile::assembly::mesh_bytes(&square, false).expect("the square decodes");
        assert!(stl.triangles > 0);
        let count = u32::from_le_bytes(stl.bytes[80..84].try_into().expect("four bytes"));
        assert_eq!(count as usize, stl.triangles);
        assert_eq!(stl.bytes.len(), 84 + 50 * stl.triangles);
        let obj =
            pdfcer_gui_modelfile::assembly::mesh_bytes(&square, true).expect("the square decodes");
        assert!(String::from_utf8_lossy(&obj.bytes).contains("\nf "));
        assert!(pdfcer_gui_modelfile::assembly::mesh_bytes(b"U3D\0 not a prc", false).is_err());
    }

    /// **An assembly's parts are placed**, so its two copies of one part do
    /// not land on top of each other.
    #[cfg(feature = "3d")]
    #[test]
    fn an_assembly_is_placed_part_by_part() {
        let Ok(model) = std::fs::read("D:/Dev/pdfcer/fixtures/synthetic/prc/assembly.prc") else {
            return; // The engine corpus is absent on this machine.
        };
        let Ok(assembled) =
            pdfcer_gui_modelfile::assembly::assemble(&model, pdfcer_3d::MeshFit::default())
        else {
            panic!("the assembly decodes");
        };
        assert!(assembled.placed);
        assert!(
            assembled.drawn.meshes.len() >= 2,
            "{} parts",
            assembled.drawn.meshes.len()
        );
        let bounds = |m: &pdfcer_3d::TriangleMesh| pdfcer_3d::Bounds::of(std::slice::from_ref(m));
        assert_ne!(
            bounds(&assembled.drawn.meshes[0]),
            bounds(&assembled.drawn.meshes[1]),
            "two placed parts sit in the same place"
        );
    }

    /// A compressed PRC mesh the engine rebuilds is saved with the rest.
    #[cfg(feature = "3d")]
    #[test]
    fn a_compressed_prc_triangle_is_rebuilt() {
        let Ok(model) =
            std::fs::read("D:/Dev/pdfcer/fixtures/synthetic/prc/compressed_triangle.prc")
        else {
            return; // The engine corpus is absent on this machine.
        };
        let stl = pdfcer_gui_modelfile::assembly::mesh_bytes(&model, false)
            .expect("the compressed triangle rebuilds");
        assert_eq!(stl.triangles, 1);
        assert_eq!(stl.skipped, 0);
        assert_eq!(stl.bytes.len(), 84 + 50);
    }
}
