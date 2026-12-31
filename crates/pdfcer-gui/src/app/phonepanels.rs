//! The dock panels in the phone layout (`MOBILE_DESIGN.md` §3): a row of the
//! mode's panels under the app bar, and the chosen one as a half-height sheet
//! over the bottom bar, so the page and its selection stay visible above it.
//! The sheet draws the same `panels::show` body the dock does.

use egui_shell::dock::PanelId;

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use pdfcer_gui_chrome::text::phone as t;

/// Region of the panel row.
const REGION_ROW: &str = "phone.panels";
/// Region of the open panel's sheet.
const REGION_SHEET: &str = "phone.panel-sheet";
/// Height of the panel row, in points: Android's 48 dp touch target.
const ROW_HEIGHT: f32 = 48.0;
/// The share of the window the open sheet takes.
const SHEET_SHARE: f32 = 0.5;

impl PdfcerApp {
    /// The panel row, and the sheet of the panel chosen in it.
    pub(super) fn phone_panels(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        self.follow_ribbon_mode(ui.ctx());
        let offered: Vec<(PanelId, String)> = self
            .dock
            .layout()
            .docked_panels()
            .filter_map(|id| {
                let label = self.panel_registry.get(id.as_str())?.label.clone();
                Some((id.clone(), label))
            })
            .collect();
        if self
            .phone_panel
            .as_ref()
            .is_some_and(|open| !offered.iter().any(|(id, _)| id == open))
        {
            self.phone_panel = None;
        }
        // One sheet at a time: a panel click closes the tool sheet, so a tool
        // sheet open beside a panel was opened after it and wins.
        if self.phone.sheet_open {
            self.phone_panel = None;
        }
        if offered.is_empty() {
            return;
        }
        egui::Panel::top("pdfcer/phone/panels")
            .exact_size(ROW_HEIGHT)
            .show(ui, |ui| {
                crate::diag::ui_rect(REGION_ROW, ui.max_rect());
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        for (id, label) in &offered {
                            let on = self.phone_panel.as_ref() == Some(id);
                            let r = ui.selectable_label(on, label);
                            crate::diag::ui_rect(&format!("phone.panel.{}", id.as_str()), r.rect);
                            if r.clicked() {
                                self.phone_panel = (!on).then(|| id.clone());
                                self.phone.sheet_open = false;
                            }
                        }
                    });
                });
            });
        if let Some(open) = self.phone_panel.clone() {
            let label = offered
                .iter()
                .find(|(id, _)| *id == open)
                .map(|(_, l)| l.clone())
                .unwrap_or_default();
            self.phone_panel_sheet(ui, &open, &label, actions);
        }
    }

    /// A panel command in the phone layout: open `panel` as the sheet, closing
    /// the tool sheet, or close it if it is the one open.
    pub(super) fn toggle_phone_panel(&mut self, panel: pdfcer_gui_base::panelid::Panel) {
        let id = PanelId::new(panel.command_id());
        if self.phone_panel.as_ref() == Some(&id) {
            self.phone_panel = None;
            return;
        }
        self.show_panel(panel);
        self.phone_panel = Some(id);
        self.phone.sheet_open = false;
    }

    fn phone_panel_sheet(
        &mut self,
        ui: &mut egui::Ui,
        open: &PanelId,
        label: &str,
        actions: &mut Vec<Action>,
    ) {
        let Some(panel) = pdfcer_gui_base::panelid::Panel::from_command_id(open.as_str()) else {
            return;
        };
        let conditions = self.conditions(ui.ctx());
        let height = ui.ctx().content_rect().height() * SHEET_SHARE;
        let mut close = false;
        let mut tokens = Vec::new();
        let Self {
            status,
            shell,
            commands,
            panels,
            ..
        } = self;
        let doc = match status {
            Status::Open(doc) => Some(&**doc),
            _ => None,
        };
        let host = shell
            .as_ref()
            .map(|s| pdfcer_gui_chrome::menuhost::MenuHost::new(s, commands, &conditions));
        egui::Panel::bottom("pdfcer/phone/panel-sheet")
            .exact_size(height)
            .resizable(false)
            .show(ui, |ui| {
                crate::diag::ui_rect(REGION_SHEET, ui.max_rect());
                ui.horizontal(|ui| {
                    // `text_color`, not `strong`: the theme's strong ink is near-white.
                    let ink = ui.visuals().text_color();
                    ui.label(egui::RichText::new(label).color(ink).heading());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = ui.add(
                            egui::Button::new(t::CLOSE_PANEL)
                                .min_size(egui::vec2(ROW_HEIGHT, ROW_HEIGHT)),
                        );
                        crate::diag::ui_rect("phone.panel-sheet.close", r.rect);
                        close = r.clicked();
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    tokens.extend(pdfcer_gui_panels::show(
                        panel,
                        ui,
                        doc,
                        panels,
                        host.as_ref(),
                        pdfcer_gui_formatverbs::textformat::TEXT_HOST,
                        actions,
                    ));
                });
            });
        if close {
            self.phone_panel = None;
        }
        for token in tokens {
            self.dispatch_token(ui.ctx(), token, actions);
        }
    }
}
