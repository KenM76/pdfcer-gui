//! # `soundannot` — attach a recording to a page
//!
//! `/Sound` (§12.5.6.16) through `EditSession::add_sound_annotation`, one
//! undo entry. The WAV is picked by the application in `BeginTextAnnot`'s
//! apply arm, before the dialog opens, and read and converted by [`place`] when the
//! dialog's Add drains. Every conversion `SoundData::from_wav` reports is
//! named in the status note; a recording it refuses places nothing.

use std::path::Path;

use pdfcer_3d_annot::sound::{SoundData, WavImportOptions};
use pdfcer_forms::annot_author::{Color, SoundIcon, SoundSpec};
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Rect;
use pdfcer_vector::markup_options::MarkupOptions;

use crate::AnnotDoc;
use crate::text::soundannot as t;
use pdfcer_gui_prefs::prefs::Prefs;

/// What the dialog accepted.
pub struct Placed<'a> {
    /// The 0-based page.
    pub page: usize,
    /// The icon's rectangle, in PDF user space.
    pub rect: Rect,
    /// The WAV file.
    pub file: &'a Path,
    /// The icon.
    pub icon: SoundIcon,
    /// The trimmed description, or `None`.
    pub description: Option<&'a str>,
    /// How the WAV is converted.
    pub import: WavImportOptions,
}

/// Trace `line` and record `note` as the refusal; nothing is placed.
fn refuse(epoch: u64, line: String, note: String) {
    crate::diag::trace(|| line);
    pdfcer_gui_base::editdisclosure::record_note(epoch, note);
}

/// Read and convert the recording, then author the icon.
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
            // ui-text-exempt: diagnostic trace, never displayed
            let line = format!("sound-annot-unreadable detail={error}");
            return refuse(doc.edit_epoch, line, t::unreadable(&error.to_string()));
        }
    };
    let import = match SoundData::from_wav(&bytes, &placed.import) {
        Ok(import) => import,
        Err(error) => {
            // ui-text-exempt: diagnostic trace, never displayed
            let line = format!("sound-annot-refused detail={error}");
            return refuse(doc.edit_epoch, line, t::refused(&error.to_string()));
        }
    };
    let name = placed
        .file
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let disclosure = t::placed(&name, placed.page, &import.sound, &import.conversions);
    let mut spec = SoundSpec::new(placed.rect, import.sound);
    spec.icon = placed.icon.clone();
    spec.color = ink;
    let options = MarkupOptions {
        note: placed
            .description
            .map(|d| crate::signed_note(d, Some(&prefs.author_name))),
        opacity,
        ..Default::default()
    };
    let page = placed.page;
    let conversions = import.conversions.len();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "sound-annot-read page={page} rate={} channels={} bits={} samples={} conversions={conversions} icon={} described={}",
            spec.sound.rate,
            spec.sound.channels,
            spec.sound.bits,
            spec.sound.samples.len(),
            String::from_utf8_lossy(spec.icon.name()),
            options.note.is_some(),
        )
    });
    let Some((options, receipt)) = doc.onto_draw_layer("add-sound-annot", options) else {
        return;
    };
    crate::host::vector_edit(doc, "add-sound-annot", page, 1, |session| {
        let id: ObjId = session
            .annotations_mut()
            .add_sound_annotation(page, &spec, &options)?;
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("sound-annot-placed page={page} id={}", id.num)
        });
        Ok::<Vec<String>, pdfcer_edit_error::EditError>(
            std::iter::once(disclosure).chain(receipt).collect(),
        )
    });
}
