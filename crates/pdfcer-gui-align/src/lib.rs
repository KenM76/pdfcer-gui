//! The Align & Distribute panel and its on-canvas handles, for egui.
//!
//! [`show`] draws the panel from a read-only [`PanelView`], keeps the user's
//! settings in a [`PanelForm`], and returns at most one [`PanelAction`] per
//! frame for the app to perform as a single undo step. All lengths in the form
//! and in actions are points. [`show_handles`] draws the canvas handles.
//!
//! Buttons are drawn through [`Host`], so the app supplies its own icon
//! renderer and theming; [`TextHost`] is a text-only fallback.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod controls;
mod grid;
mod handles;
mod host;
mod icons;
mod line_up;
mod model;
mod perform;
mod points;
mod ring;
mod rules;
mod space_out;
mod swap;
mod text;
mod untangle;

pub use handles::{HandleClick, HandleColors, HandleOutcome, ghost_outlines, show_handles};
pub use host::{Host, TextHost};
pub use icons::AlignIcon;
pub use model::{
    CycleChoice, GridForm, OrderChoice, PanelAction, PanelForm, PanelView, RingForm, RingShape,
    RingSource,
};
pub use pdfcer_align;
pub use perform::{Outcome, Subject};
pub use text::handle_hint;

use controls::Deck;

/// Draws the panel in its own vertical scroll area and returns what the user
/// asked for, if anything.
///
/// `form` is clamped to valid ranges first ([`PanelForm::sanitize`]). A
/// control that cannot be used is disabled, says why on hover, and never
/// yields an action. Usable from 260 px wide.
///
/// # Examples
///
/// ```
/// use pdfcer_gui_align::{PanelForm, PanelView, TextHost, show};
/// let ctx = egui::Context::default();
/// let mut form = PanelForm::default();
/// let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
///     let action = show(ui, &mut TextHost, &PanelView::default(), &mut form);
///     assert!(action.is_none());
/// });
/// ```
pub fn show(
    ui: &mut egui::Ui,
    host: &mut dyn Host,
    view: &PanelView,
    form: &mut PanelForm,
) -> Option<PanelAction> {
    form.sanitize();
    let mut deck = Deck::new(host, view);
    egui::ScrollArea::vertical()
        .id_salt("pdfcer-align-panel")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let inner = ui.scope(|ui| body(ui, &mut deck, form));
            deck.publish("panel.content", inner.response.rect);
        });
    deck.into_action()
}

fn body(ui: &mut egui::Ui, deck: &mut Deck<'_>, form: &mut PanelForm) {
    ui.add(egui::Label::new(text::headline(deck.view)).wrap());
    if deck.view.point_mode {
        deck.section(ui, "section.points", text::SECTION_POINTS, true, |ui, d| {
            points::show(ui, d, form);
        });
        return;
    }
    deck.section(
        ui,
        "section.line-up",
        text::SECTION_LINE_UP,
        true,
        |ui, d| {
            line_up::show(ui, d, form);
        },
    );
    deck.section(
        ui,
        "section.space-out",
        text::SECTION_SPACE,
        true,
        |ui, d| {
            space_out::show(ui, d, form);
        },
    );
    deck.section(
        ui,
        "section.untangle",
        text::SECTION_UNTANGLE,
        false,
        |ui, d| {
            untangle::show(ui, d, form);
        },
    );
    deck.section(ui, "section.swap", text::SECTION_SWAP, false, |ui, d| {
        swap::show(ui, d, form);
    });
    deck.section(ui, "section.grid", text::SECTION_GRID, false, |ui, d| {
        grid::show(ui, d, form);
    });
    deck.section(ui, "section.ring", text::SECTION_RING, false, |ui, d| {
        ring::show(ui, d, form);
    });
}
