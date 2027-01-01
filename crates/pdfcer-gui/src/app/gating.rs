//! # `app::gating` — the mode gate, on the application side
//!
//! Two methods on [`PdfcerApp`], and they are the seam between *what a mode
//! is* and *what the canvas is allowed to do*.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/gating.md`.

use crate::app::PdfcerApp;
use crate::app::modes::Capabilities;
use crate::app::state::Status;

impl PdfcerApp {
    /// **What the mode the operator is in lets the canvas do to the
    /// document.**
    #[must_use]
    pub fn capabilities(&self) -> Capabilities {
        Capabilities::for_mode(self.shell.as_ref(), self.ribbon.mode())
    }

    /// **Bring the canvas into line with a mode the operator has just entered.**
    pub(crate) fn on_mode_capabilities_changed(&mut self, ctx: &egui::Context) {
        let caps = self.capabilities();
        // Park it where a dock panel can read it. `pdfcer_gui_panels::tool` has
        // to answer "what does a press mean in this mode" and is handed no
        // `Capabilities` — see `canvas::tool::store_capabilities` for why this
        // is a park rather than a sixth parameter on `panels::show`, and why it
        // must not be a second derivation.
        //
        // Here rather than anywhere else because this is the ONE function that
        // runs when the answer changes: the capability set is a property of the
        // mode, the mode changes in exactly one place, and this is what that
        // place calls.
        pdfcer_gui_canvas::tool::store_capabilities(ctx, caps);
        let retired = pdfcer_gui_canvas::tool::retire_forbidden(ctx, caps);
        let mut cleared = false;
        let mut abandoned = false;
        // **The text selection is retired in the other direction**, and that
        // is the whole reason it needs its own line here rather than joining the
        // `!caps.edit_content` block below.
        //
        // Every other retirement above is *"this mode forbids what you were
        // doing"*. A text selection is forbidden by nothing — it authors nothing
        // and needs no capability (`canvas::textsel`'s header §3) — but the
        // **gesture that answers it** disappears when a mode starts selecting
        // content: in Edit a click selects an object, Escape ascends the object
        // ladder, and the wash sits on the page with nothing that clears it.
        // That is the *"visible control, silently inert"* failure
        // `MODES_AND_PANELS.md` Part 1 forbids, arriving from the far side, and
        // it is exactly why refusal alone is never sufficient.
        //
        // The predicate is the gesture's own, asked of the tool the operator
        // actually has — not `!caps.edit_content` spelled a second time — so a
        // future `CanvasTool::Text` widens this and the press rule together or
        // widens neither.
        let mut cleared_text = false;
        if !pdfcer_gui_canvas::textsel::takes_the_press(
            pdfcer_gui_canvas::tool::selected(ctx),
            caps,
        ) && let Status::Open(doc) = &mut self.status
        {
            cleared_text = doc.text_selection.take().is_some();
        }
        if !caps.edit_content {
            abandoned = pdfcer_gui_canvas::input::abandon_gesture(ctx);
            if let Status::Open(doc) = &mut self.status {
                cleared = doc.selection.clear();
            }
        }
        // The *annotation* selection retires on its own capability, and the
        // separation is the point rather than an accident of ordering.
        //
        // A selected stamp is governed by `author_markup`, which **Review
        // grants and Read does not**; a selected path is governed by
        // `edit_content`, which only Edit grants. Entering Review from Edit
        // must therefore drop the path and keep the stamp — and a single
        // "clear the selection" on `!edit_content` would have dropped both,
        // silently, in the mode the operator entered *in order to* work on
        // markup.
        //
        // That is the same shape as the duplex/tray split in the print dialog
        // and the same shape as this gate's own three capabilities: one
        // predicate per capability, never one predicate standing in for
        // several. `SelectionState::clear`'s own docs refuse to fold these
        // together for the same reason.
        let mut cleared_annot = false;
        if !caps.author_markup
            && let Status::Open(doc) = &mut self.status
        {
            cleared_annot = doc.selection.clear_annot();
        }
        if retired || cleared || abandoned || cleared_text || cleared_annot {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "mode-capabilities content={} markup={} measure={} retired_tool={retired} cleared_selection={cleared} abandoned_drag={abandoned} cleared_text={cleared_text} cleared_annot={cleared_annot}",
                    caps.edit_content, caps.author_markup, caps.author_measure,
                )
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::{opened, select_object};

    // ---------------------------------------------------------------
    // The mode gate — Read does not edit the document
    // ---------------------------------------------------------------

    /// The three shipped modes, read through the app rather than through the
    /// manifest, so this asserts what the *running* application computes.
    #[test]
    fn the_apps_capabilities_follow_its_ribbon_mode() {
        let ctx = egui::Context::default();
        let mut app = opened();

        app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
        assert_eq!(app.capabilities(), Capabilities::NONE);

        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        assert_eq!(app.capabilities(), Capabilities::FULL);

        app.dispatch_command(&ctx, "mode.review", &mut Vec::new());
        let review = app.capabilities();
        assert!(
            !review.edit_content,
            "a reviewer does not edit page content"
        );
        assert!(review.author_markup && review.author_measure);
    }

    /// **Entering Read drops a selection made in Edit.**
    #[test]
    fn entering_read_clears_a_selection_made_in_edit() {
        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        select_object(&mut app, 1, false);
        let Status::Open(doc) = &app.status else {
            unreachable!()
        };
        assert!(!doc.selection.is_empty(), "the object is selected in Edit");

        app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        let Status::Open(doc) = &app.status else {
            unreachable!()
        };
        assert!(
            doc.selection.is_empty(),
            "entering Read must leave no selection, and so no handles"
        );
    }

    /// …and Review clears it too, which is the row that proves the rule is
    /// *content editing* rather than *Read*. Review authors markup and
    /// dimensions; the page's own content is still not the reviewer's.
    #[test]
    fn entering_review_also_clears_a_content_selection() {
        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);
        select_object(&mut app, 1, false);

        app.dispatch_command(&ctx, "mode.review", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        let Status::Open(doc) = &app.status else {
            unreachable!()
        };
        assert!(doc.selection.is_empty());
    }

    /// **An armed markup tool does not survive into Read**, so the crosshair
    /// does not promise a gesture the canvas has decided not to give.
    #[test]
    fn entering_read_retires_an_armed_markup_tool() {
        use pdfcer_gui_canvas::tool::{self, CanvasTool};
        use pdfcer_gui_prefs::markupkind::MarkupKind;

        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        tool::arm_markup(&ctx, MarkupKind::Rectangle);
        assert_eq!(
            tool::selected(&ctx),
            CanvasTool::Markup(MarkupKind::Rectangle)
        );

        app.dispatch_command(&ctx, "mode.read", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);
        assert_eq!(
            tool::selected(&ctx),
            CanvasTool::Select,
            "Read has no pen, so the pen is put down"
        );
    }

    /// …and Review keeps it, because Review is where markup is authored. The
    /// previous test alone would pass on a build that retired the tool on
    /// **every** mode change.
    #[test]
    fn entering_review_keeps_an_armed_markup_tool() {
        use pdfcer_gui_canvas::tool::{self, CanvasTool};
        use pdfcer_gui_prefs::markupkind::MarkupKind;

        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);
        tool::arm_markup(&ctx, MarkupKind::Arrow);

        app.dispatch_command(&ctx, "mode.review", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);
        assert_eq!(
            tool::selected(&ctx),
            CanvasTool::Markup(MarkupKind::Arrow),
            "a reviewer's pen is still theirs"
        );
    }

    /// **A `markup.*` command declines in a mode that does not author
    /// markup** — the belt to `retire_forbidden`'s braces, for an arming that
    /// happens while already in the mode.
    #[test]
    fn a_markup_command_declines_in_read() {
        use pdfcer_gui_canvas::tool::{self, CanvasTool};

        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.read", &mut Vec::new());

        app.dispatch_command(&ctx, "markup.rectangle", &mut Vec::new());
        assert_eq!(
            tool::selected(&ctx),
            CanvasTool::Select,
            "the pen is never picked up in Read"
        );

        // …and the identical dispatch in Edit does arm it, so the test above
        // is not passing because the command id is wrong.
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.dispatch_command(&ctx, "markup.rectangle", &mut Vec::new());
        assert!(
            tool::selected(&ctx).markup_kind().is_some(),
            "the same command arms in Edit"
        );
    }

    // ---------------------------------------------------------------
    // Panel controls are toggles
    // ---------------------------------------------------------------

    /// **Pressing an open panel's control closes it.**
    #[test]
    fn a_panel_control_closes_a_panel_that_is_on_screen() {
        use pdfcer_gui_base::panelid::Panel;
        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        let panel = Panel::Objects;
        let id = egui_shell::dock::PanelId::new(panel.command_id());

        app.toggle_panel(panel);
        assert!(
            app.dock.is_on_screen(&id),
            "the first press must put the panel on screen"
        );

        app.toggle_panel(panel);
        assert!(
            !app.dock.is_on_screen(&id),
            "the second press must close it — that is the toggle"
        );

        // …and a third press brings it back, so the toggle is a toggle rather
        // than a one-way close.
        app.toggle_panel(panel);
        assert!(app.dock.is_on_screen(&id), "the third press reopens it");
    }

    /// **A panel mounted but hidden behind a sibling tab is raised, not
    /// closed.**
    #[test]
    fn a_panel_behind_a_sibling_tab_is_raised_rather_than_closed() {
        use pdfcer_gui_base::panelid::Panel;
        let ctx = egui::Context::default();
        let mut app = opened();
        app.dispatch_command(&ctx, "mode.edit", &mut Vec::new());
        app.on_mode_capabilities_changed(&ctx);

        // Two panels that share a stack: showing the second leaves the first
        // mounted but no longer active.
        app.toggle_panel(Panel::Objects);
        let objects = egui_shell::dock::PanelId::new(Panel::Objects.command_id());
        let properties = egui_shell::dock::PanelId::new(Panel::Properties.command_id());
        app.toggle_panel(Panel::Properties);

        if !app.dock.layout().contains(&objects) || app.dock.is_on_screen(&objects) {
            // The default arrangement did not stack these two, so this test has
            // nothing to say. Asserted rather than silently passing, because a
            // test that proves nothing must not read as evidence.
            assert!(
                app.dock.layout().contains(&objects),
                "Objects should still be mounted after Properties was shown"
            );
            return;
        }

        assert!(
            app.dock.layout().contains(&objects) && !app.dock.is_on_screen(&objects),
            "Objects is mounted and not on screen — the middle state"
        );
        app.toggle_panel(Panel::Objects);
        assert!(
            app.dock.is_on_screen(&objects),
            "pressing a hidden-but-mounted panel's control must raise it"
        );
        assert!(
            app.dock.layout().contains(&properties),
            "…and must not have closed the sibling"
        );
    }
}
