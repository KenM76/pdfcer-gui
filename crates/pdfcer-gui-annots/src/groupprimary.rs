//! The primary of a grouped annotation.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_model::graph::ObjectGraph;
use pdfcer_model::object::{ObjId, Object};

/// The primary of the group annotation `id` is a member of: its `/IRT`, when
/// `/RT` is `/Group` (ISO 32000-1 §12.5.6.2). One dictionary read.
#[must_use]
pub fn group_primary(doc: &OpenDoc, id: ObjId) -> Option<ObjId> {
    let Some(Object::Dict(dict)) = doc.session.value(id) else {
        return None;
    };
    let graph = doc.session.graph();
    let grouped = matches!(
        dict.get(b"RT").map(|o| graph.resolve(o)),
        Some(Object::Name(n)) if n.as_bytes() == b"Group"
    );
    match dict.get(b"IRT") {
        Some(Object::Reference(primary)) if grouped => Some(*primary),
        _ => None,
    }
}
