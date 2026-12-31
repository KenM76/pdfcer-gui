//! What the app hands the form layer each frame: the pages it drew, what the
//! tool and mode allow, and the painters it owns.

use egui::{Painter, PointerButton, Rect, Response, Visuals};
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::handles::GripSet;
use pdfcer_gui_foundation::pagespace::PageRect;

/// One page laid out this frame and its screen ⟷ canvas map.
#[derive(Debug, Clone, Copy)]
pub struct PageView {
    /// The 0-based page index.
    pub page: usize,
    pub map: PageMapping,
}

/// One page drawn this frame and the widget that senses it.
#[derive(Clone, Copy)]
pub struct DrawnPage<'a> {
    /// The 0-based page index.
    pub page: usize,
    pub response: &'a Response,
}

/// The pages of one frame: their maps and their sensing widgets.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub pages: &'a [PageView],
    pub drawn: &'a [DrawnPage<'a>],
}

impl Frame<'_> {
    /// The drawn page `button` clicked this frame, if any.
    #[must_use]
    pub fn clicked(&self, button: PointerButton) -> Option<usize> {
        self.drawn
            .iter()
            .find(|d| d.response.clicked_by(button))
            .map(|d| d.page)
    }

    /// The map of a page laid out this frame.
    #[must_use]
    pub fn map_of(&self, page: usize) -> Option<PageMapping> {
        self.pages.iter().find(|v| v.page == page).map(|v| v.map)
    }
}

/// What the frame lets [`super::overlay`] do. The app reads its tool into
/// these, so this crate never names a tool.
#[derive(Clone, Copy)]
pub struct Gates {
    /// The mode edits content (Edit): a click selects a field.
    pub authoring: bool,
    /// The pick filter's Form fields row is on.
    pub fields: bool,
    /// The armed tool is a text tool, whose click on a field fills it even
    /// where the Select tool would select it.
    pub typing: bool,
    /// This frame offers filling: the tool fills, annotations are shown and
    /// the document does not refuse filling.
    pub offered: bool,
}

/// Paints a page-space field rectangle through its page's map.
pub type FieldMark = fn(&Painter, &Visuals, &PageMapping, PageRect);

/// Paints the grips `GripSet` offers on a screen-space box.
pub type GripsFn = fn(&Painter, &Visuals, Rect, GripSet);

/// The app's half: the canvas painters every surface shares, named once by
/// `pdfcer-gui`. Separate from `pdfcer_gui_formdialogs::actions::Host`, which is the edit funnel a
/// field verb reaches; this one only paints and reads.
#[derive(Clone, Copy)]
pub struct Host {
    pub draw_grips: GripsFn,
    /// The fillable-field wash (O96).
    pub shade: FieldMark,
    /// An authoring target's box in Edit mode (O209).
    pub target: FieldMark,
    /// The outline on the field the Forms panel points at (O98).
    pub spotlight: fn(&Painter, &PageMapping, PageRect),
    /// The trace region every canvas selection outline reports under.
    pub selection_region: &'static str,
}
