//! # `pdfcer_gui_annots::flags` — one annotation-flag switch, applied
//!
//! Reads the annotation's `/F` as the document holds it now, turns one switch
//! through [`pdfcer_gui_base::annotflagswitch::switched`], and writes the whole
//! word back with `EditSession::set_annotation_flags` as one undoable edit.
//! A mark taken off screen is deselected, because the canvas can no longer
//! select it and an outline around nothing would be the only thing left.

use pdfcer_gui_base::annotflagswitch::{FlagSwitch, switched};
use pdfcer_model::object::ObjId;

use crate::host::{AnnotDoc, vector_edit};

/// Apply one switch.
pub(crate) fn set_flag(
    doc: &mut AnnotDoc<'_>,
    page: usize,
    id: ObjId,
    switch: FlagSwitch,
    on: bool,
) {
    let Some(page_id) = doc.pages.get(page).map(|p| p.id) else {
        return;
    };
    vector_edit(doc, "set-annotation-flag", page, 1, |session| {
        let word = pdfcer_annot::annot::page_annotations(&session.graph(), page_id)
            .into_iter()
            .find(|a| a.id == Some(id))
            .map_or(0, |a| a.flags.0);
        let next = pdfcer_annot::annot::AnnotFlags(switched(word, switch, on));
        session
            .annotations_mut()
            .set_annotation_flags(id, next)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "set-annotation-flag-applied id={} subtype={} switch={} on={on} \
                     before={:#x} after={:#x}",
                        id.num,
                        change.subtype,
                        trace_name(switch),
                        change.before.0,
                        change.after.0
                    )
                });
                Vec::new()
            })
    });
    if switch == FlagSwitch::OnScreen && !on {
        doc.selection.clear_annot();
    }
}

/// The switch's name in the trace.
const fn trace_name(switch: FlagSwitch) -> &'static str {
    match switch {
        FlagSwitch::OnScreen => "on-screen", // ui-text-exempt: diagnostic trace token
        FlagSwitch::Prints => "prints",      // ui-text-exempt: diagnostic trace token
        FlagSwitch::Locked => "locked",      // ui-text-exempt: diagnostic trace token
    }
}
