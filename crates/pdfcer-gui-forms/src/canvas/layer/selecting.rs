//! **Selecting a form field, rather than filling it** — the Edit-mode half of
//! [`super`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/canvas/layer/selecting.md`.

use egui_shell::theme::Theme;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::fieldaction::FieldAction;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::multiset::BandMerge;
use pdfcer_gui_base::opendoc::{OpenDoc, SelectedField};
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect};

use super::super::{boxes, placed};
use super::{Frame, Host, PageView};

/// The environment variable that selects a form field when no pointer can.
///
/// Takes one fully-qualified field name. Consumed on the first frame the field
/// appears in the placement census, and never again.
///
/// # Why it exists
///
/// `doc.selected_field` is the Properties pane's only input, and until this
/// seam the only writer was [`select_click`] — a pointer gesture. So every
/// properties surface for a form field was reachable by R1 only on a machine
/// whose desktop was free, and `tools/ui-verify` moves the operator's real
/// mouse. The result is that the largest editing surface in the shell could not
/// be driven on any day he was working, which is most days.
///
/// It is the same wall `DIAG_OPEN_PATH` and
/// `DIAG_TYPE` are behind, arriving from
/// the other side: not *"synthetic input cannot reach this dialog"* but
/// *"synthetic input cannot be produced at all right now"*.
///
/// # What it deliberately cannot do
///
/// It resolves the name against **the same census [`select_click`] hit-tests**,
/// `boxes::Placed::targets`, so its reach is the click's reach exactly. That
/// census admits a widget on the strength of its rectangle alone — every widget
/// with a place on the canvas is in it, including the ones `boxes::classify`
/// refuses as unfillable — and excludes one only when it has no place at all:
/// no entry in the placement, or a page transform that will not invert. Such a
/// widget is unreachable through this seam for the same reason it is
/// unreachable by pointing at it. A seam that resolved names against the
/// AcroForm dictionary instead would let a check pass on a field no operator
/// can select, which is the defect class R1 exists to catch rather than a
/// convenience worth having.
///
/// And it raises the same [`FieldAction::Select`] the click raises, through the
/// same queue, so what it substitutes is the gesture and not the selection.
// ui-text-exempt: an environment variable name, never displayed
pub const DIAG_SELECT_FIELD: &str = "PDFCER_DIAG_SELECT_FIELD";

/// Select the field [`DIAG_SELECT_FIELD`] names, once.
pub(super) fn seeded_select(
    doc: &OpenDoc,
    targets: &[boxes::FieldTarget],
    actions: &mut Vec<Action>,
) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if !crate::diag::enabled() || DONE.load(Ordering::Relaxed) {
        return;
    }
    let Ok(name) = std::env::var(DIAG_SELECT_FIELD) else {
        return;
    };
    let name = name.trim().to_owned();
    if name.is_empty() {
        return;
    }
    // An empty census is a document that has not finished arriving, not a
    // document without the field. Returning without reporting anything is
    // right here and only here: the next frame asks again.
    if targets.is_empty() {
        return;
    }
    let found = targets.iter().find(|t| t.field == name);
    // A miss is disclosed rather than left as silence, for `report_clipped`'s
    // reason: a check that sees no selection cannot otherwise tell a misspelt
    // name from a selection mechanism that is broken, and those have opposite
    // fixes.
    //
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace_on_change("form-field-seam", || match found {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        Some(t) => format!("name={name} found=true page={} widget={}", t.page, t.widget),
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        None => format!("name={name} found=false candidates={}", targets.len()),
    });
    let Some(target) = found else {
        return;
    };
    DONE.store(true, Ordering::Relaxed);
    let picked = selected_of(target);
    if doc.selected_field.as_ref() == Some(&picked) {
        return;
    }
    actions.push(FieldAction::Select(Some(picked)).into());
}

/// A click in **Edit mode**: select the field under the pointer, or clear the
/// selection.
///
/// **A right-click selects too, and the two buttons are not the same rule.**
/// O53's ruling (anything the engine can do to an object is reachable by
/// clicking that object) reaches the context menu, and a menu about a field
/// the operator did not point at is the select-first defect in another
/// costume. The difference is what happens over paper:
///
/// | | primary | secondary |
/// |---|---|---|
/// | over a field | select it | select it |
/// | over the selected field | no change | no change |
/// | over blank paper | **clear** | **change nothing** |
///
/// The last row is `canvas::menus`' rule 3: a left click on paper is an
/// unambiguous deselect, a right-click opens a question.
pub(super) fn select_click(
    ctx: &egui::Context,
    doc: &OpenDoc,
    frame: Frame<'_>,
    targets: &[boxes::FieldTarget],
    actions: &mut Vec<Action>,
) {
    let Some(pos) = ctx.pointer_interact_pos() else {
        return;
    };
    let primary = frame.clicked(egui::PointerButton::Primary);
    let Some(page) = primary.or_else(|| frame.clicked(egui::PointerButton::Secondary)) else {
        return;
    };
    let clearing = primary.is_some();
    let Some(map) = frame.map_of(page) else {
        return;
    };
    let picked = boxes::hit_target(targets, page, map.to_page(pos)).map(selected_of);

    // Shift or Ctrl with a primary click adds the field or takes it out. Over
    // paper it does nothing: a modified click that missed is not a deselect.
    let (shift, command) = ctx.input(|i| (i.modifiers.shift, i.modifiers.command));
    if clearing && (shift || command) {
        if let Some(field) = picked {
            toggle(doc, field, actions);
        }
        return;
    }
    // Raised only on a change: this is asked on every frame the pointer is
    // down. A secondary click on paper leaves the selection alone.
    if picked == doc.selected_field || (picked.is_none() && !clearing) {
        return;
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        match &picked {
            Some(f) => format!(
                "form-field-selected page={} field={} widget={}",
                f.page, f.field, f.widget
            ),
            None => "form-field-selected none".to_owned(),
        }
    });
    actions.push(FieldAction::Select(picked).into());
}

/// The selection a placement target stands for.
fn selected_of(t: &boxes::FieldTarget) -> SelectedField {
    SelectedField {
        field: t.field.clone(),
        widget: t.widget,
        page: t.page,
    }
}

/// A modified click on a field: add it to the selection or take it out.
fn toggle(doc: &OpenDoc, field: SelectedField, actions: &mut Vec<Action>) {
    let n = doc.field_set.all(doc.selected_field.as_ref()).len();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "form-field-toggled page={} field={} widget={} before={n}",
            field.page, field.field, field.widget
        )
    });
    actions.push(FieldAction::Toggle(field).into());
}

/// **A completed select-band over form fields**, in Edit mode.
///
/// `rect` is the band in canvas space, the space `boxes::FieldTarget::rect`
/// is in. A window band takes the fields it contains, a crossing band the ones
/// it touches; `merge` is the same Shift/Ctrl reading the content marquee
/// uses, so one band selects content and fields alike, with its trace word.
/// `typing`: the armed tool is a text tool, which fills rather than selects.
#[allow(clippy::too_many_arguments)]
pub fn band_select(
    ctx: &egui::Context,
    doc: &OpenDoc,
    caps: &Capabilities,
    fields_allowed: bool,
    typing: bool,
    page: usize,
    band: (PageRect, bool),
    (merge, said): (BandMerge, &'static str),
    actions: &mut Vec<Action>,
) {
    let (rect, crossing) = band;
    if !caps.edit_content || !fields_allowed || !doc.annotations_visible() || typing {
        return;
    }
    let placed = placed(ctx, doc);
    let fields: Vec<_> = placed
        .targets
        .iter()
        .filter(|t| t.page == page)
        .filter(|t| {
            if crossing {
                rect.intersects(t.rect)
            } else {
                rect.contains_rect(t.rect)
            }
        })
        .map(selected_of)
        .collect();
    if fields.is_empty() && (merge != BandMerge::Replace || doc.selected_field.is_none()) {
        return;
    }
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "form-field-band page={page} caught={} merge={said} crossing={crossing}",
            fields.len()
        )
    });
    actions.push(FieldAction::Band { fields, merge }.into());
}

/// **Is a right-click at `point` about a form field?**
#[must_use]
pub fn right_click_hits_a_field(
    ctx: &egui::Context,
    doc: &OpenDoc,
    caps: &Capabilities,
    page: usize,
    point: PagePt,
) -> bool {
    if !caps.edit_content || !doc.annotations_visible() {
        return false;
    }
    // `placed` is memoised on `(path, edit_epoch)`, so this is a map lookup on
    // every frame after the first of an epoch — the same call `widgetdrag`
    // makes for the same reason.
    let placed = placed(ctx, doc);
    boxes::hit_target(&placed.targets, page, point).is_some()
}

/// The pointer over a selectable widget in Edit mode.
pub(super) fn select_cursor(
    ctx: &egui::Context,
    pages: &[PageView],
    targets: &[boxes::FieldTarget],
) {
    let Some(pos) = ctx.pointer_latest_pos() else {
        return;
    };
    for view in pages {
        if boxes::hit_target(targets, view.page, view.map.to_page(pos)).is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            return;
        }
    }
}

/// **Paint the selected form field: its outline and its eight grips.**
pub(super) fn selection_overlay(
    ctx: &egui::Context,
    visuals: &egui::Visuals,
    doc: &OpenDoc,
    pages: &[PageView],
    targets: &[boxes::FieldTarget],
    host: Host,
) {
    let Some(selected) = doc.selected_field.as_ref() else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("form-field-selection"), // ui-text-exempt: a layer id.
    ));
    let screen_of = |f: &SelectedField| {
        let target = targets
            .iter()
            .find(|t| t.page == f.page && t.field == f.field && t.widget == f.widget)?;
        let view = pages.iter().find(|v| v.page == target.page)?;
        Some(view.map.rect_to_screen(target.rect))
    };
    let all = doc.field_set.all(Some(selected));
    // The other members get the outline without grips: grips resize ONE box.
    for other in &all[..all.len() - 1] {
        if let Some(screen) = screen_of(other) {
            painter.rect_stroke(
                screen,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(1.5, Theme::canvas_selection_ink(ctx)),
                egui::StrokeKind::Middle,
            );
        }
    }
    let Some(screen) = screen_of(selected) else {
        return;
    };
    // The LIVE theme, read from the caller's own `Context`, never a colour
    // resolved somewhere else and carried here: `Theme::of` returns the
    // operator's current preset, so a painter that guessed would draw a
    // selection outline in the wrong colour on exactly the build where
    // somebody had changed it. (`visuals` is still the caller's, and
    // `draw_grips` below still needs it for `window_fill`.)
    //
    // Never `visuals.selection.stroke.color`, however identical the value
    // looks. That is `egui`'s SELECTED-WIDGET channel, not a canvas role:
    // pointing the canvas at it makes every selected chrome control in the
    // application share this outline's colour, so a theme that wanted one
    // changed cannot change it without the other.
    // `tools/gates/check-selection-channel.sh` keeps that address out.
    let stroke = egui::Stroke::new(1.5, Theme::canvas_selection_ink(ctx));
    painter.rect_stroke(
        screen,
        egui::CornerRadius::ZERO,
        stroke,
        egui::StrokeKind::Middle,
    );
    // Published under the SAME region name every other selection outline
    // uses, so a driven check aiming at a grip reads one name whatever is
    // selected. `handles::grip_rects` derives all eight from this box.
    crate::diag::ui_rect(host.selection_region, screen);
    // The same set `pressing::grabbable` hands the hit test (H7):
    // `widgetturn::offer` decides it for both.
    (host.draw_grips)(
        &painter,
        visuals,
        screen,
        super::super::widgetturn::offer(ctx, doc),
    );
}
