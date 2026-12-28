//! # `attachannot` — attach a file to a page as a marker
//!
//! `/FileAttachment` (§12.5.6.15) through
//! `EditSession::add_file_attachment_annotation`, one undo entry. The file is
//! picked by the application in `BeginTextAnnot`'s apply arm, before the
//! dialog opens, as the reference readers do and outside any layout pass, and
//! read by [`place`] when the dialog's Add drains.

use std::path::Path;

use pdfcer_forms::annot_author::{AttachmentIcon, Color, FileAttachmentSpec};
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Rect;
use pdfcer_vector::markup_options::MarkupOptions;

use crate::AnnotDoc;
use crate::text::attachannot as t;
use pdfcer_gui_prefs::prefs::Prefs;

/// What the dialog accepted.
pub struct Placed<'a> {
    /// The 0-based page.
    pub page: usize,
    /// The marker's rectangle, in PDF user space.
    pub rect: Rect,
    /// The file to embed.
    pub file: &'a Path,
    /// The marker's icon.
    pub icon: AttachmentIcon,
    /// The trimmed description, or `None`.
    pub description: Option<&'a str>,
}

/// Read the file and author the marker.
///
/// With no description no `MarkupOptions::note` is passed: the engine writes
/// the note's text to both `/Contents` and the filespec's `/Desc`, and an
/// empty key is one a later reader must interpret, where an absent one says
/// there is no description.
pub fn place(
    doc: &mut AnnotDoc<'_>,
    prefs: &Prefs,
    placed: &Placed<'_>,
    ink: Color,
    opacity: Option<f64>,
) {
    let bytes = match std::fs::read(placed.file) {
        Ok(bytes) => bytes,
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("attach-annot-unreadable detail={error}")
            });
            pdfcer_gui_base::editdisclosure::record_note(
                doc.edit_epoch,
                t::unreadable(&error.to_string()),
            );
            return;
        }
    };
    let name = placed.file.file_name().map_or_else(
        || pdfcer_attach::FALLBACK_SAFE_NAME.to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let mut spec: FileAttachmentSpec = FileAttachmentSpec::new(placed.rect, &name, bytes);
    spec.icon = placed.icon.clone();
    spec.color = ink;
    let options = MarkupOptions {
        note: placed
            .description
            .map(|d| crate::signed_note(d, Some(&prefs.author_name))),
        opacity,
        ..Default::default()
    };
    let Some((options, receipt)) = doc.onto_draw_layer("add-attachment-annot", options) else {
        return;
    };
    let page = placed.page;
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "attach-annot-read page={page} name={:?} bytes={} icon={} described={} w={:.1} h={:.1}",
            spec.file_name,
            spec.bytes.len(),
            String::from_utf8_lossy(spec.icon.name()),
            options.note.is_some(),
            spec.rect.urx - spec.rect.llx,
            spec.rect.ury - spec.rect.lly,
        )
    });
    crate::host::vector_edit(doc, "add-attachment-annot", page, 1, |session| {
        let id: ObjId = session
            .annotations_mut()
            .add_file_attachment_annotation(page, &spec, &options)?;
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("attach-annot-placed page={page} id={}", id.num)
        });
        Ok::<Vec<String>, pdfcer_edit_error::EditError>(
            std::iter::once(t::placed(&name, page, size))
                .chain(receipt)
                .collect(),
        )
    });
}
