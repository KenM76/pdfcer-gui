//! # `text::panels::layeredit` — why a layer edit wrote nothing.
//!
//! The refusal sits here because [`crate::declined::Declined`] carries it. What
//! the Layers panel says otherwise is in `pdfcer_gui_layers::text::panels::layeredit`.

/// Why a layer edit wrote nothing — the status-bar decline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerRefusal {
    /// `EditError::EmptyLayerName`.
    EmptyName,
    /// `EditError::LayerNotFound`: the layer is not in the document's list.
    NotFound,
    /// `EditError::LayerInMembership`: a visibility rule names the layer.
    InMembership,
    /// `EditError::LayerHasWidget`: a form field's box is on the layer.
    HasWidget,
    /// `EditError::LayerContentNotRewritable`.
    ContentNotRewritable,
    /// `EditError::HiddenLayersNeedPolicy`: a flatten with hidden layers and
    /// no choice made about them.
    HiddenNeedChoice,
    /// `EditError::LayerDataNotEditable`: the layer list is stored in a form
    /// an edit would destroy.
    DataNotEditable,
    /// `EditError::NotALayerFolder`.
    NotAFolder,
    /// `EditError::LayerOrderPathNotFound`.
    OrderPathNotFound,
    /// `EditError::LayerOrderInexpressible`.
    OrderInexpressible,
    /// `EditError::LayerOrderNotEditable`.
    OrderNotEditable,
    /// A move onto the entry itself or into something inside it.
    IntoItself,
    /// Nothing is selected to put on a layer.
    AssignNothing,
    /// The selection holds parts of an object, which share the object's layer.
    AssignParts,
    /// The selection spans more than one page.
    AssignSeveralPages,
    /// `EditError::LayerContentNotRewritable` from `set_objects_layer`: a
    /// picture or group carries its own `/OC`.
    AssignOwnRule,
    /// `VectorEditError::LayerSectionHoldsTaggedContent`.
    AssignTagged,
    /// The other `set_objects_layer` section refusals: the page's layer
    /// sections cannot be split around the selection.
    AssignTangled,
    /// `EditError::AnnotationLocked`.
    AssignLocked,
    /// An add while the layer chosen for new content is hidden.
    DrawLayerHidden,
}

impl LayerRefusal {
    /// The sentence.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::EmptyName => "A layer needs a name, so nothing was changed.",
            Self::NotFound => {
                "That layer is no longer in the document's layer list, so nothing was changed."
            }
            Self::InMembership => {
                "Another rule in the document decides visibility using this layer, so deleting it would change what that rule shows. Nothing was deleted."
            }
            Self::HasWidget => {
                "A form field sits on this layer. Delete the field first, or keep the drawing when deleting the layer. Nothing was deleted."
            }
            Self::ContentNotRewritable => {
                "pdfcer could not rewrite a page that draws on this layer, so nothing was deleted."
            }
            Self::HiddenNeedChoice => {
                "Some layers start hidden. Choose whether to remove or show what they draw. Nothing was flattened."
            }
            Self::DataNotEditable => {
                "This document stores its layer settings in a way pdfcer cannot change without damaging them, so nothing was changed."
            }
            Self::NotAFolder => "That entry is a layer, not a folder, so nothing was changed.",
            Self::OrderPathNotFound => {
                "That entry is no longer where it was in the list, so nothing was changed."
            }
            Self::OrderInexpressible => {
                "The layer list cannot hold that arrangement without regrouping other entries, so nothing was moved. A folder cannot be the first entry under a layer."
            }
            Self::OrderNotEditable => {
                "This document's layer list cannot be rearranged safely, so nothing was changed."
            }
            Self::IntoItself => "An entry cannot go inside itself, so nothing was moved.",
            Self::AssignNothing => "Select something on the page to put it on a layer.",
            Self::AssignParts => {
                "A part of an object is always on the object's layer. Select the whole object to move it. Nothing was moved."
            }
            Self::AssignSeveralPages => {
                "The selection is on more than one page. Move one page's objects at a time. Nothing was moved."
            }
            Self::AssignOwnRule => {
                "A picture or group in the selection carries its own layer setting, which a move cannot replace. Nothing was moved."
            }
            Self::AssignTagged => {
                "Part of the selection is tagged for accessibility inside its layer section, and moving it would break that tagging. Nothing was moved."
            }
            Self::AssignTangled => {
                "The page encloses the selection in a way that cannot be split cleanly. Nothing was moved."
            }
            Self::AssignLocked => "That item is locked against changes, so it was not moved.",
            Self::DrawLayerHidden => {
                "New content goes on the layer marked in Layers, and that layer is hidden. Show it, or click its name to stop adding to it. Nothing was added."
            }
        }
    }
}
