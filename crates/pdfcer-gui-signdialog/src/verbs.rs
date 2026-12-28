//! The signing verbs: sign a document, place and adjust a hand signature, add
//! validation evidence and add an archive time-stamp. `pdfcer-gui` routes the
//! actions here and supplies [`Host`]; every edit goes through its funnel.

#[cfg(feature = "signing")]
use std::path::PathBuf;

use pdfcer_core::text_edit::AddTextError;
use pdfcer_edit_error::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;
use pdfcer_model::object::ObjId;
use pdfcer_vector::markup_options::MarkupOptions;

#[cfg(feature = "timestamp")]
pub mod archive;
#[cfg(feature = "signing")]
pub mod evidence;
pub mod handsign;
#[cfg(feature = "signing")]
pub mod sign;

/// The application's answers to a signing verb.
/// The options that put a mark on its draw layer, and the layer's receipt.
pub type Layered = (MarkupOptions, Option<String>);

#[derive(Clone, Copy)]
pub struct Host {
    /// The funnel for engine edits that refuse with [`EditError`].
    pub edit: Funnel<EditError>,
    /// The funnel for a typed signature's `add_text`.
    pub add_text: Funnel<AddTextError>,
    /// The funnel for validation evidence, whose refusals are worded here.
    #[cfg(feature = "signing")]
    pub evidence: Funnel<String>,
    /// Put `options` on the draw layer for the verb `label`, with the layer's
    /// receipt; `None` when the draw layer is hidden (the decline is recorded).
    pub draw_layer: fn(&OpenDoc, &str, MarkupOptions) -> Option<Layered>,
    /// The draw layer a new object for `label` goes on: `Ok(None)` for no
    /// draw layer, `Err` when it is hidden (the decline is recorded).
    pub layer_for_add: fn(&OpenDoc, &str) -> Result<Option<DrawLayer>, ()>,
    /// The signature windows' pickers, for the archive copy's save path.
    pub window: crate::host::Host,
    /// Ask for the validation-evidence files; empty when cancelled.
    #[cfg(feature = "signing")]
    pub pick_evidence: fn() -> Vec<PathBuf>,
    /// Whether two paths name one file.
    #[cfg(feature = "timestamp")]
    pub same_file: fn(&std::path::Path, &std::path::Path) -> bool,
    /// The sentence a save under RC4 owes, given the engine's reuse count.
    #[cfg(feature = "signing")]
    pub after_save: fn(Option<usize>) -> Option<String>,
}

/// The layer a new object goes on, and the receipt sentence naming it.
pub struct DrawLayer {
    pub id: ObjId,
    pub receipt: String,
}
