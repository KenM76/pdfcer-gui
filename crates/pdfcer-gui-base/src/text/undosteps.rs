//! The name of each kind of edit, as the Undo and Redo buttons say it:
//! *Undo move comment (Ctrl+Z)*. The engine reports the kind
//! ([`CommandKind`]); the wording is the shell's.

use pdfcer_session::kind::CommandKind;

/// The step's name in lower case, or `None` for a kind this table has not
/// worded (the engine's enum is `#[non_exhaustive]`).
#[must_use]
pub fn step_name(kind: CommandKind) -> Option<&'static str> {
    part1(kind).or_else(|| part2(kind)).or_else(|| part3(kind))
}

/// Part 1 of three of [`step_name`], in the engine's declaration order.
fn part1(kind: CommandKind) -> Option<&'static str> {
    use CommandKind as K;
    Some(match kind {
        K::AddOutlineItem => "add bookmark",
        K::EditOutlineItem => "bookmark change",
        K::AddNamedDestination => "add named destination",
        K::AdoptWidget => "make form field",
        K::MergeDocument { .. } => "merge document",
        K::SetNamedPages => "named pages",
        K::SetInfoField(..) => "document property",
        K::ClearInfoField(..) => "clear document property",
        K::SetInfoEntry => "document property",
        K::ClearInfoEntry => "clear document property",
        K::SetPageRotation { .. } => "rotate page",
        K::SetMediaBox { .. } => "page size",
        K::SetMarkupStyle => "comment style",
        K::ReshapeAnnotation { .. } => "reshape comment",
        K::RespanTextMarkup => "change marked text",
        K::SetLinkTarget => "link target",
        K::SetLinkBorder => "link border",
        K::ReplaceImage => "replace picture",
        K::DeskewImage => "straighten picture",
        K::UpscaleImage => "enlarge picture",
        K::ReshapeInk { .. } => "reshape ink",
        K::AddSignatureField => "add signature field",
        K::SetMediaBoxes { .. } => "page size",
        K::SetCropBoxes { .. } => "crop pages",
        K::SetPageBoxes { .. } => "page boxes",
        K::ResizePages { .. } => "resize pages",
        K::ScalePages { .. } => "scale pages",
        K::DeletePages { .. } => "delete pages",
        K::InsertPages { .. } => "insert pages",
        K::ReorderPages { .. } => "move pages",
        K::SetPageLabels { .. } => "page labels",
        K::ClearPageLabels => "remove page labels",
        K::ReorderAnnotations { .. } => "comment order",
        K::SetPageTabs => "tab order",
        K::RotatePages { .. } => "rotate pages",
        K::AddAnnotation { .. } => "add comment",
        K::AttachFile => "attach file",
        K::DetachFile => "remove attachment",
        K::AddFormField => "add form field",
        K::PasteFormField => "paste form field",
        K::CutSelection => "cut",
        K::PasteOutlineItem => "paste bookmark",
        K::DeleteFormField => "delete form field",
        K::RenameFormField => "rename form field",
        K::MoveWidget => "move form field",
        K::MoveWidgetToField => "change radio group",
        K::MoveAnnotation => "move comment",
        K::ResizeAnnotation => "resize comment",
        K::SetMarkupNote => "comment note",
        K::SetAnnotationOpen => "open or close note",
        K::SetAnnotationFlags => "comment visibility",
        K::SetThreeDPoster => "3D poster",
        K::SetThreeDViews => "3D views",
        K::SetTextAnnotStyle => "comment text style",
        K::SetAnnotOpacity => "comment opacity",
        K::SetMarkerStyle => "marker style",
        K::AddReviewState => "review state",
        _ => return None,
    })
}

/// Part 2 of three of [`step_name`], in the engine's declaration order.
fn part2(kind: CommandKind) -> Option<&'static str> {
    use CommandKind as K;
    Some(match kind {
        K::RotateAnnotation => "rotate comment",
        K::RotateDimension => "rotate ce dimension",
        K::EditFormField => "form field properties",
        K::EditWidget => "form field box properties",
        K::FillTextField => "fill in field",
        K::FillXfaField => "fill in field",
        K::MaterializeXfa { .. } => "convert XFA form",
        K::ResetForm => "reset form",
        K::RemoveMetadata => "remove metadata",
        K::AliasInk => "map ink",
        K::SpotToProcess => "convert spot inks",
        K::ConvertColours => "convert colours",
        K::ConvertToPdfx => "convert to PDF/X",
        K::PurgePasswordValues => "remove password values",
        K::PromoteInlineDrFonts => "move form fonts",
        K::AddValidationMaterial => "add validation data",
        K::SetButtonAction { .. } => "button action",
        K::SetFieldScript { .. } => "field script",
        K::SetButtonState => "check or choose",
        K::SetChoiceValue => "choose from list",
        K::RegenerateAppearances { .. } => "redraw form fields",
        K::BakeAppearances { .. } => "draw comments",
        K::FlattenFields { .. } => "flatten form fields",
        K::FlattenAnnotations { .. } => "flatten comments",
        K::FlattenTransparency { .. } => "flatten transparency",
        K::DeleteRedactionMark => "delete redaction mark",
        K::DeleteAnnotation => "delete comment",
        K::EditText => "edit text",
        K::FormatText => "format text",
        K::ReflowBlock { .. } => "edit paragraph",
        K::EditBlockText { .. } => "edit paragraph",
        K::EditRecognisedText { .. } => "edit recognised text",
        K::AddText => "add text",
        K::StampBates => "Bates numbers",
        K::RemoveBates => "remove Bates numbers",
        K::StampRunningText => "header and footer",
        K::AddPrinterMarks => "printer's marks",
        K::ClearPageContent => "clear pages",
        K::PlaceText { .. } => "import text",
        K::AddOcrLayer => "recognise text",
        K::RemoveOcrLayer => "remove recognised text",
        K::UnshareForm => "unshare drawing",
        K::AddDimension => "add ce dimension",
        K::MoveDimension => "move ce dimension",
        K::EditDimensionVertex { .. } => "reshape ce dimension",
        K::PlaceDimension => "place ce dimension",
        K::SetDimensionExtensionGap { .. } => "extension gap",
        K::SetDimensionDisplay { .. } => "radius or diameter",
        K::SetCircularCircleShown { .. } => "show circle",
        K::SetCentreMark { .. } => "centre mark",
        K::SetDimensionAnchor { .. } => "anchor ce dimension",
        K::SetDimensionArea { .. } => "area or perimeter",
        K::SetGroupStandard { .. } => "drafting standard",
        K::SetGroupStyle { .. } => "dimension group style",
        K::SetDimensionStyle { .. } => "ce dimension style",
        K::RotateWidget { .. } => "rotate form field",
        K::TurnWidget => "turn form field",
        _ => return None,
    })
}

/// Part 3 of three of [`step_name`], in the engine's declaration order.
fn part3(kind: CommandKind) -> Option<&'static str> {
    use CommandKind as K;
    Some(match kind {
        K::SetDimensionLabel { .. } => "ce dimension text",
        K::DeleteDimension => "delete ce dimension",
        K::RenameDimensionGroup => "dimension group settings",
        K::DeleteDimensionGroup { .. } => "delete dimension group",
        K::SetDimensionGroup => "change dimension group",
        K::SetGroupScale { .. } => "dimension group scale",
        K::ToggleDimensionLayer { .. } => "show or hide dimension group",
        K::SetLayerProperties { .. } => "layer properties",
        K::AddLayer { .. } => "add layer",
        K::DeleteLayer { .. } => "delete layer",
        K::MergeLayers { .. } => "merge layers",
        K::FlattenLayers => "flatten layers",
        K::EditLayerOrder => "arrange layers",
        K::SetAnnotationLayer { .. } => "move comment to layer",
        K::SetObjectsLayer { .. } => "move to layer",
        K::MoveObject => "move",
        K::PasteObjects => "paste",
        K::TransformObjects => "transform",
        K::DeleteObject => "delete",
        K::SetObjectPaint => "colour",
        K::SetObjectStrokeStyle => "line style",
        K::FixHairlines => "fix hairlines",
        K::SetDocumentLanguage => "document language",
        K::SetDisplayDocTitle => "show title",
        K::MarkUntaggedAsArtifacts => "mark untagged content",
        K::SetPdfuaTabOrder => "tab order",
        K::WritePdfuaIdentification => "PDF/UA identification",
        K::FixPdfua => "PDF/UA fixes",
        K::ApplyFixup => "preflight fix",
        K::RestackObjects => "stacking order",
        K::GroupObjects => "group",
        K::UngroupForm => "ungroup",
        K::GroupAnnotations => "group comments",
        K::UngroupAnnotations => "ungroup comments",
        K::MoveNode => "move node",
        K::MoveHandle => "move handle",
        K::DeleteSubpath => "delete subpath",
        K::DeleteTextRun => "delete text",
        K::MoveSubpath => "move subpath",
        K::MoveTextRun => "move text",
        K::SplitTextObject => "split into lines",
        K::MergeTextRuns => "join text",
        K::DeleteNode => "delete node",
        K::InsertNode => "add node",
        K::ConvertNode => "change node",
        K::ConvertSegment => "change segment",
        K::ExtendPath => "extend path",
        K::OpenSubpath => "open path",
        K::AddImage => "insert picture",
        K::AddSvg => "insert drawing",
        K::AddEmf => "insert drawing",
        K::PlacePageContent => "place page",
        K::UnembedFonts { .. } => "unembed fonts",
        K::EmbedFonts { .. } => "embed fonts",
        K::ImportEditable => "compile hand edits",
        K::Optimize { .. } => "compact",
        K::MarkComparison => "mark changes",
        _ => return None,
    })
}

/// The Undo button's hover text when `kind` is what it would undo.
#[must_use]
pub fn undo_tip(kind: CommandKind) -> Option<String> {
    step_name(kind).map(|s| format!("Undo {s} (Ctrl+Z)."))
}

/// The Redo button's hover text when `kind` is what it would redo.
#[must_use]
pub fn redo_tip(kind: CommandKind) -> Option<String> {
    step_name(kind).map(|s| format!("Redo {s} (Ctrl+Y or Ctrl+Shift+Z)."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_names_itself() {
        assert_eq!(
            undo_tip(CommandKind::MoveAnnotation).as_deref(),
            Some("Undo move comment (Ctrl+Z).")
        );
        assert_eq!(
            redo_tip(CommandKind::DeleteObject).as_deref(),
            Some("Redo delete (Ctrl+Y or Ctrl+Shift+Z).")
        );
    }
}
