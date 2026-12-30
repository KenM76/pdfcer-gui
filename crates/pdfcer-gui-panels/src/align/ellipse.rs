//! # `panels::align::ellipse` — which selected paths are ellipses

use egui::Pos2;
use pdfcer_gui_align::pdfcer_align::{Ellipse, PathAnchor, Point, ellipse_from_anchors};
use pdfcer_model::page_tree::Page;
use pdfcer_vector::{Point as PagePoint, Segment, VectorObject};

use super::measure::{Measured, object_in};
use pdfcer_gui_base::opendoc::OpenDoc;

/// Every selected path that is an ellipse, with its index in the measured
/// boxes, in canvas space.
pub(super) fn all(doc: &OpenDoc, m: &Measured) -> Vec<(usize, Ellipse)> {
    let (Some(provider), Some(sheet)) = (doc.page_objects(), doc.pages.get(m.page)) else {
        return Vec::new();
    };
    m.objects
        .iter()
        .enumerate()
        .filter_map(|(at, &i)| {
            let object = object_in(provider.page_objects(), m.in_form, i)?;
            Some((at, ellipse_from_anchors(&anchors(object, sheet)?)?))
        })
        .collect()
}

/// The canvas-space anchors of a path that is one run of curves.
fn anchors(object: &VectorObject, sheet: &Page) -> Option<Vec<PathAnchor>> {
    let VectorObject::Path(path) = object else {
        return None;
    };
    let [one] = path.subpaths.as_slice() else {
        return None;
    };
    let curves = |s: &Segment| matches!(s, Segment::Cubic { .. });
    // An ellipse is four curves; anything longer is not worth mapping.
    if one.segments.len() != 4 || !one.segments.iter().all(curves) {
        return None;
    }
    let mapped = path.page_subpaths();
    let run = mapped.first()?;
    let canvas = |p: PagePoint| {
        #[allow(clippy::cast_possible_truncation)] // canvas space is f32
        let c =
            pdfcer_gui_base::viewer::pdf_space_to_canvas(Pos2::new(p.x as f32, p.y as f32), sheet)?;
        Some(Point::new(c.x.into(), c.y.into()))
    };
    let start = canvas(run.start)?;
    let mut out = vec![PathAnchor {
        point: start,
        handle_in: start,
        handle_out: start,
    }];
    for segment in &run.segments {
        let Segment::Cubic { c1, c2, to } = *segment else {
            return None;
        };
        if let Some(last) = out.last_mut() {
            last.handle_out = canvas(c1)?;
        }
        let point = canvas(to)?;
        out.push(PathAnchor {
            point,
            handle_in: canvas(c2)?,
            handle_out: point,
        });
    }
    Some(out)
}
