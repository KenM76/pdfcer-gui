//! # `panels::align::commit` — canvas moves as one engine edit

use egui::Vec2;
use pdfcer_gui_align::pdfcer_align::{Move, Placement};
use pdfcer_model::page_tree::Page;
use pdfcer_vector::{Matrix, Point as PagePoint};

use super::measure::on_canvas;
use super::{Declined, Measured};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::{appaction::Action, subactions::VectorAction};
use pdfcer_gui_moves::text::panels::align as t;

/// Shorter than this, in points, a move shows nowhere.
const STILL: f64 = 1e-4;
/// Smaller than this, in radians, a turn shows nowhere.
const UNTURNED: f64 = 1e-7;

fn is_still(m: Move) -> bool {
    m.dx.hypot(m.dy) < STILL
}

/// A canvas move as a page-space displacement; `None` when it goes nowhere.
pub(super) fn page_move(m: Move, sheet: &Page) -> Option<(f64, f64)> {
    if is_still(m) {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)] // canvas space is f32
    let delta = Vec2::new(m.dx as f32, m.dy as f32);
    let d = pdfcer_gui_canvas::moving::page_delta(delta, sheet)?;
    Some((d.dx, d.dy))
}

/// One canvas move per measured item, as one edit; `None` when nothing moves.
pub(super) fn moves(
    doc: &OpenDoc,
    m: &Measured,
    moves: &[Move],
    gesture: &'static str,
) -> Option<Action> {
    let sheet = doc.pages.get(m.page)?;
    let mut rest = moves.iter().map(|&v| page_move(v, sheet));
    let mut take = |n: usize| -> Vec<Option<(f64, f64)>> { rest.by_ref().take(n).collect() };
    let objects = named(&m.objects, take(m.objects.len()));
    let leaves = named(&m.leaves, take(m.leaves.len()));
    let widgets = named(&m.widgets, take(m.widgets.len()));
    let annots = named(&m.annots, take(m.annots.len()));
    let (objects, leaves) = if m.in_form {
        (Vec::new(), objects)
    } else {
        (objects, leaves)
    };
    if objects.is_empty() && leaves.is_empty() && widgets.is_empty() && annots.is_empty() {
        return None;
    }
    let provider = doc.page_objects()?;
    let mut leaves =
        pdfcer_gui_moves::leftout::by_drawing(provider.page_objects(), leaves, |v| v.0);
    let notes = m.left_out.notes();
    let page = m.page;
    // The engine moves page objects, or the parts of one drawing, in one
    // verb. Anything else is several, folded into one step.
    let single = widgets.is_empty() && annots.is_empty() && notes.is_empty();
    let edit = match (single, objects.is_empty(), leaves.len()) {
        (true, false, 0) => VectorAction::MoveEach {
            page,
            moves: objects,
            gesture,
        },
        (true, true, 1) => VectorAction::MoveEachInForm {
            page,
            moves: leaves.pop()?,
            gesture,
        },
        _ => VectorAction::MoveMixed {
            page,
            objects,
            leaves,
            widgets,
            annots,
            notes,
            gesture,
        },
    };
    Some(edit.into())
}

/// The things that move, each with its displacement.
fn named<T: Clone>(things: &[T], moves: Vec<Option<(f64, f64)>>) -> Vec<(T, f64, f64)> {
    things
        .iter()
        .zip(moves)
        .filter_map(|(thing, by)| by.map(|(dx, dy)| (thing.clone(), dx, dy)))
        .collect()
}

/// One canvas turn and move per measured item, as one edit; `Ok(None)` when
/// nothing would change.
pub(super) fn turns(
    doc: &OpenDoc,
    m: &Measured,
    placed: &[Placement],
    gesture: &'static str,
) -> Result<Option<Action>, Declined> {
    if m.has_parts() {
        return Err(Declined("turn-in-form", t::rotate_in_form())); // ui-text-exempt: diagnostic trace token
    }
    if m.has_annotations() {
        return Err(Declined("turn-fields", t::rotate_fields())); // ui-text-exempt: diagnostic trace token
    }
    let Some(sheet) = doc.pages.get(m.page) else {
        return Ok(None);
    };
    let Some((to_canvas, to_page)) = canvas_map(sheet).and_then(|c| Some((c, c.inverse()?))) else {
        return Ok(None);
    };
    let transforms: Vec<(usize, Matrix)> = m
        .objects
        .iter()
        .zip(placed)
        .filter(|(_, p)| !is_still(p.shift) || p.turn.abs() > UNTURNED)
        .map(|(&i, p)| {
            let pivot = PagePoint::new(p.pivot.x, p.pivot.y);
            let canvas = Matrix::rotate(p.turn)
                .about(pivot)
                .post_concat(Matrix::translate(p.shift.dx, p.shift.dy));
            (i, to_canvas.post_concat(canvas).post_concat(to_page))
        })
        .collect();
    Ok((!transforms.is_empty()).then(|| {
        VectorAction::TransformEach {
            page: m.page,
            transforms,
            gesture,
        }
        .into()
    }))
}

/// The page→canvas map, sampled from the viewer so `/Rotate` and the crop
/// origin are the canvas's own.
fn canvas_map(sheet: &Page) -> Option<Matrix> {
    const FAR: f64 = 1024.0;
    let origin = on_canvas(0.0, 0.0, sheet)?;
    let x = on_canvas(FAR, 0.0, sheet)?;
    let y = on_canvas(0.0, FAR, sheet)?;
    Some(Matrix::new(
        (x.x - origin.x) / FAR,
        (x.y - origin.y) / FAR,
        (y.x - origin.x) / FAR,
        (y.y - origin.y) / FAR,
        origin.x,
        origin.y,
    ))
}

/// Every measured item moved by the same canvas `(dx, dy)`: one undo step,
/// or `None` when it goes nowhere.
#[must_use]
pub fn shift(
    doc: &OpenDoc,
    m: &Measured,
    (dx, dy): (f64, f64),
    gesture: &'static str,
) -> Option<Action> {
    moves(doc, m, &vec![Move { dx, dy }; m.boxes.len()], gesture)
}
