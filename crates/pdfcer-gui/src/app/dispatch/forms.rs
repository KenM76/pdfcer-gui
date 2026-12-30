//! # `app::dispatch::forms` — what the form-field commands do
//!
//! One arm of [`super::PdfcerApp::dispatch_command`], in its own file. The
//! dispatcher is a routing table and this is a route; the **reasoning** below
//! is the reason it is not an arm, because it is about form fields rather than
//! about routing and would be unfindable among the dispatcher's other arms.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/forms.md`.

use super::PdfcerApp;
use crate::app::actions::Action;
use crate::app::actions::forms::FieldAction;
use crate::app::state::Status;
use pdfcer_gui_forms::panel::edit::FormEdit;
use pdfcer_gui_prefs::formfieldkind::FormFieldKind;

/// Arm the placement tool for `kind`, or decline in words.
pub(super) fn arm(app: &PdfcerApp, ctx: &egui::Context, id: &str, kind: FormFieldKind) {
    if !app.capabilities().edit_content {
        // `edit_content`, not `author_markup`: a form field is a change to
        // the document's own content rather than an annotation over it, so
        // Review mode places no controls. Pairing it with markup would let a
        // reviewer author interactive controls, which is not a review activity.
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("command-declined id={id} reason=mode-cannot-edit-content")
        });
        return;
    }
    // **No branch here refuses an inert kind, and that is load-bearing
    // rather than an oversight.** `FormFieldKind::is_useful_once_placed`
    // answers `true` for every kind the enum currently carries, so such a
    // branch could not fire — and a branch that cannot fire is a mechanism with
    // no caller, which rots silently and is believed anyway.
    //
    // The guard lives where it can still fail:
    // `canvas::formfield`'s `no_kind_is_authorable_but_inert`. A new kind pdfcer
    // can author and cannot use fails that test, and its message names both
    // halves of the repair — a condition `app::conditions` does not set, AND a
    // worded decline here. Both, because of the finding this file's header
    // records at length: **greying is drawn, never enforced**, and every route
    // into the dispatcher except a ribbon click ignores it.
    let _ = pdfcer_gui_canvas::tool::arm_form(ctx, kind);
}

/// **Flatten every field in the document**, or decline in words.
pub(super) fn flatten(app: &PdfcerApp, id: &str, actions: &mut Vec<Action>) {
    let Status::Open(doc) = &app.status else {
        return;
    };
    // A worded decline, never silence. `enabled_when("doc.pages")` greys this
    // control on an empty document and says nothing about certification, so an
    // operator on a certified form meets a live control that must refuse — and
    // `dispatch::forms`' own header carries the ruling: *greying is a hint; the
    // worded decline is the answer.*
    if doc.session.forms().flatten_refusal().is_some() {
        pdfcer_gui_statusbar::decline::record_flatten_certified();
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("command-declined id={id} reason=flatten-refused-by-certification")
        });
        return;
    }
    actions.push(Action::Field(FieldAction::Edit(FormEdit::Flatten)));
}

/// **Make the selected field's look the one new fields are placed with** —
/// what Forms ▸ Style then shows. A field whose file states no border reads
/// as the standard's width of 1.
pub(super) fn use_as_default(app: &mut PdfcerApp, id: &str) {
    let Status::Open(doc) = &app.status else {
        return;
    };
    let Some(selected) = doc.selected_field.as_ref() else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("command-declined id={id} reason=no-field-selected")
        });
        return;
    };
    let view = doc.session.view();
    let found = pdfcer_forms::forms::parse_acroform(&view).and_then(|form| {
        form.fields
            .into_iter()
            .find(|f| f.fully_qualified_name == selected.field)
            .and_then(|f| {
                let da = f.default_appearance.clone();
                f.widgets.into_iter().nth(selected.widget).map(|w| (w, da))
            })
    });
    let Some((widget, da)) = found else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("command-declined id={id} reason=field-not-found")
        });
        return;
    };
    let look = pdfcer_gui_prefs::fieldlook::FieldLook {
        border_width: widget.border.map_or(1.0, |b| b.width),
        border_style: widget
            .border
            .map_or(pdfcer_annot::style::BorderStyle::Solid, |b| b.style),
        background: widget.background,
        border_color: widget.border_color,
        // A face outside the fourteen keeps the band's own text look: a new
        // field has no `/DR` font of its own to name.
        text: da
            .as_deref()
            .and_then(pdfcer_gui_prefs::fieldlook::TextLook::from_da)
            .unwrap_or(app.form_defaults.look().text),
    };
    app.form_defaults.set_look(look);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "form-look-taken field={} width={} style={} font={:?} text-size={}",
            selected.field,
            look.border_width,
            look.border_style.token(),
            look.text.font,
            look.text.size
        )
    });
}
