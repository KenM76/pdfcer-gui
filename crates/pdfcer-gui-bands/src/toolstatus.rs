//! # `toolstatus` — the one line naming the armed tool and what it does next
//!
//! [`banner`] draws the strip at the foot of the right dock: the tool's name, a
//! sentence about the next press, and a button that puts the tool down.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-bands/toolstatus.md`.

use egui::Ui;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::tool as t;
use pdfcer_gui_base::{diag, text::pathedit};
use pdfcer_gui_canvas::placing::PlaceKind;
use pdfcer_gui_canvas::tool::CanvasTool;
use pdfcer_gui_chrome::menuhost::MenuHost;
use pdfcer_gui_chrome::text::toolstatus as ts;
use pdfcer_gui_markuptools::markup::vertex;
use pdfcer_gui_measure::measure::MeasureKind;
use pdfcer_gui_measure::text::tool::measure_instruction;
use pdfcer_gui_prefs::markupkind::MarkupKind;
use pdfcer_gui_textedit::TextEditKind;

/// The height the right dock reserves for the strip, in points.
pub const BANNER_HEIGHT_PTS: f32 = 26.0;

/// The region the strip publishes when it has drawn.
pub const REGION: &str = "toolstatus"; // ui-text-exempt: trace region name, never displayed
/// The region the *Put this tool down* button publishes.
pub const REGION_PUT_DOWN: &str = "toolstatus.put_down"; // ui-text-exempt: trace region name, never displayed

/// The ids of the commands that arm the drawing and measuring tools, from the
/// application's command register.
#[derive(Clone, Copy)]
pub struct ArmingCommands {
    /// The command arming a markup kind.
    pub markup: fn(MarkupKind) -> &'static str,
    /// The command arming a measure kind; empty for one no command arms.
    pub measure: fn(MeasureKind) -> &'static str,
}

/// Draw the strip into the banner `Ui` the dock reserved; nothing without a
/// document. `sweeps_text` is whether the Select filter's Characters row is on.
pub fn banner(
    ui: &mut Ui,
    doc: Option<&OpenDoc>,
    host: Option<&MenuHost<'_>>,
    sweeps_text: bool,
    arming: ArmingCommands,
) {
    let Some(doc) = doc else {
        return;
    };
    let ctx = ui.ctx().clone();
    let armed = pdfcer_gui_canvas::tool::selected(&ctx);
    let (primary, secondary) = sentence(&ctx, doc, armed, sweeps_text);
    let line = match name_of(armed, host, arming) {
        Some(name) => ts::status_line(name, &primary),
        None => primary.clone(),
    };
    let hover = match &secondary {
        Some(extra) => format!("{line}\n\n{extra}"),
        None => line.clone(),
    };
    diag::trace_changed("tool-status", || {
        // ui-text-exempt: diagnostic trace of the displayed sentence.
        format!("tool-status text={line}")
    });

    // The button is laid out before the sentence: `truncate` takes all the width
    // it is given, so a sentence laid out first pushes the button off the end.
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if armed != CanvasTool::Select {
            put_down(ui, &ctx);
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            // `truncate`, never `wrap`: the dock reserved one line, and a second
            // would be clipped away. The full text is on hover.
            let response = ui
                .add(egui::Label::new(egui::RichText::new(&line).small()).truncate())
                .on_hover_text(&hover)
                .on_hover_text(ts::status_tooltip());
            diag::ui_rect_visible(REGION, response.rect, ui.clip_rect());
        });
    });
}

/// The *Put this tool down* button.
fn put_down(ui: &mut Ui, ctx: &egui::Context) {
    let response = ui
        .button(t::put_down_button())
        .on_hover_text(t::put_down_hint());
    diag::ui_rect_visible(REGION_PUT_DOWN, response.rect, ui.clip_rect());
    if response.clicked() {
        diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "tool-panel-put-down".to_owned()
        });
        pdfcer_gui_canvas::tool::select(ctx, CanvasTool::Select);
    }
}

/// The armed tool's name, read from the command registry.
fn name_of<'a>(
    tool: CanvasTool,
    host: Option<&'a MenuHost<'_>>,
    arming: ArmingCommands,
) -> Option<&'a str> {
    host?.label(command_for(tool, arming)?)
}

/// The strip's sentence, and the second one its hover adds.
fn sentence(
    ctx: &egui::Context,
    doc: &OpenDoc,
    tool: CanvasTool,
    sweeps_text: bool,
) -> (String, Option<String>) {
    if pdfcer_gui_canvas::pathextend::active(ctx) {
        return (pathedit::continue_prompt().to_owned(), None);
    }
    let both = |line: &str, extra: &str| (line.to_owned(), Some(extra.to_owned()));
    match tool {
        CanvasTool::Select => (pointer_sentence(ctx, sweeps_text).to_owned(), None),
        CanvasTool::Node => both(t::node_instruction(), t::node_shift()),
        CanvasTool::Hand => both(t::hand_instruction(), t::hand_borrow()),
        CanvasTool::Text if !sweeps_text => (t::pointer_no_text().to_owned(), None),
        CanvasTool::Text => {
            // Only where plain Select does not already sweep text does arming
            // this take anything away.
            let extra = pdfcer_gui_canvas::tool::capabilities(ctx)
                .edit_content
                .then(|| t::text_select_takes_the_press().to_owned());
            (t::text_select_instruction().to_owned(), extra)
        }
        CanvasTool::Form(kind) => both(t::form_instruction(), t::form_kind_hint(kind)),
        CanvasTool::Place(kind) => (place_sentence(kind).to_owned(), None),
        CanvasTool::Snapshot => both(t::snapshot_instruction(), t::snapshot_stays()),
        CanvasTool::InkPicker => pdfcer_gui_canvas::inkpick::sentence(ctx, doc),
        CanvasTool::TextAnnot(kind) => {
            both(t::text_annot_instruction(kind), t::text_annot_release())
        }
        CanvasTool::TextEdit(kind) => (text_edit_sentence(ctx, kind).to_owned(), None),
        CanvasTool::Markup(kind) => (markup_sentence(ctx, kind), None),
        CanvasTool::Measure(kind) => (measure_sentence(ctx, doc, kind), None),
    }
}

/// What a plain drag means with no tool armed: it marquees objects where
/// content may be edited and sweeps text where it may not.
fn pointer_sentence(ctx: &egui::Context, sweeps_text: bool) -> &'static str {
    if pdfcer_gui_canvas::tool::capabilities(ctx).edit_content {
        t::pointer_edit()
    } else if sweeps_text {
        t::pointer_reading()
    } else {
        t::pointer_no_text()
    }
}

/// The placement gesture. Nothing else states it, or its way out: the window
/// that asked for the placement hides itself.
fn place_sentence(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Image => pdfcer_gui_objectverbs::text::placing::armed_instruction(),
        PlaceKind::Link => pdfcer_gui_properties::text::linkedit::armed_instruction(),
    }
}

/// Live when there is a caret, the instruction before there is one.
fn text_edit_sentence(ctx: &egui::Context, kind: TextEditKind) -> &'static str {
    if matches!(pdfcer_gui_textedit::read(ctx), Some(d) if d.kind == kind) {
        t::text_edit_live()
    } else {
        t::text_edit_instruction(kind)
    }
}

/// The count of corners while a shape is being clicked out, the instruction
/// otherwise.
fn markup_sentence(ctx: &egui::Context, kind: MarkupKind) -> String {
    match vertex::read(ctx) {
        Some(run) if run.kind == kind && run.in_progress() => {
            t::vertices_placed(run.vertices.len())
        }
        _ => t::markup_instruction(kind).to_owned(),
    }
}

/// The running result for a measure tool that has one, the instruction for the
/// rest.
fn measure_sentence(ctx: &egui::Context, doc: &OpenDoc, kind: MeasureKind) -> String {
    match kind {
        MeasureKind::Perimeter => perimeter_stage(ctx, doc),
        MeasureKind::Area => area_stage(ctx, doc),
        MeasureKind::Circular => circular_stage(ctx, doc),
        _ => measure_instruction(kind).to_owned(),
    }
}

/// The perimeter tool's live sentence: the instruction before the first click,
/// the running total after it.
fn perimeter_stage(ctx: &egui::Context, doc: &OpenDoc) -> String {
    let instruction = || measure_instruction(MeasureKind::Perimeter).to_owned();
    let Some(st) = pdfcer_gui_measure::measure::read(ctx) else {
        return instruction();
    };
    let picked = st.perimeter.points().len();
    if picked == 0 {
        return instruction();
    }
    let model = doc.session.dimensions().dimension_model();
    let (Some(group), Some(page)) = (model.group(st.group), doc.pages.get(st.page_index)) else {
        return instruction();
    };
    let shown = pdfcer_dimension::format_measurement_on(
        page,
        st.perimeter.length_points(),
        group.scale,
        group.format,
    );
    t::measure_perimeter_live(picked, &shown.text)
}

/// The area tool's live sentence: the instruction before three corners, the
/// enclosed area from then on, as `DimensionKind::display_on` states it under
/// the page's `/UserUnit` (squared).
fn area_stage(ctx: &egui::Context, doc: &OpenDoc) -> String {
    let instruction = || measure_instruction(MeasureKind::Area).to_owned();
    let Some(st) = pdfcer_gui_measure::measure::read(ctx) else {
        return instruction();
    };
    let picked = st.perimeter.points().len();
    if picked < 3 {
        return instruction();
    }
    let model = doc.session.dimensions().dimension_model();
    let (Some(group), Some(page), Some(outline)) = (
        model.group(st.group),
        doc.pages.get(st.page_index),
        st.perimeter.author_area(),
    ) else {
        return instruction();
    };
    let shown = outline.display_on(page.user_unit, group.scale, group.format);
    t::measure_area_live(picked, &shown.text)
}

/// The radius/diameter tool's live sentence: the instruction before the first
/// click, the count and the current fit after it.
fn circular_stage(ctx: &egui::Context, doc: &OpenDoc) -> String {
    let Some(st) = pdfcer_gui_measure::measure::read(ctx) else {
        return measure_instruction(MeasureKind::Circular).to_owned();
    };
    let picked = st.circular.point_count();
    if picked == 0 {
        return measure_instruction(MeasureKind::Circular).to_owned();
    }
    let Some(fit) = st.circular.fit() else {
        return t::measure_circular_needs_more(picked);
    };
    let model = doc.session.dimensions().dimension_model();
    let (Some(group), Some(page)) = (model.group(st.group), doc.pages.get(st.page_index)) else {
        return t::measure_circular_needs_more(picked);
    };
    let value = if st.circular.show_diameter {
        fit.radius * 2.0
    } else {
        fit.radius
    };
    let shown = pdfcer_dimension::format_measurement_on(page, value, group.scale, group.format);
    t::measure_circular_live(picked, &shown.text)
}

/// The command that arms `tool`, if one does.
fn command_for(tool: CanvasTool, arming: ArmingCommands) -> Option<&'static str> {
    match tool {
        // ui-text-exempt: command ids, never displayed
        CanvasTool::Select => Some("view.tool_select"),
        CanvasTool::Node => Some("view.tool_node"),
        CanvasTool::Hand => Some("view.tool_hand"),
        CanvasTool::Snapshot => Some("view.tool_snapshot"),
        CanvasTool::InkPicker => Some("tools.ink_picker"),
        CanvasTool::Text => Some("view.tool_text"),
        CanvasTool::Markup(kind) => Some((arming.markup)(kind)),
        CanvasTool::Form(kind) => Some(kind.command_id()),
        // Armed from inside a dialog, so there is no command to name.
        CanvasTool::Place(_) => None,
        CanvasTool::Measure(kind) => {
            let id = (arming.measure)(kind);
            (!id.is_empty()).then_some(id)
        }
        CanvasTool::TextAnnot(kind) => Some(kind.command()),
        CanvasTool::TextEdit(TextEditKind::Edit) => Some("edit.text"),
        CanvasTool::TextEdit(TextEditKind::Add) => Some("edit.add_text"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two regions are distinct and neither collides with a panel's.
    #[test]
    fn the_regions_are_their_own_names() {
        assert_ne!(REGION, REGION_PUT_DOWN);
        assert!(REGION_PUT_DOWN.starts_with(REGION));
        assert!(!REGION.starts_with("panel:"));
    }

    /// The reserved height is inside the band `egui-shell` will honour at a
    /// realistic window, so the strip cannot silently resolve to nothing.
    #[test]
    fn the_reserved_height_survives_the_shells_clamp() {
        let resolved = egui_shell::dock::banner::resolve_height(BANNER_HEIGHT_PTS, 800.0);
        assert!(
            (resolved - BANNER_HEIGHT_PTS).abs() < f32::EPSILON,
            "the dock would clamp the strip to {resolved} pt"
        );
    }

    /// Every tool a command arms is named, and the scale kind, which none arms,
    /// is not.
    #[test]
    fn only_the_two_dialog_armed_tools_have_no_command() {
        let arming = ArmingCommands {
            markup: |_| "markup.stub",
            measure: |kind| match kind {
                MeasureKind::Scale => "",
                _ => "measure.stub",
            },
        };
        let named = [
            CanvasTool::Select,
            CanvasTool::Node,
            CanvasTool::Hand,
            CanvasTool::Snapshot,
            CanvasTool::InkPicker,
            CanvasTool::Text,
            CanvasTool::TextEdit(TextEditKind::Add),
            CanvasTool::TextEdit(TextEditKind::Edit),
            CanvasTool::Measure(MeasureKind::Linear),
            CanvasTool::Measure(MeasureKind::Perimeter),
            CanvasTool::Measure(MeasureKind::Area),
            CanvasTool::Measure(MeasureKind::Circular),
        ];
        for tool in named {
            assert!(
                command_for(tool, arming).is_some_and(|id| !id.is_empty()),
                "{tool:?} lost the command that names it"
            );
        }
        assert_eq!(
            command_for(CanvasTool::Measure(MeasureKind::Scale), arming),
            None,
            "the scale kind is armed from inside a window and names no command"
        );
    }
}
