//! # `pdfcer-gui-statusbar` — the status bar: the narrator on the left, the constant controls on the right
//!
//! `RIBBON_IA.md` §6 specifies this surface in one paragraph, and the
//! paragraph contains the whole design:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/mod.md`.

/// **What the file contradicted itself about** — the one reading of
/// `Document::load_anomalies()` that both the bar's census line and the
/// Document-properties list are drawn from. See its header for why the
/// derivation is shared and why it carries no `edit_epoch` key.
use pdfcer_gui_docprops::anomalycensus as anomalies;
#[cfg(test)]
mod anomalies_tests;
mod disclosure;
// The four named zoom levels -- Actual size, Fit width, Fit height, Fit page.
// See its header for the layout rule.
mod fit;
/// **What the bar can afford when the window is narrow** — the shed rule, and
/// the reachability clause that makes shedding legitimate.
use crate::statusfitting as fitting;
#[cfg(test)]
mod fitting_tests;
/// **Where the OCR blend sits, and whether the page has anything to blend.**
mod ocrlayer;
/// Page navigation and the editable page-number box. See this module's
/// header for the seam, and that one's for the control.
mod page_box;
/// The page box's egui id, so a test can give it focus.
pub use page_box::PAGE_BOX_ID;
/// The bar's row content, section by section.
mod parts;
/// **How to get the application back** — the read-mode exit statement.
mod readmode;
/// **What is selected, said in words** — the readout that turns *"all I get is
/// the page selected"* into a diagnosis. See its header.
mod selected;

/// The worded decline — a command that was invoked and did not run.
pub mod decline;

/// The narrator — the render-diagnostics disclosure and its one line.
use pdfcer_gui_shelldialogs::notes;

use egui::{Align, Layout, Vec2};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::Status;
use pdfcer_gui_base::pick::PickFilter;
use pdfcer_gui_textedit::find::FindState;
use pdfcer_gui_textedit::text::find as t_find;

/// The **Select** popup — what a click on the page may land on (O17).
pub mod filter;
/// The **maximum-zoom** popup, behind the zoom readout — O24, and the
/// operator's *"put the max zoom setting on the bar at the bottom"*.
pub mod maxzoom;
/// **Why zooming in stopped** — O186's fourth clause, the one sentence that
/// keeps the learned raster ceiling from being a control that silently stops
/// responding.
pub mod rasterstop;
/// The zoom controls and the maximum-zoom popup the readout opens.
///
/// Split out under R2 when the popup pushed this file over 1,500 lines;
/// its header carries why the seam is a real one rather than arbitrary.
pub mod zoom;

/// What the status bar can afford to show when the window is narrow.
pub mod statusfitting;

// ---------------------------------------------------------------------------
// Geometry — see the R128 section of the module docs
// ---------------------------------------------------------------------------

/// The exact outer height, in egui points, the status panel must be given.
pub const HEIGHT_PTS: f32 = 30.0;

/// **The panel's height for a given theme** — use this, not [`HEIGHT_PTS`].
///
/// # Why the constant is not enough on its own
///
/// [`HEIGHT_PTS`] is `ROW_HEIGHT_PTS` (24) plus egui's frame margins — an
/// arithmetic that is correct **only if the bar's controls are 24 points
/// tall**. They are not. `egui_shell::theme::Metrics::control_height` is
/// **28** in the shipped preset, and a button adds its own padding on top, so
/// the zoom stepper and the Find toggle lay out at **30 points** inside a
/// panel whose content box is 26.
///
/// Measured, at both scales, on a real window:
///
/// ```text
/// ui_scale 1.00, 1600x1000 client:  status-bar  972.0 .. 1002.0   2 pt past the bottom
/// ui_scale 1.80, 1100x800  client:  status-bar  416.4 ..  446.4   2 pt past 444.4
/// ```
///
/// Size the panel from the constant and the bottom two points of two controls
/// fall off the window, at every UI scale.
///
/// ## Why no unit test sees it, which is the transferable part
///
/// [`tests::the_bar_is_exactly_as_tall_open_as_closed`] asserts exactly this
/// property — *"the bar's content overflowed its allocated row"* — and it
/// **passes either way**. It builds an `egui::Context::default()`, which
/// carries egui's own default spacing and **not this application's theme**. In
/// that context the controls really are under 24 points and the assertion is
/// true.
///
/// That is R1's founding shape verbatim: *the only test of that function builds
/// a bare `egui::Context`, so the condition that breaks the real app cannot
/// occur in the harness.* A bar measured in a world with no theme in it is not
/// measured.
///
/// # Why a function and not a bigger constant
///
/// Because the number is a property of the **theme**, and this project ships
/// more than one preset. A constant large enough for the tallest preset would
/// waste canvas on the others and would silently become wrong again the next
/// time a preset raised its control height. Taking it from `Metrics` means the
/// two move together by construction.
///
/// **R128 is untouched.** The rule is that the bar's height must not depend
/// on *what there is to show* — a disclosure opening, a document loading, a
/// note appearing. It may depend on the theme, which changes only when the
/// operator changes it, and which re-lays the whole application out anyway.
/// The panel frame's inner margin, top plus bottom, in points.
///
/// egui's `Frame::side_top_panel` insets its content by 2 points above and
/// below, so a panel of height `h` has `h - FRAME_MARGIN_PTS` to lay out in.
/// Named because both [`height_for`] and the test that guards it need the same
/// number, and a test that used a different one would be measuring a different
/// panel.
pub const FRAME_MARGIN_PTS: f32 = 4.0;

#[must_use]
pub fn height_for(theme: &egui_shell::theme::Theme) -> f32 {
    // A button is its control height plus egui's `button_padding.y` on each
    // side. Two points is `Theme::apply`'s setting; taken as a constant rather
    // than read back from the style because this is called before the frame's
    // `Ui` exists.
    const BUTTON_PADDING_Y: f32 = 2.0;
    // egui's `Frame::side_top_panel` inner margin, above and below, plus room
    // for the panel's separator stroke. The same slack [`HEIGHT_PTS`]'s doc
    // describes, which was right about the margins and wrong about the row.
    const FRAME_SLACK: f32 = FRAME_MARGIN_PTS + 2.0;
    let control = theme.metrics.control_height + BUTTON_PADDING_Y * 2.0;
    // `.max(ROW_HEIGHT_PTS)` so a theme with unusually short controls still
    // gets the row the layout allocates, which is what everything else in this
    // file is written against.
    control.max(ROW_HEIGHT_PTS) + FRAME_SLACK
}

/// The height of the single row every control is laid out inside.
pub const ROW_HEIGHT_PTS: f32 = 24.0;

/// The panel must be taller than the row it contains, or the bar's own
/// content is clipped by the frame that is supposed to hold it.
const _: () = assert!(
    HEIGHT_PTS > ROW_HEIGHT_PTS,
    // ui-text-exempt: compile-error text, never displayed in the UI
    "the panel height must leave room for its own inner margin"
);

/// The **floor** under the zoom readout's reserve, and only the floor.
const ZOOM_READOUT_WIDTH_PTS: f32 = 46.0;

/// The share of the bar the render-notes line may occupy before eliding.
pub(crate) const NOTES_WIDTH_FRACTION: f32 = 0.45;

// ---------------------------------------------------------------------------
// Named regions — see `pdfcer_gui_base::diag::ui_rect` for the contract and the naming
// rule ("a stable, lowercase, hyphenated noun for the thing an operator
// would point at"). These names are matched literally by `tools/ui-verify`,
// so renaming one silently un-aims whatever check was measuring it.
// ---------------------------------------------------------------------------

/// The strip the bar's content occupies.
const REGION_BAR: &str = "status-bar"; // ui-text-exempt: trace region name, never displayed

/// The last fill's rule-4 disclosure, when one is live for this revision.
pub(crate) const REGION_FILL_DISCLOSURE: &str = "status-group:fill-disclosure"; // ui-text-exempt: trace region name, never displayed

/// The last vector edit's rule-4 disclosure, when one is live for this
/// revision.
pub(crate) const REGION_EDIT_DISCLOSURE: &str = "status-group:edit-disclosure"; // ui-text-exempt: trace region name, never displayed

/// See [`recovered_disclosure`].
pub(crate) const REGION_RECOVERED: &str = "status-group:recovered"; // ui-text-exempt: trace region name, never displayed
/// The *"this file contradicted itself and pdfcer decided"* line.
pub(crate) const REGION_LOAD_ANOMALIES: &str = "status-group:load-anomalies"; // ui-text-exempt: trace region name, never displayed
/// The blend-space disclosure's rect, for `ui-verify`.
///
/// A published region name is a cross-repo stability contract with the
/// harness: renaming it turns a check into a skip rather than a failure.
pub(crate) const REGION_BLEND_SPACE: &str = "status-group:blend-space"; // ui-text-exempt: trace region name, never displayed
/// The "some spot inks are drawn as process colour" line.
pub(crate) const REGION_SPOTS_FLATTENED: &str = "status-group:spots-flattened"; // ui-text-exempt: trace region name, never displayed
/// The "form fields drawn from their values" line (`/NeedAppearances`).
pub(crate) const REGION_FIELDS_REDRAWN: &str = "status-group:fields-redrawn"; // ui-text-exempt: trace region name, never displayed
/// The "the picture is still being drawn" line (`OPERATOR_REQUESTS.md` O63).
pub(crate) const REGION_CATCHING_UP: &str = "status-group:catching-up"; // ui-text-exempt: trace region name, never displayed
/// The "your typing is shown in a stand-in font" line, while a draft is open.
pub(crate) const REGION_PREVIEW_FALLBACK: &str = "status-group:preview-fallback"; // ui-text-exempt: trace region name, never displayed
/// The "the pasted lines were joined" / "Tab was typed as spaces" line.
pub(crate) const REGION_DRAFT_NOTE: &str = "status-group:draft-note"; // ui-text-exempt: trace region name, never displayed
/// The "line weights are off, so this is not what will print" line —
/// `OPERATOR_REQUESTS.md` **O137**.
pub(crate) const REGION_LINE_WEIGHTS: &str = "status-group:line-weights"; // ui-text-exempt: trace region name, never displayed
/// The "tiny details are being skipped" line, while `view.skip_tiny_details` is on.
pub(crate) const REGION_TINY_DETAILS: &str = "status-group:tiny-details"; // ui-text-exempt: trace region name, never displayed
/// The "overprint preview is off" line, while the page asks for overprint.
pub(crate) const REGION_OVERPRINT: &str = "status-group:overprint"; // ui-text-exempt: trace region name, never displayed
/// The "overprint preview is on because Automatic could not check" line.
pub(crate) const REGION_OVERPRINT_UNKNOWN: &str = "status-group:overprint-unknown"; // ui-text-exempt: trace region name, never displayed
/// The "separation preview is on" line, while Output Preview draws in ink.
pub(crate) const REGION_OUTPUT_PREVIEW: &str = "status-group:output-preview"; // ui-text-exempt: trace region name, never displayed

/// `Actual size · Fit width · Fit page`.
const REGION_FIT: &str = "status-group:fit"; // ui-text-exempt: trace region name, never displayed

/// `−  ⟨percent⟩  +`.
const REGION_ZOOM: &str = "status-group:zoom"; // ui-text-exempt: trace region name, never displayed

/// Prefix for one row of the open maximum-zoom popup:
/// `status-maxzoom-row:<index>`.
const REGION_MAXZOOM_ROW: &str = "status-maxzoom-row"; // ui-text-exempt: trace region name, never displayed

/// The Find toggle.
const REGION_FIND: &str = "status-group:find"; // ui-text-exempt: trace region name, never displayed

/// The selection-filter button — the CLOSED control, not its popup.
const REGION_FILTER: &str = "status-group:filter"; // ui-text-exempt: trace region name, never displayed

/// The standing line shown when the filter has left nothing selectable.
const REGION_FILTER_EMPTY: &str = "status-group:filter-empty"; // ui-text-exempt: trace region name, never displayed

/// Prefix for one row of the open filter popup: `status-filter-row:<index>`.
const REGION_FILTER_ROW: &str = "status-filter-row"; // ui-text-exempt: trace region name, never displayed

/// The popup's **All** button.
///
/// Published so a driven check can reach a known filter state without knowing
/// which class the fixture's object belongs to — see [`filter::show`].
const REGION_FILTER_ALL: &str = "status-filter-all"; // ui-text-exempt: trace region name, never displayed

/// The popup's **None** button — the twin of [`REGION_FILTER_ALL`].
const REGION_FILTER_NONE: &str = "status-filter-none"; // ui-text-exempt: trace region name, never displayed

/// Trace slot for the bar's steady state, de-duplicated on the rendered line.
const STATUS_SLOT: &str = "status"; // ui-text-exempt: trace slot name, never displayed

// ---------------------------------------------------------------------------
// The bar
// ---------------------------------------------------------------------------

/// Draw the status bar.
///
/// Call it inside a bottom panel pinned to [`HEIGHT_PTS`]:
///
/// ```ignore
/// egui::Panel::bottom("status")
///     .exact_size(crate::HEIGHT_PTS)
///     .show(ui, |ui| crate::show(ui, &self.status, &mut actions));
/// ```
///
/// Composition order matters, and the rule is already written down in
/// `pdfcer_gui::app`'s header: *a full-width bar must be added **before** any side
/// panel, or it starts at the side panel's edge instead of spanning the
/// window. A status bar that does not span the window is not a status bar.*
/// So this belongs with the ribbon, above the docks, and the `CentralPanel`
/// stays last because it takes whatever is left.
///
/// Raises actions and mutates nothing — see the module docs.
#[allow(clippy::too_many_arguments)] // each is a separate owner's state the bar edits
pub fn show(
    ui: &mut egui::Ui,
    status: &Status,
    // The registry, so a decline offers a remedy only this build registers.
    commands: &egui_shell::CommandRegistry,
    find: &mut FindState,
    filter: &mut PickFilter,
    // The operator's configured maximum zoom, edited by the popup behind
    // the zoom readout. Threaded like `filter`, and persisted by the caller
    // for the same reason — see `app::frame`'s status-bar block.
    max_zoom_percent: &mut f32,
    wheel_paging: &mut pdfcer_gui_prefs::prefs::WheelPaging,
    remote_item: &mut dyn FnMut(&mut egui::Ui),
    actions: &mut Vec<Action>,
) {
    // One allocated row, of a height that does not depend on what there is
    // to show. R128; see the module docs for the measurement.
    let row = Vec2::new(ui.available_width(), ROW_HEIGHT_PTS);
    let mut owners = parts::Owners {
        commands,
        find,
        filter,
        max_zoom_percent,
        wheel_paging,
        actions,
    };
    let bar = ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
        parts::row(ui, status, remote_item, &mut owners);
    });

    // The content strip, not the panel: a legibility check wants the pixels
    // the bar actually drew into. See `pdfcer_gui_base::diag::ui_rect` on why the
    // application measures this rather than the harness computing a fraction
    // of the window.
    pdfcer_gui_base::diag::ui_rect(REGION_BAR, bar.response.rect);

    parts::trace_status(status);
}

// ---------------------------------------------------------------------------
// Left — the narrator
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Right — find
// ---------------------------------------------------------------------------

/// The Find toggle, and the whole of what this bar knows about searching.
fn fitting_id() -> egui::Id {
    egui::Id::new("status.fitting.widths") // ui-text-exempt: a memory key, never displayed
}

/// What each group of the fixed cluster occupied last frame.
fn fitting_widths(ctx: &egui::Context) -> fitting::Widths {
    ctx.data_mut(|d| d.get_temp::<fitting::Widths>(fitting_id()))
        .unwrap_or_default()
}

/// Remember this frame's measurements for the next one.
fn set_fitting_widths(ctx: &egui::Context, widths: &fitting::Widths) {
    ctx.data_mut(|d| d.insert_temp(fitting_id(), widths.clone()));
}

fn find_group(ui: &mut egui::Ui, find: &mut FindState) {
    let rect = ui
        .scope(|ui| {
            if ui
                .selectable_label(find.is_open(), t_find::toggle())
                .on_hover_text(t_find::toggle_tooltip())
                .clicked()
            {
                let open = find.toggle();
                pdfcer_gui_base::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!("find-toggled open={open} by=status-bar")
                });
            }
        })
        .response
        .rect;
    pdfcer_gui_base::diag::ui_rect(REGION_FIND, rect);
}

// ---------------------------------------------------------------------------
// Right — fit

/// Fixtures the bar's own tests and [`page_box`]'s tests both need.
/// Frame drivers for the bar, for this crate's tests and `pdfcer-gui`'s.
#[cfg(any(test, feature = "test-fixtures"))]
pub mod test_support {
    use super::{Action, PickFilter, Status, show};
    use egui::{Context, Event, Key, Modifiers, RawInput};
    use pdfcer_gui_base::opendoc::fixtures::{FOUR_PAGES, open_fixture};

    /// An application status with the four-page fixture open.
    pub fn opened() -> Status {
        Status::Open(Box::new(open_fixture(FOUR_PAGES)))
    }

    /// Run one frame of the bar and return the actions it raised.
    pub fn frame(ctx: &Context, status: &Status, input: RawInput) -> Vec<Action> {
        let mut actions = Vec::new();
        // A throwaway `FindState`: these tests are about the bar's own
        // controls, and the Find toggle writes its state directly rather than
        // raising an action, so nothing they assert can reach it.
        let mut find = pdfcer_gui_textedit::find::FindState::default();
        let mut filter = PickFilter::default();
        let mut max_zoom = pdfcer_gui_prefs::prefs::DEFAULT_MAX_ZOOM_PERCENT;
        let _ = ctx.run_ui(input, |ui| {
            show(
                ui,
                status,
                &egui_shell::CommandRegistry::new(),
                &mut find,
                &mut filter,
                &mut max_zoom,
                &mut pdfcer_gui_prefs::prefs::WheelPaging::default(),
                &mut |_| {},
                &mut actions,
            )
        });
        actions
    }

    /// Build a `RawInput` carrying one key press.
    pub fn key_press(key: Key, modifiers: Modifiers) -> RawInput {
        RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            modifiers,
            ..Default::default()
        }
    }

    /// One frame of the bar, measured: how tall it was, and how many shapes
    /// it painted.
    pub fn bar_frame(ctx: &Context, status: &Status) -> Option<(f32, usize)> {
        let mut height = f32::NAN;
        let mut find = pdfcer_gui_textedit::find::FindState::default();
        let mut filter = PickFilter::default();
        let mut max_zoom = pdfcer_gui_prefs::prefs::DEFAULT_MAX_ZOOM_PERCENT;
        let output = ctx.run_ui(RawInput::default(), |ui| {
            let mut actions = Vec::new();
            height = ui
                .scope(|ui| {
                    show(
                        ui,
                        status,
                        &egui_shell::CommandRegistry::new(),
                        &mut find,
                        &mut filter,
                        &mut max_zoom,
                        &mut pdfcer_gui_prefs::prefs::WheelPaging::default(),
                        &mut |_| {},
                        &mut actions,
                    )
                })
                .response
                .rect
                .height();
        });
        height.is_finite().then_some((height, output.shapes.len()))
    }

    /// Two frames, reporting the second.
    pub fn settled_bar_frame(ctx: &Context, status: &Status) -> Option<(f32, usize)> {
        let _ = bar_frame(ctx, status);
        bar_frame(ctx, status)
    }
}

#[cfg(test)]
mod tests;
