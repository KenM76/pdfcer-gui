//! # `embed` — the confirmation before font programs go into a
//! document
//!
//! Design and rationale: `docs/modules/pdfcer-gui-fontembed/dialogs/embed.md`.

use egui::Ui;

use crate::text::embed as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};

use embed_plan::{Donors, Planned, trace_opened};
use embed_report::report;

#[path = "embed_plan.rs"]
mod embed_plan;
#[path = "embed_report.rs"]
mod embed_report;

/// The window body's rect, for `ui-verify`.
// ui-text-exempt: trace region name, never displayed
pub const REGION_BODY: &str = "embed.body";
/// The Embed button — the one control that changes anything.
// ui-text-exempt: trace region name, never displayed
pub const REGION_EMBED: &str = "embed.commit";
/// The "use pdfcer's own copy" checkbox.
///
/// Declared so a driven check can tick it. It is the whole of O47's answer
/// and, being off by default, a check that never presses it measures the other
/// position of the switch — which is why `ui-verify`'s
/// `embedding_works_with_no_font_folder_at_all` now drives **both**.
// ui-text-exempt: trace region name, never displayed
pub const REGION_USE_OWN_FONTS: &str = "embed.use-own-fonts";

/// Height reserved under the scrolling report, in egui points.
const FOOTER_RESERVE_PTS: f32 = 132.0;

/// The window, and the plan it is showing.
pub struct EmbedDialog {
    /// What happens with **only the operator's own fonts** — the default, and
    /// what the Embed button commits unless the box is ticked.
    own_only: Planned,
    /// What happens when pdfcer's own standard-14 faces are allowed to answer
    /// as the last rung.
    ///
    /// `None` when it would change **nothing**, and that is the condition
    /// that decides whether the checkbox is drawn at all. On a machine with the
    /// OS font folders switched on (O50) a real Arial answers the document's
    /// `Helvetica` before the bundled rung is ever reached, so this is `None`
    /// on most documents and the window is exactly what it was.
    ///
    /// ⇒ R9's positive form: a control that cannot change the outcome is not
    /// drawn. Drawing it greyed would be worse — it would advertise a
    /// capability on a document where pdfcer has nothing to offer.
    with_own_fonts: Option<Planned>,
    /// The document's own spelling of every font pdfcer would stand in for.
    ///
    /// **The consequence, by name, before it happens.** Not a count — a
    /// list. *"3 fonts would be substituted"* is a number an operator cannot
    /// act on; *"Helvetica, Helvetica-Bold, Times-Roman"* is one they can look
    /// at and say *"not the title block"*. Empty exactly when
    /// [`Self::with_own_fonts`] is `None`.
    own_font_faces: Vec<String>,
    /// Whether the operator has ticked the box. **Off when the window opens.**
    ///
    /// See the module header for the two reasons, of which the licence is the
    /// deciding one.
    use_own_fonts: bool,
    /// Anything the folder scan skipped, so a missing donor is explicable.
    skipped: Vec<String>,
    embed_requested: bool,
    close_requested: bool,
}

impl EmbedDialog {
    /// Build the plan and open, or answer `None` when there is nothing to show.
    #[must_use]
    pub fn open(doc: &OpenDoc, folders: &[std::path::PathBuf]) -> Option<Self> {
        // ONE SCAN, TWO REQUESTS, and `true` here is not the decision.
        //
        // The library is scanned with pdfcer's own faces **available**, because
        // the window has to be able to say what they would answer for before
        // the operator decides whether to use them. Which of the two requests
        // is committed is [`Self::use_own_fonts`], and that is off.
        //
        // Splitting the two donor maps out of one scan rather than scanning
        // twice is the whole reason the checkbox is free: a second
        // `scan_with(folders, false)` would read and parse every font file on
        // the machine a second time — 3,359 faces, measured — to learn
        // something this pass already knows, and two scans of a directory that
        // is being written to can disagree.
        let library = pdfcer_gui_base::fontlibrary::Library::scan_with(folders, true);
        let Donors {
            request,
            own_only_request,
            own_font_faces,
        } = Donors::split(doc, &library);

        // Re-plan with the donors in hand: these are the plans the operator
        // sees and one of them is the plan the commit will run.
        let own_only = Planned::of(&doc.session, own_only_request);
        // `None` WHEN IT WOULD CHANGE NOTHING, and the emptiness of the
        // face list is the right test rather than comparing the two plans.
        //
        // A plan comparison would be a proxy: two `EmbedPlan`s can differ in a
        // field that is not a target — an ordering, a byte count — and a
        // control drawn because two structs differed would be a control whose
        // presence nobody can explain. `own_font_faces` is populated in exactly
        // one place, by the one condition that means *"pdfcer's own copy is
        // what answered here"*, so it is the thing the sentence beside the
        // checkbox is made of and the thing that decides whether there is a
        // checkbox.
        let with_own_fonts =
            (!own_font_faces.is_empty()).then(|| Planned::of(&doc.session, request));
        if own_only.plan.targets.is_empty() && own_only.shown.is_empty() && with_own_fonts.is_none()
        {
            return None;
        }
        trace_opened(&own_only, with_own_fonts.as_ref(), own_font_faces.len());
        Some(Self {
            own_only,
            with_own_fonts,
            own_font_faces,
            // OFF. See the module header: the letters change, and the
            // licence travels with the file. `pdfcer`'s own CLI spells the same
            // decision `--use-bundled-fonts`, absent by default.
            use_own_fonts: false,
            skipped: library.skipped,
            embed_requested: false,
            close_requested: false,
        })
    }

    /// **The plan the window is showing and the button would commit.**
    fn active(&self) -> &Planned {
        chosen(
            &self.own_only,
            self.with_own_fonts.as_ref(),
            self.use_own_fonts,
        )
    }

    /// Draw it. Returns whether it stays open.
    pub fn show(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "embed-fonts", // ui-text-exempt: a viewport key, never displayed.
            t::window_title(),
            egui::vec2(560.0, 560.0),
            egui::vec2(380.0, 300.0),
        )
        .show(ctx, |ui| {
            pdfcer_gui_foundation::diag::ui_rect(REGION_BODY, ui.max_rect());
            self.body(ui);
        });
        let open = !frame.closed;

        if std::mem::take(&mut self.embed_requested) {
            // Both the plan being sent AND the position of the switch that
            // chose it. A line carrying only the counts cannot distinguish
            // "the operator declined pdfcer's own faces" from "this build has
            // no such faces", and those need different next actions.
            let on = self.use_own_fonts;
            let active = self.active();
            pdfcer_gui_foundation::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "embed-fonts-requested targets={} blocked={} shown={} supplied={} \
                     own_fonts_on={on}",
                    active.plan.targets.len(),
                    active.plan.blocked.len(),
                    active.shown.len(),
                    active.request.supplied.len()
                )
            });
            actions.push(Action::EmbedFonts {
                request: Box::new(active.request.clone()),
            });
            return false;
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    fn body(&mut self, ui: &mut Ui) {
        ui.label(t::intro());
        ui.add_space(8.0);

        // The whole report below is drawn from `active()`, so the list the
        // operator reads is by construction the plan the button would send. The
        // borrow is taken once, for the read-only half of the body, and
        // released before the checkbox — which is the only thing here that
        // writes.
        let active = self.active();
        let plan = &active.plan;

        // The PDF/A line FIRST when there is one, above the lists. It is the
        // only sentence here about the document as a whole rather than about
        // one font, and an operator scanning a list of twenty faces should meet
        // it before the list rather than under it.
        if let Some(line) = t::pdfa_line(&plan.pdfa) {
            ui.label(line);
            ui.add_space(8.0);
        }

        let own_font_faces = &self.own_font_faces;
        egui::ScrollArea::vertical()
            // 56 pt was the buttons; the checkbox and its sentence sit under
            // this area too, so the reservation grew with them. It stays a
            // constant rather than a measurement for the reason the print
            // preview's strip height is a constant: a body sized from what is
            // under it is a feedback loop, and this shell has met that three
            // times.
            .max_height((ui.available_height() - FOOTER_RESERVE_PTS).max(160.0))
            .show(ui, |ui| report(ui, active, own_font_faces, &self.skipped));

        self.own_fonts_switch(ui);

        ui.add_space(8.0);
        ui.separator();
        ui.horizontal(|ui| {
            // Greyed when there is nothing to embed, with the reason on
            // hover: R9's temporarily-unavailable case. The window still opens
            // in that state, because the BLOCKED list is then the entire answer
            // the operator came for — *"here is what is missing and here is
            // what each one needs"* is worth a window even when the button is
            // dead.
            let can = !self.active().plan.targets.is_empty();
            let embed = ui.add_enabled(can, egui::Button::new(t::embed_button()));
            pdfcer_gui_foundation::diag::ui_rect_visible(REGION_EMBED, embed.rect, ui.clip_rect());
            let embed = if can {
                embed
            } else {
                embed.on_disabled_hover_text(t::nothing_to_embed())
            };
            if embed.clicked() {
                self.embed_requested = true;
            }
            if ui.button(t::cancel_button()).clicked() {
                self.close_requested = true;
            }
        });
    }

    /// The switch that lets pdfcer's own faces answer.
    fn own_fonts_switch(&mut self, ui: &mut Ui) {
        //
        // Drawn here, between the report and the buttons, because that is where
        // the consequence belongs: the operator reads what will happen, meets
        // the one thing they can change about it, and then presses. Putting it
        // at the top would make it a setting to be configured before reading;
        // putting it beside the button would make it a modifier on a press.
        //
        // Drawn ONLY when it would change something — see
        // [`Self::with_own_fonts`]. On a machine with the OS font folders on,
        // a real face answers first and this whole block is absent, so the
        // window is exactly what it was for anybody whose fonts are configured.
        // ═══════════════════════════════════════════════════════════════════
        if self.with_own_fonts.is_some() {
            ui.add_space(8.0);
            ui.separator();
            // THE CONSEQUENCE IS STATED BEFORE THE BOX, AND IT NAMES THE
            // FONTS.
            //
            // Not *"3 fonts would be substituted"* — the actual list, in the
            // document's own spelling, because that is the form an operator can
            // act on. *"Helvetica, Helvetica-Bold"* is something he can look at
            // and say *"that is the title block, no"*; a count is not.
            //
            // Two sentences follow it, and both are consequences he cannot see
            // from the list: the letters change on the recipient's screen, and
            // the licence on pdfcer's copies travels inside the file he sends.
            // The second is the one the engine's CLI calls his decision to make.
            ui.label(t::own_fonts_offer(&self.own_font_faces));
            ui.small(t::own_fonts_consequence());
            let box_ = ui.checkbox(&mut self.use_own_fonts, t::own_fonts_checkbox());
            pdfcer_gui_foundation::diag::ui_rect_visible(
                REGION_USE_OWN_FONTS,
                box_.rect,
                ui.clip_rect(),
            );
            if box_.changed() {
                let on = self.use_own_fonts;
                pdfcer_gui_foundation::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!("embed-fonts-own-fonts on={on}")
                });
            }
        }
    }
}

/// Open it for the current document, or answer `None`.
#[must_use]
pub fn open_for(status: &Status, folders: &[std::path::PathBuf]) -> Option<EmbedDialog> {
    match status {
        Status::Open(doc) => EmbedDialog::open(doc, folders),
        _ => None,
    }
}

/// **Which of the two plans the switch selects.**
fn chosen<'a, T>(own_only: &'a T, with_own: Option<&'a T>, use_own: bool) -> &'a T {
    match (with_own, use_own) {
        (Some(theirs), true) => theirs,
        _ => own_only,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Both positions of the switch, against the function the dialog calls.**
    #[test]
    fn the_switch_is_off_by_default_and_it_is_the_switch_that_decides() {
        let mine = "the operator's own fonts";
        let pdfcers = "pdfcer's own standard-14 faces";
        assert_eq!(
            *chosen(&mine, Some(&pdfcers), false),
            mine,
            "OFF must commit the operator's own fonts. Embedding one of pdfcer's substitutes \
             changes what the letters look like on his client's screen and carries a \
             BSD-3-Clause attribution condition into a file he distributes — pdfcer does not \
             make that decision for him"
        );
        assert_eq!(
            *chosen(&mine, Some(&pdfcers), true),
            pdfcers,
            "ON must commit pdfcer's own faces. A switch that changes what the window DRAWS and \
             not what the button DOES is a window showing one thing and doing another"
        );
    }

    /// **With nothing to offer, the switch cannot select anything** — the arm
    /// the checkbox's own drawing condition is supposed to make unreachable.
    #[test]
    fn with_nothing_to_offer_the_switch_falls_back_to_the_operators_own_fonts() {
        let mine = "the operator's own fonts";
        assert_eq!(*chosen(&mine, None, true), mine);
        assert_eq!(*chosen(&mine, None, false), mine);
    }
}
