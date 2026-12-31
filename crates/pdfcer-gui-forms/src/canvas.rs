//! # `pdfcer_gui_forms::canvas` — filling a form **where it is drawn**
//!
//! The operator's complaint that started this module is one sentence: *"today
//! fields can only be filled through the side panel, and every PDF reader lets
//! you click the field on the page and type."* This is the click, and the
//! typing.
//!
//! The app's per-frame layer (`pdfcer-gui`'s `canvas::forms`) reads the click
//! and draws the marks; this module holds the field model, the focus and the
//! editors. Design and rationale: `docs/modules/pdfcer-gui-forms/canvas.md`.

/// Where a form's widgets are, what a click on one would mean, and the five
/// reasons one is filled in the panel instead. The pure half — see its header
/// on why the split is a seam rather than a cut.
pub mod boxes;

/// The order Tab visits a page's fields in, built from the engine's own
/// `page_tab_sequence`. Split out under R2; see its header.
mod ring;

/// Tab's own half: advancing the ring, and the focus a button holds while
/// it waits for a Space. Split out under R2; see its header.
mod tabbing;
use pdfcer_gui_foundation::pagespace::PagePt;
pub use tabbing::{Reveal, advance, set_reveal};

/// The text editor's glyphs, caret and selection from the field's own layout.
mod caret;
/// A choice field's option list: the popup's side, its keyboard, and what a
/// pick sends. Split out under R2; see its header, and in particular its on
/// why the side is chosen before the constraint rather than after it.
mod choosing;

/// The live `egui::TextEdit` laid over a widget rectangle, and the three
/// document properties that dress it. Shared by the `/Tx` editor below and by
/// [`choosing`]'s editable combo box, so a form cannot be typed into with the
/// wrong quadding on one surface and the right one on the other.
/// The in-place editor drawn over a text form field.
mod textbox;

/// The per-frame layer over the drawn pages: selecting, filling and the
/// signature marks, fed the frame's pages and the app's painters.
pub mod layer;

/// A selected field's box turned by its rotate grip.
pub mod widgetturn;

/// The outline a single click of an armed form tool would place.
pub mod ghost;

use pdfcer_gui_base::fieldaction::FieldAction;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Id, Key, Ui};

use crate::canvas::boxes::{BoxKind, WidgetBox, editor_rect, truncate};
use crate::panel::edit::FormEdit;
use pdfcer_forms::forms::Field;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;

/// `egui::Memory` key for the frame's widget boxes, in canvas space.
const BOXES_KEY: &str = "pdfcer-canvas-form-boxes"; // ui-text-exempt: internal memory id, never displayed

/// `egui::Memory` key for which field is being typed into, and what into it.
const FOCUS_KEY: &str = "pdfcer-canvas-form-focus"; // ui-text-exempt: internal memory id, never displayed

/// `egui::Memory` key for "this frame's Escape was spent abandoning a draft".
const ESCAPE_KEY: &str = "pdfcer-canvas-form-escape"; // ui-text-exempt: internal memory id, never displayed

/// Id prefix for the focused field's editor. Salted with page, name and widget
/// index so two widgets of one field cannot collide.
const EDITOR_KEY: &str = "pdfcer-canvas-form-editor"; // ui-text-exempt: internal widget id, never displayed

/// Trace slot for the box census — deduplicated, because it is a fact about
/// the document rather than about a gesture and would otherwise print once per
/// frame forever.
const BOXES_SLOT: &str = "canvas-form-boxes"; // ui-text-exempt: trace slot name, never displayed
// ===========================================================================
// The state that outlives a frame
// ===========================================================================

/// Which field is being typed into, and what into it.
#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Focus {
    /// The document this belongs to. A different file makes every field name
    /// here meaningless.
    pub(super) path: PathBuf,
    /// The revision the draft was seeded from.
    pub(super) epoch: u64,
    /// 0-based page index.
    pub(super) page: usize,
    /// The field's fully-qualified name.
    pub(super) field: String,
    /// The widget's index within the field.
    pub(super) widget: usize,
    /// What the operator has typed and not yet committed.
    pub(super) draft: String,
    /// `false` until the frame after the click, so the editor knows to ask for
    /// keyboard focus and to seat the caret exactly once.
    pub(super) seated: bool,
    /// How many more frames this focus survives not being drawable.
    ///
    /// Zero for a focus that arrived by a click: the box was under the
    /// pointer, so it is on screen, and a frame that cannot draw it is a
    /// frame that has genuinely lost it.
    ///
    /// Non-zero only for a focus a Tab press moved to — see [`advance`].
    /// That focus names a box which may be below the fold or on another
    /// page, and the scroll that brings it into view lands one or more
    /// frames later. Without this, [`editor`]'s two undrawable branches
    /// would settle the focus on the very frame the reveal was asked for,
    /// and Tab would appear to do nothing at all whenever the next field was
    /// off screen — which is most of the time on a form worth tabbing
    /// through.
    pub(super) waiting: u8,
}

impl Focus {
    /// The `egui` id of this focus's editor.
    pub(super) fn editor_id(&self) -> Id {
        Id::new((EDITOR_KEY, self.page, self.field.as_str(), self.widget))
    }

    /// Bring a stored focus up to date with the document, or discard it.
    fn sync(mut self, doc: &OpenDoc, stored: &str) -> Option<Self> {
        if self.path != doc.path {
            return None;
        }
        if self.epoch != doc.edit_epoch {
            self.epoch = doc.edit_epoch;
            self.draft = stored.to_owned();
        }
        Some(self)
    }
}

/// Read the stored focus.
pub(super) fn load_focus(ctx: &egui::Context) -> Option<Focus> {
    ctx.data(|d| d.get_temp::<Focus>(Id::new(FOCUS_KEY)))
}

/// Store, or forget, the focus.
pub(super) fn store_focus(ctx: &egui::Context, focus: Option<Focus>) {
    let id = Id::new(FOCUS_KEY);
    ctx.data_mut(|d| match focus {
        Some(f) => {
            d.insert_temp(id, f);
        }
        None => {
            d.remove::<Focus>(id);
        }
    });
}

/// **What the operator is typing on the page right now**, as
/// `(field name, draft)` — or `None` when they are not typing on the page.
pub fn live_draft(ctx: &egui::Context, doc: &OpenDoc) -> Option<(String, String)> {
    let focus = load_focus(ctx)?;
    if focus.path != doc.path || focus.epoch != doc.edit_epoch {
        return None;
    }
    if ctx.memory(egui::Memory::focused) != Some(focus.editor_id()) {
        return None;
    }
    Some((focus.field, focus.draft))
}

/// **The one walk of the form**, built at most once per `(document, revision)`
/// and shared by both surfaces.
pub fn placed(ctx: &egui::Context, doc: &OpenDoc) -> Arc<boxes::Placed> {
    let id = Id::new(BOXES_KEY);
    let key = (doc.path.clone(), doc.edit_epoch);
    if let Some((cached_key, list)) = ctx.data(|d| d.get_temp::<(BoxKey, Arc<boxes::Placed>)>(id))
        && cached_key == key
    {
        return list;
    }

    let view = doc.session.view();
    let list: Arc<boxes::Placed> = Arc::new(
        pdfcer_forms::forms::parse_acroform(&view)
            .map(|form| {
                let annots: Vec<Vec<(pdfcer_model::object::ObjId, [f64; 4])>> =
                    (0..doc.pages.len())
                        .map(|page| doc.session.forms().widget_rects(page))
                        .collect();
                boxes::place(&form, &doc.pages, &annots)
            })
            .unwrap_or_default(),
    );
    ctx.data_mut(|d| d.insert_temp(id, (key, Arc::clone(&list))));

    crate::diag::trace_changed(BOXES_SLOT, || {
        let pages = list
            .boxes
            .iter()
            .map(|b| b.page)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "form-boxes n={} pages={pages} screen_drawn={} unreachable={}",
            list.boxes.len(),
            list.routing.screen_drawn,
            list.routing.unreachable,
        )
    });
    trace_census(&list);
    list
}

/// The census, one line per box, in CANVAS space: the selectable targets,
/// then the fillable boxes, each set apart because a push button or an
/// undrawn widget is selectable and not fillable, and a harness must tell
/// "cannot be typed into" from "cannot be reached". Canvas space because the
/// `canvas rect=… zoom=…` line publishes its map (screen = rect.min + canvas
/// × zoom). Capped at [`MAX_TRACED_BOXES`] so a pathological form cannot bury
/// the capture. A choice box carries how many values `/V` selects.
fn trace_census(list: &boxes::Placed) {
    if crate::diag::enabled() {
        for t in list.targets.iter().take(MAX_TRACED_BOXES) {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "form-target page={} field={} widget={} rect=({:.1},{:.1})+({:.1},{:.1})",
                    t.page,
                    t.field,
                    t.widget,
                    t.rect.min.x,
                    t.rect.min.y,
                    t.rect.width(),
                    t.rect.height(),
                )
            });
        }
    }
    if crate::diag::enabled() {
        for b in list.boxes.iter().take(MAX_TRACED_BOXES) {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "form-box page={} field={} widget={} kind={} rect=({:.1},{:.1})+({:.1},{:.1}){}",
                    b.page,
                    b.field,
                    b.widget,
                    kind_label(&b.kind),
                    b.rect.min.x,
                    b.rect.min.y,
                    b.rect.width(),
                    b.rect.height(),
                    match &b.kind {
                        BoxKind::Choice { selected, .. } => format!(" selected={}", selected.len()),
                        _ => String::new(),
                    },
                )
            });
        }
        if list.boxes.len() > MAX_TRACED_BOXES {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "form-box-census-truncated shown={MAX_TRACED_BOXES} total={}",
                    list.boxes.len()
                )
            });
        }
    }
}

/// How many boxes the census names before it says how many it left out.
const MAX_TRACED_BOXES: usize = 64;

/// The cache key: which document, at which revision.
type BoxKey = (PathBuf, u64);

// ===========================================================================
// Escape's rung
// ===========================================================================

/// Record that this frame's Escape settled a draft — it wrote what was in the
/// editor and closed it. The rung exists to stop one press also ascending the
/// selection ladder, not to report a discard: nothing here discards.
pub(super) fn note_escape(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(Id::new(ESCAPE_KEY), true));
}

/// Forget the flag [`note_escape`] set. The canvas calls it first thing every
/// frame, before any early return, so a flag set on a frame where the canvas
/// then stopped drawing cannot be read by a later frame's Escape.
pub fn forget_escape(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<bool>(Id::new(ESCAPE_KEY)));
}

/// **Escape's claimant 0** — whether a focused field took this frame's key.
#[must_use]
pub fn escape_spent(ctx: &egui::Context) -> bool {
    let id = Id::new(ESCAPE_KEY);
    ctx.data_mut(|d| d.remove_temp::<bool>(id)).unwrap_or(false)
}

/// Commit and forget whatever was focused, because it cannot be focused any
/// more.
pub fn settle(ctx: &egui::Context, doc: &OpenDoc, actions: &mut Vec<Action>) {
    let Some(focus) = load_focus(ctx) else {
        return;
    };
    store_focus(ctx, None);
    if focus.path != doc.path || focus.epoch != doc.edit_epoch {
        // The draft describes a document or a revision that is no longer on
        // screen. Writing it would be writing a value against a document the
        // operator has not seen since they typed it.
        return;
    }
    commit(&focus, doc, actions);
}

/// Raise a fill if the draft differs from what the document holds.
pub(super) fn commit(focus: &Focus, doc: &OpenDoc, actions: &mut Vec<Action>) {
    let held = stored_field(doc, &focus.field);
    let stored = held
        .as_ref()
        .map(|f| f.value.display_text())
        .unwrap_or_default();
    let Some(value) = crate::panel::rows::commit(true, focus.draft.as_str(), stored.as_str())
    else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("form-commit field={} outcome=unchanged", focus.field)
        });
        return;
    };
    crate::diag::trace(|| {
        // The character COUNT, never the characters. See the module header §8.
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "form-commit field={} chars={}",
            focus.field,
            value.chars().count()
        )
    });
    let field = focus.field.clone();
    // A rich-text field stays one: `fill_text_field` refuses it.
    let edit = if held.as_ref().is_some_and(Field::is_rich_text) {
        FormEdit::FillRichText { field, value }
    } else {
        FormEdit::FillText { field, value }
    };
    actions.push(FieldAction::Edit(edit).into());
}

/// What the document currently holds for `field`, as display text.
pub(super) fn stored_value(doc: &OpenDoc, field: &str) -> Option<String> {
    stored_field(doc, field).map(|f| f.value.display_text())
}

/// The field named `field`, as the document currently holds it.
fn stored_field(doc: &OpenDoc, field: &str) -> Option<Field> {
    let view = doc.session.view();
    pdfcer_forms::forms::parse_acroform(&view)?
        .fields
        .into_iter()
        .find(|f| f.fully_qualified_name == field)
}

/// **Interact with a focused field's rectangle and keep the keys it reads.**
pub(super) fn keyboard_box(ui: &mut Ui, id: Id, rect: egui::Rect) -> egui::Response {
    let response = ui.interact(rect, id, egui::Sense::focusable_noninteractive());
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                tab: false,
                horizontal_arrows: false,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
    response
}

/// Draw the focused field's editor, and settle it when it is finished.
pub fn editor(
    ui: &mut Ui,
    doc: &OpenDoc,
    pages: &[(usize, PageMapping)],
    list: &[WidgetBox],
    actions: &mut Vec<Action>,
) -> bool {
    let ctx = ui.ctx().clone();
    let Some(focus) = load_focus(&ctx) else {
        return false;
    };

    // The box the focus names, on a page this frame actually drew. A focus
    // whose field has gone (an undo removed it) or whose page has scrolled out
    // of the strip cannot be drawn, and a focus nobody can see is one the
    // operator cannot leave.
    let stored = stored_value(doc, &focus.field);
    let Some(focus) = focus.sync(doc, stored.as_deref().unwrap_or_default()) else {
        store_focus(&ctx, None);
        return false;
    };
    let placed = list
        .iter()
        .find(|b| b.page == focus.page && b.field == focus.field && b.widget == focus.widget)
        .and_then(|b| pages.iter().find(|v| v.0 == b.page).map(|v| (b, v.1)));
    let Some((widget_box, map)) = placed else {
        return tabbing::hold_or_settle(&ctx, doc, focus, actions);
    };

    let rect = editor_rect(&map, widget_box.rect);
    if !ui.clip_rect().intersects(rect) {
        // Scrolled out of the viewport. Same answer as a page that left the
        // strip: commit what is there -- unless a Tab put the focus here and
        // the scroll that reveals it is still in flight.
        return tabbing::hold_or_settle(&ctx, doc, focus, actions);
    }

    if matches!(widget_box.kind, BoxKind::Choice { .. }) {
        // Routed before the destructure below, which binds its fields by copy
        // — a `Choice` carries two `Vec`s and cannot. `choosing::choose` draws
        // the ring itself, for the same reason `tabbing::button_focus` does:
        // the box takes the keyboard and the popup is the only thing on screen.
        return choosing::choose(ui, focus, widget_box, rect, actions);
    }

    let BoxKind::Text {
        multiline,
        password,
        max_len,
        align,
    } = widget_box.kind
    else {
        // A button cannot hold a caret, so it holds a focus RING instead and
        // reads Space, Enter and the arrow keys. Reached both by a Tab onto a
        // check box and by a click on one.
        return tabbing::button_focus(ui, doc, list, focus, widget_box, rect, actions);
    };

    let id = focus.editor_id();
    let mut draft = truncate(&focus.draft, max_len);
    // Font, alignment and colour are properties of the document, so they live
    // in [`textbox`] and the editable combo box reads the same rules; the
    // glyphs, caret and selection are set from the engine's layout of the
    // draft by [`caret`], which also seats the caret on the first frame —
    // where the opening click landed, or at the end after a Tab.
    let response = caret::lay(
        ui,
        doc,
        (widget_box, map),
        &mut draft,
        (
            &textbox::Spec {
                id,
                rect,
                align,
                fill: widget_box.fill,
                multiline,
                password,
                // One line per opened editor, not one per frame.
                trace: (!focus.seated).then_some(focus.field.as_str()),
                engine_drawn: true,
            },
            !focus.seated,
        ),
    );
    // The canvas now holds the keyboard, and says so -- this is what lets
    // `app::keyclaim` take the next Tab away from egui's focus walk before
    // `Focus::begin_pass` can latch it. Published every frame the editor is
    // drawn, because the identity test that reads it is also its freshness
    // test: see `canvas::tabnav`'s header.
    crate::tabnav::publish(&ctx, crate::tabnav::Scope::Field, id);
    if !focus.seated {
        response.request_focus();
    }

    // Escape closes the editor and **writes what is in it**, and says so.
    // Read BEFORE the `lost_focus` branch for the same reason `gesture` reads
    // it before its release branch: `egui`'s own `TextEdit` surrenders focus on
    // Escape, so without this arm the two are the same event and which one runs
    // is an accident of ordering.
    //
    // `OPERATOR_REQUESTS.md` **O223** — *"escape should also save changes
    // to the text … it is easy to accidentally press escape and lose a lot of
    // text that has been entered."* It is [`settle`]'s rule one surface over,
    // and [`settle`] already carried the argument: *a half-typed field value is
    // something they typed on purpose.* Escape was the one exit on this surface
    // that did not obey it.
    //
    // [`commit`] raises nothing when the draft matches what the document holds,
    // so Escape out of a field the operator only looked at still writes nothing
    // and puts nothing on the undo stack.
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        let leaving = Focus { draft, ..focus };
        store_focus(&ctx, None);
        note_escape(&ctx);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("form-escape field={}", leaving.field)
        });
        commit(&leaving, doc, actions);
        return true;
    }

    if response.lost_focus() {
        let leaving = Focus { draft, ..focus };
        store_focus(&ctx, None);
        commit(&leaving, doc, actions);
        // The press that took focus away is still this frame's press, and it
        // may have landed on another field. Not claimed, so `overlay` reads it.
        return false;
    }

    store_focus(
        &ctx,
        Some(Focus {
            draft,
            seated: true,
            // The editor drew, so whatever reveal it was waiting for has
            // landed. See `Focus::waiting`.
            waiting: 0,
            ..focus
        }),
    );
    // A press inside the editor belongs to the editor — that is what
    // registering it in this layer bought — so it is claimed whether or not
    // `egui` calls it a click this frame.
    response.contains_pointer() && ctx.input(|i| i.pointer.any_pressed())
}

/// Act on a primary click at `point` (page space) on `page`; nothing when no
/// widget is there. The app finds which drawn page took the click, and where.
pub fn click_at(
    ctx: &egui::Context,
    doc: &OpenDoc,
    (page, point): (usize, PagePt),
    list: &[WidgetBox],
    actions: &mut Vec<Action>,
) {
    let Some(widget_box) = boxes::hit(list, page, point) else {
        return;
    };
    crate::diag::trace(|| {
        let r = widget_box.rect;
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "form-hit page={page} field={} widget={} kind={} at=({:.1},{:.1}) \
             rect=({:.1},{:.1})+({:.1},{:.1})",
            widget_box.field,
            widget_box.widget,
            kind_label(&widget_box.kind),
            point.x,
            point.y,
            r.min.x,
            r.min.y,
            r.width(),
            r.height(),
        )
    });

    match &widget_box.kind {
        // Re-focusing the field that already has focus would re-seed the
        // draft from the document — which is to say, it would silently throw
        // away everything the operator has typed and not yet committed.
        //
        // Unreachable through the ordinary path (a press inside the editor is
        // claimed by the editor, which is the whole point of registering it in
        // the topmost layer), and guarded anyway: the cost is one comparison
        // and the failure it prevents is losing typing, which is the worst
        // thing this module could do.
        BoxKind::Text { .. }
            if load_focus(ctx).is_some_and(|f| {
                f.page == page && f.field == widget_box.field && f.widget == widget_box.widget
            }) => {}
        BoxKind::Text { .. } => {
            store_focus(
                ctx,
                Some(Focus {
                    path: doc.path.clone(),
                    epoch: doc.edit_epoch,
                    page,
                    field: widget_box.field.clone(),
                    widget: widget_box.widget,
                    draft: stored_value(doc, &widget_box.field).unwrap_or_default(),
                    seated: false,
                    waiting: 0,
                }),
            );
            if let Some(focus) = load_focus(ctx) {
                caret::opened_at(ctx, focus.editor_id(), point);
            }
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "form-focus page={page} field={} widget={}",
                    widget_box.field, widget_box.widget
                )
            });
        }
        // A button commits immediately and keeps no draft: one atomic change,
        // no intermediate state to protect, and therefore none of the
        // sixty-undo-entries argument that governs a text field.
        BoxKind::Check { on_state, on } => {
            let state = if *on {
                "Off".to_owned()
            } else {
                on_state.clone()
            };
            raise_button(&widget_box.field, state, actions);
            focus_button(ctx, doc, page, widget_box);
        }
        // Clicking the selected radio does nothing — see `BoxKind::Radio`.
        BoxKind::Radio { on_state, on } => {
            if !*on {
                raise_button(&widget_box.field, on_state.clone(), actions);
            }
            focus_button(ctx, doc, page, widget_box);
        }
        // A click writes nothing here: it opens the list, and the pick is the
        // command. Unlike a button, whose click IS the answer, a choice field
        // has to be asked which option — so the gesture is two-step and the
        // first step is not an edit.
        BoxKind::Choice { .. } => choosing::focus_choice(ctx, doc, page, widget_box, point),
    }
}

/// Put the keyboard on the button that was just clicked.
fn focus_button(ctx: &egui::Context, doc: &OpenDoc, page: usize, widget_box: &WidgetBox) {
    store_focus(
        ctx,
        Some(Focus {
            path: doc.path.clone(),
            epoch: doc.edit_epoch,
            page,
            field: widget_box.field.clone(),
            widget: widget_box.widget,
            // Equal to the stored value by construction, which is what makes
            // a button's focus harmless to `commit`: it never differs, so
            // nothing is ever written on the way out.
            draft: stored_value(doc, &widget_box.field).unwrap_or_default(),
            seated: false,
            waiting: 0,
        }),
    );
}

/// **Whether a canvas form ring is holding the keyboard**, and so must be
/// left the space bar.
#[must_use]
pub fn ring_takes_space(ctx: &egui::Context) -> bool {
    crate::tabnav::owns_focus(ctx, crate::tabnav::Scope::Field)
}

/// Push one button-state change.
pub(super) fn raise_button(field: &str, state: String, actions: &mut Vec<Action>) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("form-button field={field} state={state}")
    });
    actions.push(
        FieldAction::Edit(FormEdit::SetButtonState {
            field: field.to_owned(),
            state,
        })
        .into(),
    );
}

/// The trace's one-word name for a kind.
fn kind_label(kind: &BoxKind) -> &'static str {
    match kind {
        BoxKind::Text { .. } => "text",     // ui-text-exempt: trace token
        BoxKind::Check { .. } => "check",   // ui-text-exempt: trace token
        BoxKind::Radio { .. } => "radio",   // ui-text-exempt: trace token
        BoxKind::Choice { .. } => "choice", // ui-text-exempt: trace token
    }
}

/// See `canvas/tests.rs` — a separate file under **R2**.
#[cfg(test)]
mod tests;
