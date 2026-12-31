//! Write a hand signature into the page, inside its box.
//!
//! Contract: a drawn signature is one `EditSession::add_markup_as_content`
//! Ink call, a typed one is one `EditSession::add_text` call in an embedded
//! subset of its handwriting face, and a picture is one
//! `EditSession::add_image` call, each through the funnel, so one undo step
//! and content that renders exactly as it saves. Each lands where the
//! operator put it in the window, or by the fit rule when he did not
//! (`handsign::place::ink_rect`). All three are tagged with the field's name,
//! which is how `app::handsigned` later finds the box signed. The `/Sig` field is not touched, so a
//! certificate signature can still be added to it later.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-signdialog/verbs/handsign.md`.

use pdfcer_core::text_edit::{AddTextRequest, FontProvenance, NewTextColor};
use pdfcer_forms::annot_author::{Color, MarkupSpec};
use pdfcer_gui_base::handsign::picture::SigPicture;
use pdfcer_gui_base::handsign::place::{self, Placement};
use pdfcer_gui_base::handsign::typed::{self, Typed};
use pdfcer_gui_base::handsign::{self, Mark, Signature};
use pdfcer_import::image_author::NewImage;
use pdfcer_vector::markup_options::MarkupOptions;

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer::canvas_to_pdf_space;

use super::Host;

mod adjust;
pub use adjust::adjust;

/// A canvas-space point in PDF page space, or `None` on a degenerate page.
fn to_pdf(p: egui::Pos2, page: &pdfcer_model::page_tree::Page) -> Option<(f64, f64)> {
    let at = pdfcer_gui_foundation::pagespace::page_pt(p.x.into(), p.y.into());
    canvas_to_pdf_space(at, page).map(|q| (q.x, q.y))
}

/// The ink: a dark blue-black, the colour of a ballpoint signature, so it
/// reads as handwriting beside black form text. A document colour, not a
/// theme role: it is written into the page.
const INK: (f64, f64, f64) = (0.05, 0.10, 0.35);

/// Write `signature` as content into the box `rect` (canvas space) on
/// `page`, where `placement` puts it, or by the fit rule when it is `None`.
pub fn place(
    doc: &mut OpenDoc,
    field: &str,
    page: usize,
    rect: egui::Rect,
    signature: &Signature,
    placement: Option<Placement>,
    host: &Host,
) {
    let at = Target {
        field,
        page,
        rect,
        placement,
    };
    match signature {
        Signature::Drawn(mark) => place_drawn(doc, host, &at, mark),
        Signature::Typed(typed) => place_typed(doc, host, &at, typed),
        Signature::Picture(picture) => place_picture(doc, host, &at, picture),
    }
}

/// The box a signature goes into and where in it.
struct Target<'a> {
    field: &'a str,
    page: usize,
    rect: egui::Rect,
    placement: Option<Placement>,
}

fn refuse(page: usize, via: &str, reason: &str) {
    // ui-text-exempt: diagnostic trace, never displayed.
    crate::diag::trace(|| format!("hand-sign-refused via={via} page={page} reason={reason}"));
}

fn place_drawn(doc: &mut OpenDoc, host: &Host, at: &Target, mark: &Mark) {
    let (field, page) = (at.field, at.page);
    let fitted = mark
        .has_extent()
        .then(|| mark.bounds())
        .flatten()
        .and_then(|ink| place::ink_rect(ink.size(), at.rect, at.placement))
        .and_then(|ink| handsign::fit_into(mark, ink));
    let Some(fitted) = fitted else {
        refuse(page, "draw", "no-extent");
        return;
    };
    let Some(sheet) = doc.pages.get(page) else {
        refuse(page, "draw", "no-page");
        return;
    };
    // Canvas space is display-oriented, so mapping each point back through
    // the page transform keeps the signature upright on a rotated page.
    let strokes: Option<Vec<Vec<(f64, f64)>>> = fitted
        .strokes
        .iter()
        .map(|stroke| stroke.iter().map(|p| to_pdf(*p, sheet)).collect())
        .collect();
    let Some(strokes) = strokes else {
        refuse(page, "draw", "unmappable");
        return;
    };
    let points: usize = strokes.iter().map(Vec::len).sum();
    let count = strokes.len();
    // One canvas unit is one point at scale 1, so the pen width carries over.
    let spec = MarkupSpec::Ink {
        strokes,
        color: Color::Rgb(INK.0, INK.1, INK.2),
        width: f64::from(fitted.width),
    };
    let options = MarkupOptions {
        hand_signature: Some(field.to_owned()),
        ..MarkupOptions::default()
    };
    let Some((options, receipt)) = (host.draw_layer)(doc, "place-hand-signature", options) else {
        return;
    };
    let mut applied = None;
    host.edit
        .run(doc, "place-hand-signature", page, 1, |session| {
            session
                .annotations_mut()
                .add_markup_as_content(page, &spec, &options)
                .map(|outcome| {
                    applied = Some(outcome.objects.clone());
                    let mut notes = outcome.paste.disclosures;
                    notes.extend(receipt);
                    notes
                })
        });
    let Some(objects) = applied else {
        return;
    };
    let depth = doc.session.history().undo_depth();
    let tagged = u8::from(tagged(doc, field, page));
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed. No field name: it
        // is text from the operator's own document.
        format!(
            "hand-sign-placed via=draw page={page} strokes={count} points={points} objects={}..{} undo_depth={depth} tagged={tagged}",
            objects.start, objects.end
        )
    });
}

fn place_typed(doc: &mut OpenDoc, host: &Host, at: &Target, typed: &Typed) {
    let (field, page) = (at.field, at.page);
    let Some(face) = typed::faces().iter().find(|f| f.label == typed.face) else {
        refuse(page, "type", "no-face");
        return;
    };
    let plan = match typed::plan(face, &typed.name) {
        Ok(plan) => plan,
        Err(_) => {
            refuse(page, "type", "not-in-face");
            return;
        }
    };
    let metrics = plan.metrics;
    let (ascent, descent) = (
        metrics.ascent as f32 / 1000.0,
        metrics.descent as f32 / 1000.0,
    );
    let fit = typed::advance(&plan, &typed.name)
        .filter(|advance| *advance > 0.0 && ascent > descent)
        .and_then(|advance| {
            place::ink_rect(egui::vec2(advance, ascent - descent), at.rect, at.placement)
        })
        .map(|ink| typed::typed_in(ascent, descent, ink));
    let Some(fit) = fit else {
        refuse(page, "type", "no-extent");
        return;
    };
    let Some(sheet) = doc.pages.get(page) else {
        refuse(page, "type", "no-page");
        return;
    };
    if !typed::writes_along(sheet) {
        // The window greys the Type tab on such a page; this is its backstop.
        refuse(page, "type", "turned-page");
        return;
    }
    let Some(origin) = to_pdf(fit.origin, sheet) else {
        refuse(page, "type", "unmappable");
        return;
    };
    let size = fit.size;
    let req = AddTextRequest::new(page, origin, typed.name.clone())
        .with_embedded_face(plan)
        .with_provenance(FontProvenance::Supplied)
        .with_size(f64::from(size))
        .with_color(NewTextColor::Rgb(INK.0, INK.1, INK.2))
        .with_hand_signature(field);
    let Ok(layer) = (host.layer_for_add)(doc, "place-typed-signature") else {
        return;
    };
    let req = match &layer {
        Some(l) => req.on_layer(l.id),
        None => req,
    };
    let receipt = layer.map(|l| l.receipt);
    let before = doc.edit_epoch;
    host.add_text
        .run(doc, "place-typed-signature", page, 1, |session| {
            session.text_mut().add_text(&req).map(|report| {
                let mut notes = report.disclosures;
                notes.extend(receipt);
                notes
            })
        });
    placed(doc, at, before, |depth, tagged| {
        // ui-text-exempt: diagnostic trace, never displayed. No field name or
        // typed name: both are the operator's own text.
        format!(
            "hand-sign-placed via=type page={page} face={} chars={} size={size:.1} undo_depth={depth} tagged={tagged}", // ui-text-exempt: diagnostic trace
            face.label.replace(' ', "_"),
            typed.name.chars().count()
        )
    });
}

/// A picture signature: one `add_image`, stretched to the ink rectangle,
/// whose proportions are the picture's own unless the operator chose others.
fn place_picture(doc: &mut OpenDoc, host: &Host, at: &Target, picture: &SigPicture) {
    let (field, page) = (at.field, at.page);
    let image = match picture.image() {
        Ok(image) => image,
        Err(_) => {
            refuse(page, "picture", "unreadable");
            return;
        }
    };
    let Some(ink) = place::ink_rect(
        pdfcer_gui_base::handsign::picture::ink_size(&image),
        at.rect,
        at.placement,
    ) else {
        refuse(page, "picture", "no-extent");
        return;
    };
    let Some(sheet) = doc.pages.get(page) else {
        refuse(page, "picture", "no-page");
        return;
    };
    if !typed::writes_along(sheet) {
        // `add_image` places a picture along the page's own axes; the window
        // greys the Picture tab on a turned page and this is its backstop.
        refuse(page, "picture", "turned-page");
        return;
    }
    let corners = to_pdf(ink.min, sheet).zip(to_pdf(ink.max, sheet));
    let Some((a, b)) = corners else {
        refuse(page, "picture", "unmappable");
        return;
    };
    let rect = pdfcer_model::page_tree::Rect {
        llx: a.0.min(b.0),
        lly: a.1.min(b.1),
        urx: a.0.max(b.0),
        ury: a.1.max(b.1),
    };
    let alpha = u8::from(image.soft_mask.is_some());
    let Ok(layer) = (host.layer_for_add)(doc, "place-picture-signature") else {
        return;
    };
    let before = doc.edit_epoch;
    host.edit
        .run(doc, "place-picture-signature", page, 1, |session| {
            let spec = NewImage::new(page, rect, &image)
                .stretching()
                .as_hand_signature(field);
            let spec = match &layer {
                Some(l) => spec.on_layer(l.id),
                None => spec,
            };
            session.import_mut().add_image(&spec).map(|outcome| {
                let d = &outcome.disclosures;
                let mut notes = crate::text::images::placement_disclosures(
                    d.effective_dpi,
                    d.below_screen_resolution,
                    d.letterboxed,
                    d.aspect_distorted,
                    d.recompressed,
                    d.source_bytes,
                    d.stored_bytes,
                );
                notes.extend(crate::text::images::source_decoding_notes(d));
                notes.extend(layer.map(|l| l.receipt));
                notes
            })
        });
    placed(doc, at, before, |depth, tagged| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "hand-sign-placed via=picture page={page} undo_depth={depth} tagged={tagged} clear_white={} alpha={alpha}", // ui-text-exempt: diagnostic trace
            u8::from(picture.clear_white)
        )
    });
}

/// Trace a placement that landed (the edit epoch moved past `before`), with
/// the undo depth and whether the mark reads back tagged.
fn placed(doc: &OpenDoc, at: &Target, before: u64, line: impl FnOnce(usize, u8) -> String) {
    if doc.edit_epoch == before {
        return;
    }
    let depth = doc.session.history().undo_depth();
    let tagged = u8::from(tagged(doc, at.field, at.page));
    crate::diag::trace(|| line(depth, tagged));
}

/// Whether `page` now reads back a hand-signature tag naming `field`.
fn tagged(doc: &OpenDoc, field: &str, page: usize) -> bool {
    doc.pages.get(page).is_some_and(|sheet| {
        pdfcer_vector::hand_sig::hand_signatures(&doc.session.view(), sheet)
            .is_ok_and(|marks| marks.iter().any(|m| m.field == field))
    })
}
