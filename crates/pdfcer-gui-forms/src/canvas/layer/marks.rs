//! # `canvas::layer::marks` — the two marks the canvas draws over fillable fields
//!
//!
//! ## The two marks, and they answer different questions
//!
//! | | question | when |
//! |---|---|---|
//! | [`shade`] | *"which of these boxes can I type in?"* | O96 — always, while the option is on |
//! | [`spotlight`] | *"which one am I typing in right now?"* | O98 — while a panel row has focus |
//!
//! They are deliberately different weights. Every fillable field already wears
//! the wash, so a spotlight drawn as a second wash would be invisible on top of
//! the first — hence an outline, argued at
//! the app's spotlight painter (`Host::spotlight`).
//!
//! ## Rule 4, for both, and the answer is the same
//!
//! Neither is a mark on **content**. They are the cursor: transient, following
//! the operator's attention, gone when the option is turned off or the row
//! loses focus. That is the class rule 4's fourth clause permits by name —
//! *"a snap indicator, a hover highlight, a rubber-band, a selection handle —
//! these are the cursor"*.
//!
//! ⇒ The one-line test — *would a screenshot of the canvas differ from one of
//! the same document saved and reopened?* — answers **yes**, and correctly, for
//! the same reason a text caret does. What rule 4 forbids is styling *applied
//! content* as provisional, and a field's own appearance stream is drawn
//! identically either way.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/canvas/layer/marks.md`.

use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_foundation::pagespace::PageRect;

use super::super::boxes::{FieldTarget, WidgetBox};
use super::{FieldMark, PageView};

/// The trace slot for the panel→canvas spotlight — `OPERATOR_REQUESTS.md` O98.
///
/// Its own slot rather than folded into [`BOXES_SLOT`], because the two change
/// at completely different rates: the box census changes when the page or the
/// document does, and the spotlight changes every time the operator moves
/// between rows. Sharing one `trace_changed` slot would make each suppress the
/// other's line.
// ui-text-exempt: trace slot name, never displayed
const SPOTLIGHT_SLOT: &str = "canvas-form-spotlight";

/// The trace slot for the authoring outline — O209.
///
/// Its own slot for [`SHADE_SLOT`]'s reason, and because the two are never on
/// screen together: [`shade`] draws in the filling modes and
/// [`authoring_boxes`] draws in Edit. One shared slot would make every mode
/// switch look like a change in the other mark.
// ui-text-exempt: trace slot name, never displayed
const TARGETS_SLOT: &str = "canvas-form-targets";

/// The trace slot for the fillable-field wash — `OPERATOR_REQUESTS.md` O96.
///
/// Its own slot, for [`SPOTLIGHT_SLOT`]'s reason: the wash changes when the
/// document or the page set does, and the spotlight changes every time the
/// operator moves between rows. One shared `trace_changed` slot would make each
/// suppress the other's line.
// ui-text-exempt: trace slot name, never displayed
const SHADE_SLOT: &str = "canvas-form-shade";

/// **Outline the field the Forms panel is pointing at** — O98.
pub(super) fn spotlight(
    ui: &egui::Ui,
    pages: &[PageView],
    list: &[WidgetBox],
    paint: fn(&egui::Painter, &PageMapping, PageRect),
) {
    let Some(spot) = crate::panel::spotlight::get(ui.ctx()) else {
        // Traced, and NOT as a silence. "The panel is pointing at nothing"
        // and "the panel is pointing at a field this canvas cannot find" are
        // different states with the same appearance — no outline — and a check
        // that could not tell them apart would report a working build broken
        // whenever the fixture's field happened to be on another page.
        crate::diag::trace_changed(SPOTLIGHT_SLOT, || {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "canvas-form-spotlight field=none drawn=0".to_owned()
        });
        return;
    };
    let painter = ui.painter().clone();
    let mut drawn = 0usize;
    for view in pages {
        for widget_box in list
            .iter()
            .filter(|b| b.page == view.page && b.field == spot.field)
        {
            paint(&painter, &view.map, widget_box.rect);
            drawn += 1;
        }
    }
    crate::diag::trace_changed(SPOTLIGHT_SLOT, || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        //
        // `drawn=` beside the name, because the two failures this feature
        // can have are opposite and produce the same picture:
        //
        //   * `drawn=0` with a name — the channel carried a field the canvas
        //     could not place. Either the panel and the canvas disagree about
        //     the fully-qualified name (the identity bug this channel was
        //     deliberately built on names rather than indices to avoid), or the
        //     field is simply on a page that is not on screen, which is not a
        //     defect at all.
        //   * `drawn>1` — a multi-widget field, which is CORRECT and is the
        //     case `spotlight`'s own doc comment argues about: outlining one
        //     placement of a field that appears three times would answer
        //     "where is this field" with a half truth.
        //
        // A bare "the spotlight ran" line could distinguish neither.
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "canvas-form-spotlight field={} drawn={drawn} candidates={}",
            spot.field,
            list.iter().filter(|b| b.field == spot.field).count()
        )
    });
}

/// **Wash every fillable field on screen** — `OPERATOR_REQUESTS.md` O96.
pub(super) fn shade(
    ui: &egui::Ui,
    doc: &OpenDoc,
    pages: &[PageView],
    list: &[WidgetBox],
    paint: FieldMark,
) {
    // `doc.prefs`, which is the snapshot taken when the document opened —
    // the same field `canvas::paging` reads for the wheel gesture. A live read
    // would be wrong for the reason `OpenDoc::prefs` states: this is drawn per
    // frame and a preference that changed mid-frame would flicker.
    if !doc.prefs.shade_form_fields {
        // Traced as a STATE, not as a silence. "The operator turned the wash
        // off" and "the wash is on and found nothing to paint" both draw
        // nothing, and a check that could not tell them apart would report a
        // working build broken on a document with no form — or, far worse,
        // report a build with the feature dead as working because the fixture
        // had no fields either.
        crate::diag::trace_changed(SHADE_SLOT, || {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "canvas-form-shade on=0 drawn=0 boxes=0".to_owned()
        });
        return;
    }
    let painter = ui.painter().clone();
    let visuals = ui.visuals();
    let mut drawn = 0usize;
    for view in pages {
        for widget_box in list.iter().filter(|b| b.page == view.page) {
            paint(&painter, visuals, &view.map, widget_box.rect);
            drawn += 1;
        }
    }
    crate::diag::trace_changed(SHADE_SLOT, || {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            //
            // `boxes=` is the whole census and `drawn=` is what this frame
            // painted, and they differ legitimately: a box on a page that is
            // scrolled out of view is in the census and is not drawn. Carrying
            // both is what lets a check say "the wash is on, the document has
            // fields, and none of them were painted" — which is the one shape
            // that is actually a defect.
            "canvas-form-shade on=1 drawn={drawn} boxes={}",
            list.len()
        )
    });
}

/// **Outline every widget the Edit-mode surface can select** — O209, *"when I
/// am in edit mode I can't see these boxes."*
pub(super) fn authoring_boxes(
    ui: &egui::Ui,
    pages: &[PageView],
    targets: &[FieldTarget],
    paint: FieldMark,
) {
    let painter = ui.painter().clone();
    let visuals = ui.visuals();
    let mut drawn = 0usize;
    for view in pages {
        for target in targets.iter().filter(|t| t.page == view.page) {
            paint(&painter, visuals, &view.map, target.rect);
            drawn += 1;
        }
    }
    crate::diag::trace_changed(TARGETS_SLOT, || {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            //
            // Both counts, for `SHADE_SLOT`'s reason: `targets=` is the whole
            // census and `drawn=` is this frame's paint, and they differ
            // legitimately whenever a page is scrolled out of the strip. Only
            // `targets>0 drawn=0` on a visible page is a defect.
            "canvas-form-targets drawn={drawn} targets={}",
            targets.len()
        )
    });
}
