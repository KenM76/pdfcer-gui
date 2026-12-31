//! The status bar's row, drawn left to right: the way back, gesture captions, the disclosures, the fixed controls.

use egui::{Align, Layout};

use super::{
    STATUS_SLOT, disclosure, filter, find_group, fit, fitting, fitting_widths, notes, ocrlayer,
    page_box, rasterstop, readmode, selected, set_fitting_widths, zoom,
};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::pick::PickFilter;
use pdfcer_gui_decline::line::{NOTES_WIDTH_FRACTION, ROW_HEIGHT_PTS};
use pdfcer_gui_find::FindState;

/// The state of other owners that the bar edits or raises actions into.
pub(super) struct Owners<'a> {
    pub(super) commands: &'a egui_shell::CommandRegistry,
    pub(super) find: &'a mut FindState,
    pub(super) filter: &'a mut PickFilter,
    pub(super) max_zoom_percent: &'a mut f32,
    pub(super) wheel_paging: &'a mut pdfcer_gui_prefs::prefs::WheelPaging,
    pub(super) actions: &'a mut Vec<Action>,
}

/// Everything inside the bar's one allocated row, in draw order.
pub(super) fn row(
    ui: &mut egui::Ui,
    status: &Status,
    remote_item: &mut dyn FnMut(&mut egui::Ui),
    owners: &mut Owners<'_>,
) {
    // Claim the whole row even when nothing is drawn into it.
    //
    // `allocate_ui_with_layout` advances its parent by the child's
    // *min_rect* — what the content actually used — not by the size that
    // was asked for (`egui-0.35.0/src/ui.rs:1330`). Without this line a
    // bar with no document, or with the disclosure closed, would consume
    // less height than one with them, and the R128 loop would be open
    // again through the one path the panel's `exact_size` does not cover:
    // a caller who forgot to use it. Two independent defences, and this
    // is the one that lives in the code being defended.
    ui.set_min_height(ROW_HEIGHT_PTS);

    // **FIRST of everything, and BEFORE the no-document guard: how to
    // get the application back.**
    //
    // Read mode hides the ribbon and the docks, and the only control that
    // turns it off lives on the ribbon — so from the moment it is on, this
    // bar is the only piece of chrome left that can say how to leave. The
    // operator reported exactly that (O115).
    //
    // Ahead of the page-drag caption, which the block below says outranks
    // the disclosures, which outrank the narrator. The rule that puts this
    // above all three generalises: **a sentence about how to reach the
    // interface outranks every sentence about the document**, because an
    // operator who cannot reach the interface cannot act on the others.
    //
    // Above the `Status::Open` guard, deliberately. Read mode is per
    // WINDOW rather than per document (`app::window` §3), so the last file
    // can be closed while it is on — and a bar that explained the way out
    // only when a document happened to be open would go silent in the state
    // where the window has the least in it.
    readmode::show(ui, ROW_HEIGHT_PTS);
    remote_item(ui);

    // With nothing open there is no page to number, no zoom to report
    // and no raster to have notes about. The bar still occupies its
    // height — that is the whole point of pinning it — but it draws no
    // control, because a control that cannot work is the placeholder the
    // project's invariants forbid.
    let Status::Open(doc) = status else {
        return;
    };

    gesture_captions(ui);
    left_half(ui, doc, owners);
    right_cluster(ui, doc, owners);
}

/// The transient captions for a page drag or a constrained canvas drag in flight.
fn gesture_captions(ui: &mut egui::Ui) {
    // **First on the left while a page drag is in flight**, ahead of
    // everything else the bar has to say.
    //
    // Rule 4's disclosure half for the drag: the caret drawn into the page
    // list and the page view says *where* graphically, and this says the
    // same thing in page numbers and document names, off-canvas. A
    // hairline between two near-identical drawing sheets is precise and
    // not checkable — `panels::pages` reached that conclusion first, for
    // its own caret, and a drag that can now cross documents needs the
    // sentence more, not less, because *which document* is a fact no caret
    // can carry.
    //
    // It also has to be here rather than only in the Pages panel,
    // because the panel can be **closed**. A drop onto the page view is a
    // complete gesture on its own — press in one document's page list,
    // spring a tab, release on the sheet — and the operator can perform
    // most of it with no page list on screen at all.
    //
    // First rather than last: a transient sentence about a gesture in
    // progress outranks four disclosures about things that have already
    // happened, and the left half of this bar yields right-to-left when it
    // runs out of room (see the cluster below), so a line added later
    // would be the one that got squeezed.
    //
    // Costs one `egui::Memory` lookup per frame when nothing is being
    // dragged, which is every frame but the handful the operator is
    // carrying something.
    if let Some(caption) = pdfcer_gui_base::pagedrag::phase(ui.ctx())
        .map(|p| pdfcer_gui_pages::text::doctabs::drag_caption(&p))
    {
        ui.label(caption);
        ui.separator();
    }

    // …and the same treatment for a CANVAS drag being constrained.
    //
    // `ui-conventions/drag-moves.md` D5's second clause: *the affordance
    // shows the constraint while it is active*, whose stated failure mode
    // is an operator who *"holds Shift, gets a result they did not expect,
    // and cannot tell whether the modifier did anything"*. The ghost shows
    // the object behaving; it cannot show that the KEY is why.
    //
    // Beside the page-drag caption rather than folded into it: they are the
    // same species of line — a transient caption about a gesture in
    // progress — and they cannot be live at once, because one drags pages
    // in a list and the other drags geometry on a sheet.
    //
    // It retires itself (`canvas::constrain::caption` compares a frame
    // stamp) so nothing here has to remember to clear it, and it cannot
    // change the bar's height: one label on the pinned row, exactly as its
    // neighbour.
    if let Some(caption) = pdfcer_gui_base::constrain::caption(ui.ctx()) {
        ui.label(caption);
        ui.separator();
    }
}

/// The left half: the selection readout and the disclosures, capped to the room the fixed controls leave.
fn left_half(ui: &mut egui::Ui, doc: &OpenDoc, owners: &mut Owners<'_>) {
    // FIRST on the left: what is selected.
    //
    // Ahead of the narrator because it is the answer to a question the
    // operator is actively asking — *what did I just click?* — where the
    // render notes are something pdfcer volunteers. When the bar runs out of
    // room the left is what yields, and within the left the volunteered
    // line should yield before the asked-for one.
    // The left half is capped at what the never-shed groups leave: past
    // it, a line or a decline's button is drawn under the zoom group and a
    // click on it lands on the zoom.
    let budget = (ui.available_width() - fitting::floor_width(&fitting_widths(ui.ctx()))).max(0.0);
    let mut disclosures = |ui: &mut egui::Ui| {
        selected::show(ui, doc);
        narration(ui, doc);
        standing_notes(ui, doc, owners);
    };
    if egui_shell::ribbon::phone::is_phone(ui.ctx()) {
        // A phone cannot fit the notes beside the controls: they scroll
        // sideways inside their budget instead of overprinting the zoom.
        egui::ScrollArea::horizontal()
            .max_width(budget)
            .show(ui, |ui| ui.horizontal(disclosures));
    } else {
        ui.scope(|ui| {
            ui.set_max_width(budget);
            disclosures(ui);
        });
    }
}

/// The narrator and the edit-epoch disclosures beside it.
fn narration(ui: &mut egui::Ui, doc: &OpenDoc) {
    // Left: the narrator, demoted behind a disclosure.
    notes::show(ui, doc, NOTES_WIDTH_FRACTION, ROW_HEIGHT_PTS);

    // …and beside it, what the last fill INFERRED — which is not
    // demoted, because it is not narration.
    //
    // Rule 4's surviving half: an inference the operator **cannot see**
    // still owes an off-canvas report. `applied_autosize` (pdfcer chose
    // the point size) and `unencodable_chars` (characters replaced with
    // `?`) are the only two facts a fill produces that are **not
    // re-derivable from the saved document** — afterwards they look
    // exactly like the author's own decision.
    //
    // The Forms panel shows them too, and that is not enough now that
    // filling also happens on the canvas: a fill can happen in **Read
    // mode with the panel closed**, and the disclosure would then be
    // reachable only by an operator who thought to switch modes and open
    // a panel to look for a message they were never told existed. That is
    // a silent inference, which is the one thing rule 4 forbids
    // outright.
    //
    // It is keyed on `edit_epoch`, so it says nothing about a document
    // that has moved on — an undo or any later edit retires it without
    // anything having to remember to.

    // …and the same obligation for the verbs that move geometry.
    //
    // A move or a delete sometimes has to change how an object is
    // *written* in order to express what the operator asked for — an `re`
    // rectangle becomes four explicit lines when one corner moves on its
    // own, because a rectangle can only describe a box. The picture is
    // identical and the bytes are not recoverable by dragging the corner
    // back, so this is the same species of fact as an inferred auto-size:
    // something pdfcer decided that the saved document cannot afterwards be
    // asked about.
    //
    // `pdfcer-core` returns these sentences and
    // `pdfcer_gui::app::actions::vector_edit` traces them. Tracing is
    // recording, not disclosing — that function's own header says so —
    // and this is where they are disclosed.
    //
    // Keyed on `edit_epoch` exactly as its neighbour is, and for the same
    // reason: an undo or any later edit retires the sentence without
    // anything having to remember to. The two can never both be live —
    // one edit bumps the epoch once and records at most one of them.
    disclosure::all(ui, doc);
}

/// The standing notes and the worded decline: why a gesture or mode is doing nothing.
fn standing_notes(ui: &mut egui::Ui, doc: &OpenDoc, owners: &mut Owners<'_>) {
    // …and the opposite speech act, in the same place.
    //
    // The three lines above all say *something happened*. This one says
    // *nothing happened*: a command was invoked and declined, because
    // there was nothing for it to act on. Today that is zoom-to-selection
    // with no resolvable bounds and no canvas — `canvas::zoom` returns
    // those outcomes and traces them, and this is where the dispatcher
    // turns one into a sentence instead of dropping it.
    //
    // It is drawn here rather than folded into `edit_disclosure` because
    // it is a **different store**, not a different message: a decline
    // changes no document, so `edit_epoch` never moves, and an
    // epoch-keyed decline would still be on screen forty gestures later.
    // It retires by the operator's next act instead — `page_box`'s clamp
    // note's rule, not the disclosures'. See `decline`'s header.
    //
    // It can coexist with an edit disclosure (an edit, then a deselect,
    // then the chord), and that is bounded rather than unbounded: each
    // line takes a fraction of what *remains*, so the left half converges
    // and the right-to-left cluster opposite is what yields — the same
    // behaviour the render-notes line has always had.
    // Before the decline note, because it outranks it: a decline
    // explains why one gesture did nothing, while this explains why
    // EVERY gesture will. An operator reading the bar because the
    // canvas stopped responding needs the general answer first.
    filter::empty_note(ui, *owners.filter);

    // …and the same species of fact about one DIRECTION — O186.
    //
    // *"Why will every zoom-in gesture do nothing?"*, which is the empty
    // filter's question narrowed to one axis, and it belongs here for the
    // same reason: between the general answer above and the
    // single-gesture answer below. An operator reading this bar because a
    // control stopped responding wants them in that order.
    //
    // It is deliberately NOT part of `decline::show`. The clamped region
    // zoom that module declines to word is a partial grant the zoom readout
    // already explains; this one the readout cannot explain, because the
    // number it shows did not move. That argument is in `rasterstop`'s
    // header, and beside `decline`'s own ruling, because those are the two
    // places the next reader will look.
    rasterstop::show(ui, doc);

    // …and the same species of fact about one MODE.
    //
    // Below `rasterstop` because that one explains why a gesture the
    // operator just made did nothing, and this one explains why a mode he
    // turned on some time ago is showing nothing — the first is the
    // answer to a question he is asking right now, the second to one he
    // may not have thought to ask yet.
    ocrlayer::show(ui, doc);

    pdfcer_gui_decline::show(ui, doc, owners.commands, owners.actions);
}

/// The right-hand fixed controls, shedding what the width cannot afford.
fn right_cluster(ui: &mut egui::Ui, doc: &OpenDoc, owners: &mut Owners<'_>) {
    // Right: the controls that must never move.
    //
    // Laid out RIGHT-TO-LEFT, so the group added FIRST is drawn
    // RIGHTMOST. The reading order on screen is therefore the reverse of
    // the call order below:
    //
    //     screen:  fit  │  zoom  │  page          (left → right)
    //     calls:   page │  zoom  │  fit           (first → last)
    //
    // The alternative — measuring the cluster and left-aligning it at a
    // computed offset — is the pattern `egui-shell`'s own dock notes call
    // out as fragile (`right − width` goes negative the moment the bar is
    // narrower than its content). A right-to-left layout cannot get that
    // wrong; it simply runs out of room, and the notes on the left are
    // what yields.
    // **WHAT THE BAR CAN AFFORD** — the paragraph above is about *which
    // layout*, and this is about *how much*, which no choice of layout
    // settles.
    //
    // At `ui_scale = 1.80` in an 1100 x 800 window — 611 points wide — the
    // fixed cluster needs 666 points. A right-to-left layout does not clip
    // to its parent; it runs past the left edge into negative coordinates,
    // which puts Find at x = -54 and the selection filter at x = -127,
    // both unreachable, with the left-hand notes drawn underneath the fit
    // group.
    //
    // `fitting` decides, and its header carries the whole argument —
    // including the clause that makes shedding legitimate at all: nothing
    // it may drop is the operator's last route to that capability, checked
    // against the real command registry rather than asserted.
    //
    // The widths come from **last frame's measured rects**, remembered in
    // `egui::Memory`. See `fitting`'s header on why that beats a
    // `min_width()` per group: the alternative is a second implementation
    // of egui's layout, and it would drift silently in the direction of a
    // bar that believes it fits.
    let widths = fitting_widths(&ui.ctx().clone());
    let shown = fitting::affordable(ui.available_width(), &widths);
    fitting::trace_shed(&shown);
    let mut measured = widths.clone();
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        fixed_groups(ui, doc, &shown, &mut measured, owners);
    });
    // Only the groups actually drawn are re-measured; a shed group keeps
    // its last known width, which is what lets the bar put it back when the
    // window widens again. Clearing it instead would make a shed group
    // "unmeasured", and an unmeasured group is shown unconditionally — so
    // the bar would flap between showing and hiding it every other frame.
    set_fitting_widths(&ui.ctx().clone(), &measured);
}

/// The fixed groups right to left, recording each drawn group's width.
fn fixed_groups(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    shown: &[fitting::Group],
    measured: &mut fitting::Widths,
    owners: &mut Owners<'_>,
) {
    // Unconditional — `fitting::affordable` always includes it, and the
    // call is written outside the loop so that stays true by
    // construction rather than by the list happening to start with it.
    let before = ui.available_width();
    page_box::group(ui, doc, owners.wheel_paging, owners.actions);
    measured.record(fitting::Group::Page, before - ui.available_width());

    for group in shown.iter().skip(1) {
        ui.separator();
        let before = ui.available_width();
        match group {
            fitting::Group::Zoom => zoom::group(ui, doc, owners.max_zoom_percent, owners.actions),
            fitting::Group::Fit => fit::group(ui, doc, owners.actions),
            // Drawn LEFTMOST but one of the right-hand cluster — which
            // is where §6 lists it: "Find toggle, actual size, fit
            // width, fit page, zoom, page". The call order here is the
            // reverse of the reading order on screen; see the comment
            // above this block.
            fitting::Group::Find => find_group(ui, owners.find),
            // To Find's LEFT — the left end of the fixed cluster, which
            // is the closest a right-to-left layout can put it to the
            // canvas it governs. Everything to its right is about the
            // VIEW (zoom, fit, which page); this is the only control on
            // the bar that changes what the pointer does, so it sits at
            // the boundary between the two rather than inside the view
            // group.
            fitting::Group::Filter => {
                let _ = filter::show(ui, owners.filter);
            }
            // Unreachable: `affordable` returns a prefix beginning with
            // `Page`, and the loop skips it. Written as a no-op rather
            // than `unreachable!()` because a panic in a status bar is
            // a far worse outcome than a missing page number, and the
            // prefix property has its own test.
            fitting::Group::Page => {}
        }
        measured.record(*group, before - ui.available_width());
    }
}

/// Trace the bar's steady state, de-duplicated on the rendered line.
pub(super) fn trace_status(status: &Status) {
    if let Status::Open(doc) = status {
        pdfcer_gui_base::diag::trace_changed(STATUS_SLOT, || {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                // `wheel=` carries the O30 preference, because a driven
                // check that TOGGLES a persisted setting has to be able to
                // normalise it first. Without it the second run of such a
                // check inherits the first run's choice and reports the
                // default as broken. A setting a check can change is a
                // setting the trace must state.
                "status page={} pages={} zoom={} fit={:?} wheel={}",
                doc.view.page_index,
                doc.pages.len(),
                doc.view.zoom_percent(doc.current_unit()),
                doc.view.fit,
                doc.prefs.wheel_paging.key(),
            )
        });
    }
}
