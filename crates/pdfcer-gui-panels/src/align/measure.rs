//! # `panels::align::measure` — the selection as canvas-space boxes
//!
//! Content, the parts of placed drawings, form fields and annotations are
//! measured together, in that order.

use egui::Pos2;
use pdfcer_gui_align::pdfcer_align::{Areas, Item, Point, Rect};
use pdfcer_gui_base::{annotselection::AnnotTarget, docidentity::SelectedField};
use pdfcer_model::page_tree::Page;
use pdfcer_vector::{Bounds, PageObjects, Point as PagePoint, VectorObject};

use super::leftout::{self, LeftOut};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;

/// Heights of fields and annotations, which draw over all content.
const OVER_CONTENT: i64 = 1 << 62;

/// The selection on the current page, measured. [`Self::boxes`],
/// [`Self::anchors`] and [`Self::depth`] run objects, then leaves, widgets
/// and annotations.
#[derive(Default)]
pub struct Measured {
    pub page: usize,
    /// Paint-order indices, or leaf indices when [`Self::in_form`].
    pub objects: Vec<usize>,
    /// The selection is parts of a placed drawing and no page object.
    pub in_form: bool,
    /// Parts of placed drawings selected beside page objects; empty when
    /// [`Self::in_form`].
    pub leaves: Vec<usize>,
    pub widgets: Vec<SelectedField>,
    /// Markups, links and ce dimensions.
    pub annots: Vec<AnnotTarget>,
    pub boxes: Vec<Rect>,
    /// Text baseline origins; `None` for anything but text.
    pub anchors: Vec<Option<Point>>,
    /// Stacking heights, higher in front.
    pub depth: Vec<i64>,
    pub areas: Areas,
    /// What the selection holds that this measure does not move.
    pub left_out: LeftOut,
}

impl Measured {
    /// The measured boxes as the layout crate takes them.
    #[must_use]
    pub fn items(&self) -> Vec<Item> {
        self.boxes
            .iter()
            .zip(&self.anchors)
            .map(|(&rect, &text)| Item { rect, text })
            .collect()
    }

    /// Whether every measured item is one the engine can turn.
    #[must_use]
    pub fn can_turn(&self) -> bool {
        !self.has_parts() && !self.has_annotations()
    }

    /// Parts of a placed drawing are selected.
    pub(super) fn has_parts(&self) -> bool {
        self.in_form || !self.leaves.is_empty()
    }

    /// Form fields or annotations are selected.
    pub(super) fn has_annotations(&self) -> bool {
        !self.widgets.is_empty() || !self.annots.is_empty()
    }

    fn push(&mut self, rect: Rect, anchor: Option<Point>, depth: i64) {
        self.boxes.push(rect);
        self.anchors.push(anchor);
        self.depth.push(depth);
    }

    /// Measure object (or, when `part`, leaf) `i`; whether it has a box.
    fn push_object(&mut self, objects: &PageObjects, part: bool, i: usize, sheet: &Page) -> bool {
        let Some(object) = object_in(objects, part, i) else {
            return false;
        };
        let Some(rect) = canvas_box(object.page_bbox(), sheet) else {
            return false;
        };
        self.push(rect, text_anchor(object, sheet), height(objects, part, i));
        true
    }
}

/// How far in front item `i` is: its page object's paint order, then its own
/// order inside that object.
fn height(objects: &PageObjects, part: bool, i: usize) -> i64 {
    let wide = |n: usize| i64::try_from(n).unwrap_or(i64::MAX >> 33);
    match objects.leaves.get(i) {
        Some(leaf) if part => (wide(leaf.paint_order) << 32) + wide(i),
        _ => wide(i) << 32,
    }
}

/// The sheet as the canvas draws it.
pub(super) fn page_box(doc: &OpenDoc) -> Option<Rect> {
    let sheet = doc.pages.get(doc.view.page_index)?;
    let (w, h, _) = pdfcer_gui_base::viewer::canvas_geometry(sheet);
    Some(Rect::new(0.0, 0.0, f64::from(w), f64::from(h)))
}

/// A page-space point on the canvas.
pub(super) fn on_canvas(x: f64, y: f64, sheet: &Page) -> Option<Point> {
    #[allow(clippy::cast_possible_truncation)] // canvas space is f32
    let p = pdfcer_gui_base::viewer::pdf_space_to_canvas(Pos2::new(x as f32, y as f32), sheet)?;
    Some(Point::new(p.x.into(), p.y.into()))
}

/// A page-space bounds as a canvas-space box.
fn canvas_box(b: Bounds, sheet: &Page) -> Option<Rect> {
    let a = on_canvas(b.min.x, b.min.y, sheet)?;
    let c = on_canvas(b.max.x, b.max.y, sheet)?;
    Some(Rect::new(
        a.x.min(c.x),
        a.y.min(c.y),
        a.x.max(c.x),
        a.y.max(c.y),
    ))
}

/// A text object's baseline origin on the canvas: its first run's.
fn text_anchor(object: &VectorObject, sheet: &Page) -> Option<Point> {
    let VectorObject::Text(text) = object else {
        return None;
    };
    let matrix = text.runs.first()?.text_matrix;
    let origin = text
        .ctm
        .map_point(matrix.map_point(PagePoint::new(0.0, 0.0)));
    on_canvas(origin.x, origin.y, sheet)
}

/// Object `i` of the selection's own list: a part's object when `in_form`.
#[must_use]
pub fn object_in(objects: &PageObjects, in_form: bool, i: usize) -> Option<&VectorObject> {
    if in_form {
        objects.leaves.get(i).map(|leaf| &leaf.object)
    } else {
        objects.objects.get(i)
    }
}

/// Measure what the panel acts on, or `None` when nothing on the current
/// page is selected at the Object rung and no form field or annotation is
/// selected there.
#[must_use]
pub fn measure(ctx: &egui::Context, doc: &OpenDoc) -> Option<Measured> {
    let page = doc.view.page_index;
    let sheet = doc.pages.get(page)?;
    let provider = doc.page_objects()?;
    let objects = provider.page_objects();
    let content = Content::of(doc, objects);
    let fields = field_boxes(ctx, doc, page);
    let marks = annot_boxes(doc, page);
    if content.objects.is_empty()
        && content.leaves.is_empty()
        && fields.is_empty()
        && marks.is_empty()
    {
        return None;
    }
    let mut m = Measured {
        page,
        in_form: content.in_form,
        areas: areas(doc, objects, sheet),
        left_out: LeftOut {
            carried: content.carried,
            elsewhere: leftout::elsewhere(doc, page),
        },
        ..Measured::default()
    };
    for i in content.objects {
        if m.push_object(objects, content.in_form, i, sheet) {
            m.objects.push(i);
        }
    }
    for i in content.leaves {
        if m.push_object(objects, true, i, sheet) {
            m.leaves.push(i);
        }
    }
    for (above, (field, rect)) in (0..).zip(fields) {
        m.push(rect, None, OVER_CONTENT + above);
        m.widgets.push(field);
    }
    for (above, (target, rect)) in (0..).zip(marks) {
        m.push(rect, None, OVER_CONTENT + (1 << 32) + above);
        m.annots.push(target);
    }
    Some(m)
}

/// The selected content on the current page.
struct Content {
    objects: Vec<usize>,
    in_form: bool,
    leaves: Vec<usize>,
    /// Parts dropped because their own drawing is selected too.
    carried: usize,
}

impl Content {
    fn of(doc: &OpenDoc, all: &PageObjects) -> Self {
        let page = doc.view.page_index;
        let mut objects = Vec::new();
        let mut leaves = Vec::new();
        if doc.selection.level() == SelectionLevel::Object {
            for entry in doc.selection.in_selection_order() {
                if entry.page != page {
                    continue;
                }
                objects.extend(entry.object.page_object_index());
                leaves.extend(entry.object.leaf_index());
            }
        }
        if objects.is_empty() {
            return Self {
                in_form: !leaves.is_empty(),
                objects: leaves,
                leaves: Vec::new(),
                carried: 0,
            };
        }
        let (leaves, carried) = pdfcer_gui_moves::leftout::uncarried(all, &objects, leaves);
        Self {
            objects,
            in_form: false,
            leaves,
            carried,
        }
    }
}

/// The page, and the box around everything on it.
fn areas(doc: &OpenDoc, objects: &PageObjects, sheet: &Page) -> Areas {
    Areas {
        page: page_box(doc),
        drawing: objects
            .objects
            .iter()
            .filter_map(|o| canvas_box(o.page_bbox(), sheet))
            .reduce(Rect::union),
    }
}

/// The selected form fields' widget boxes on `page`, read from the placement
/// census the canvas hit-tests.
fn field_boxes(ctx: &egui::Context, doc: &OpenDoc, page: usize) -> Vec<(SelectedField, Rect)> {
    if !doc.annotations_visible() {
        return Vec::new();
    }
    let selected = doc.field_set.all(doc.selected_field.as_ref());
    let on_page = selected.into_iter().filter(|f| f.page == page);
    pdfcer_gui_canvas::itembounds::fields(ctx, doc, on_page)
        .into_iter()
        .map(|(f, r)| (f, rect_box(r)))
        .collect()
}

/// The selected annotations' outlines on `page`.
fn annot_boxes(doc: &OpenDoc, page: usize) -> Vec<(AnnotTarget, Rect)> {
    if !doc.annotations_visible() {
        return Vec::new();
    }
    pdfcer_gui_canvas::itembounds::annots(&doc.selection, Some(page))
        .into_iter()
        .map(|(t, r)| (t, rect_box(r)))
        .collect()
}

fn rect_box(r: egui::Rect) -> Rect {
    Rect::new(
        r.min.x.into(),
        r.min.y.into(),
        r.max.x.into(),
        r.max.y.into(),
    )
}
