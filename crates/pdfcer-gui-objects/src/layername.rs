//! What a layer is called: the one spelling the Layers panel's rows, its search
//! and the Objects panel's headings share.

use pdfcer_core::layers::Layer;
use pdfcer_model::object::ObjId;

/// What this layer's row is called: the one spelling the row and the search
/// both use. An undeclared `/Name` (Required, Table 98) shows as a
/// placeholder, never an invented one.
pub fn row_name(l: &Layer) -> String {
    if l.name_declared {
        l.name.clone()
    } else {
        crate::text::panels::layer_unnamed().to_owned()
    }
}

/// **What a layer is called, for a surface that is not the Layers panel.**
pub fn layer_name_for(read: &pdfcer_core::layers::Layers, id: ObjId) -> Option<String> {
    read.layers.iter().find(|l| l.id == id).map(row_name)
}
