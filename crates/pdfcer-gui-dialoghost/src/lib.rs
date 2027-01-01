//! # A dialog is an OS window
//!
//! [`Host`] describes one dialog's window and [`Host::show`] draws a frame of
//! it: where it opens, how it grows to its body, which window owns it, and the
//! routes out of it. Where the platform has one window, egui draws the dialog
//! inside it instead ([`Frame::class`] says which happened).
//!
//! [`pointerscripted`] is the harness's way into those windows.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-dialoghost/lib.md`.

#![forbid(unsafe_code)]

use egui::{Pos2, Vec2, ViewportClass, ViewportId};
use pdfcer_gui_foundation::diag;

/// Where a dialog's window opens.
mod placement;

/// Growing a dialog to its body, and the guards that keep that from becoming
/// a feedback loop.
mod fit;

/// Which window a dialog's OS window belongs to, and how an independent
/// window is released after it opens.
mod owning;

/// A fresh opening, the window asked for, and the request for the keyboard.
mod opening;

/// The routes out: Enter, Escape and the footer's buttons.
mod footer;

/// Scripted clicks, drags and wheel turns for a window OS input cannot reach.
pub mod pointerscripted;

pub use footer::{REGION_ACCEPT, REGION_CANCEL, REGION_KEEP};

/// Where the application window's handle is kept for [`Host::show`] to find.
const OWNER_KEY: &str = "dialog-host-owner"; // ui-text-exempt: a memory key, never displayed.

/// **Tell the dialog host which window owns its dialogs.** Called once a frame
/// by the application, before any dialog draws.
pub fn set_owner(ctx: &egui::Context, window: Option<isize>) {
    let key = egui::Id::new(OWNER_KEY);
    match window {
        Some(w) => {
            ctx.data_mut(|d| d.insert_temp(key, w));
        }
        None => ctx.data_mut(|d| d.remove::<isize>(key)),
    }
}

/// The application window's handle, if [`set_owner`] has been called.
fn owner(ctx: &egui::Context) -> Option<isize> {
    ctx.data(|d| d.get_temp::<isize>(egui::Id::new(OWNER_KEY)))
}

/// One dialog's window: what it is called, how big it opens, and where the
/// operator last left it.
pub struct Host {
    /// The viewport id, stable for this dialog across frames.
    ///
    /// Derived from a caller-supplied string rather than counted, because
    /// `ViewportId` is what egui keys the OS window on: two dialogs sharing one
    /// would be two dialogs sharing one window, and a counter would give a
    /// dialog a different window depending on what else was open when it was
    /// created.
    id: ViewportId,
    /// Where the last size this host ASKED FOR is kept, so it asks once.
    /// See [`Self::fit`].
    fit_key: egui::Id,
    /// How many times [`Host::fit`] has already grown this window. See the
    /// growth budget in `fit` for why a count, and not a size, is the thing
    /// that distinguishes a legitimate fit from a feedback loop.
    budget_key: egui::Id,
    /// Where the pass number of the last frame this dialog was drawn on is
    /// kept, so a **fresh opening** can be told from a continuing one. See
    /// [`Self::show`]'s focus request.
    seen_key: egui::Id,
    /// Where `opening::ENGAGED` is recorded — whether the operator has yet used this
    /// dialog, which is what stops it asking for the keyboard.
    engaged_key: egui::Id,
    /// Where the remembered position is kept in `egui::Memory`.
    ///
    /// Derived from the same string as [`Self::id`] and salted, so it cannot
    /// collide with anything else keyed on the dialog's name. See the page
    /// for why the position is not a field.
    key: egui::Id,
    /// Whether the title bar offers maximise. Off for a dialog — see
    /// [`Self::show`] — and on for a window that is a view rather than a
    /// transaction, such as the popped-out print preview.
    maximizable: bool,
    minimizable: bool,
    /// Whether the window lives on its own rather than owned by the
    /// application window. See [`Self::independent`].
    independent: bool,
    /// The window's title bar text. Owned rather than `&'static str` because it
    /// may carry a document name.
    title: String,
    /// The size it opens at.
    default_size: Vec2,
    /// The smallest it may be dragged to.
    ///
    /// A floor, not a preference — the reason is `print`'s and it generalises:
    /// a resizable window with no floor can be dragged down to a title bar and
    /// a scrollbar, which is a state with no way back except closing the
    /// dialog and losing what was typed into it.
    min_size: Vec2,
    /// Where the caller would **prefer** this dialog to open, in the
    /// application window's own egui screen coordinates. See
    /// [`Host::opening_near`].
    ///
    /// `Option`, and the `None` case is not "no opinion, use zero" — it is
    /// *"place it the way every dialog without an opinion is placed"*.
    /// Collapsing the two into a `Pos2` with a sentinel would make "the corner"
    /// and "somebody asked for the corner" the same value, and the whole of
    /// A16c is the difference between those two.
    preferred: Option<Pos2>,
}

/// What one frame of a hosted dialog reported back.
pub struct Frame {
    /// Whether egui drew a real OS window or fell back to an embedded one.
    ///
    /// Carried rather than hidden because it is the honest answer to *"did G1
    /// actually happen"*, and because the embedded case has no position to
    /// remember. No caller is expected to branch on it.
    pub class: ViewportClass,
    /// The operator asked to close it — the OS close button, or Escape.
    ///
    /// Both, together, deliberately: G4 says Escape *is* Cancel and *is* the
    /// close button, so a caller that treated them differently would give one
    /// of the three routes out a different meaning from the other two.
    pub closed: bool,
}

impl Host {
    /// The padding between a dialog's content and its window edge, in points.
    const BODY_MARGIN_PTS: f32 = 12.0;

    /// A dialog window.
    #[must_use]
    pub fn new(id: &str, title: impl Into<String>, default_size: Vec2, min_size: Vec2) -> Self {
        Self {
            id: ViewportId::from_hash_of(id),
            // ui-text-exempt: a memory key, never displayed.
            key: egui::Id::new(("dialog-host-position", id)),
            // ui-text-exempt: a memory key, never displayed.
            fit_key: egui::Id::new(("dialog-host-fit", id)),
            budget_key: egui::Id::new(("dialog-host-fit-budget", id)),
            // ui-text-exempt: a memory key, never displayed.
            seen_key: egui::Id::new(("dialog-host-seen", id)),
            // ui-text-exempt: a memory key, never displayed.
            engaged_key: egui::Id::new(("dialog-host-engaged", id)),
            title: title.into(),
            default_size,
            min_size,
            preferred: None,
            maximizable: false,
            minimizable: false,
            independent: false,
        }
    }

    /// **Live as a window of its own**: not kept in front of the application
    /// window, minimised, restored and raised independently of it. For a view
    /// the operator works in beside the document, never for a transaction.
    #[must_use]
    pub fn independent(mut self) -> Self {
        self.independent = true;
        self
    }

    /// Offer maximise in the title bar. For a window that is a view onto
    /// something rather than a transaction.
    #[must_use]
    pub fn maximizable(mut self) -> Self {
        self.maximizable = true;
        self
    }

    /// Offer minimise in the title bar. Only for a view that holds no
    /// unfinished transaction, which a minimised window would hide.
    #[must_use]
    pub fn minimizable(mut self) -> Self {
        self.minimizable = true;
        self
    }

    /// **Open near `at`** — a position in the application window's own egui
    /// screen coordinates, the space `ctx.input(InputState::content_rect)`
    /// reports and every `ui_rect` in the main window is published in.
    #[must_use]
    pub fn opening_near(mut self, at: Pos2) -> Self {
        self.preferred = Some(at);
        self
    }

    /// Where this dialog was last left, in desktop coordinates.
    fn remembered(&self, ctx: &egui::Context) -> Option<Pos2> {
        ctx.data(|d| d.get_temp::<Pos2>(self.key))
    }

    /// Record where the OS has put this dialog.
    fn remember(&self, ctx: &egui::Context, at: Pos2) {
        ctx.data_mut(|d| d.insert_temp(self.key, at));
    }
}

impl Host {
    /// **Draw one frame of this dialog in its own OS window.**
    ///
    /// `add` may run more than once in a frame: egui re-runs a viewport's
    /// callback when a pass is discarded, and the last result is returned. A
    /// body must therefore draw from what it borrows, never consume it.
    pub fn show<R>(
        &self,
        ctx: &egui::Context,
        mut add: impl FnMut(&mut egui::Ui) -> R,
    ) -> (Frame, R) {
        let owner = owner(ctx);
        let opening = self.opening(ctx);
        let builder = self.builder(ctx, opening.fresh());
        let mut frame = Frame {
            // The conservative default: a path that never reaches the callback
            // reports the fallback rather than claiming an OS window.
            class: ViewportClass::EmbeddedWindow,
            closed: false,
        };
        let result = ctx.show_viewport_immediate(self.id, builder, |ui, class| {
            frame.class = class;
            let child = ui.ctx().clone();
            if class == ViewportClass::Immediate {
                self.track_window(&child);
            }

            // Tags every `ui-rect` the body publishes with this viewport, whose
            // coordinates it is in. An embedded dialog's are its parent's.
            let _regions = (class != ViewportClass::EmbeddedWindow)
                .then(|| diag::ViewportScope::enter(self.id));

            if class == ViewportClass::Immediate {
                owning::hold(
                    &child,
                    self.id,
                    &self.title,
                    owner,
                    (self.independent, opening.fresh()),
                );
                self.ask_for_keyboard(&child, opening);
            }
            // Whether the PLATFORM has given this window the keyboard: false
            // means the operator has to click before typing.
            diag::trace_on_change("dialog-focus", || {
                // ui-text-exempt: diagnostic trace, never displayed.
                let focused = child.input(|i| i.viewport().focused);
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("title={:?} focused={focused:?}", self.title)
            });

            let keys = self.read_keys(&child);
            frame.closed = keys.cancels || child.input(|i| i.viewport().close_requested());

            // Nothing paints a viewport's root `Ui`, so the body would sit on
            // the clear colour. An embedded dialog has its window's own fill,
            // and its `max_rect` runs past that window.
            if class != ViewportClass::EmbeddedWindow {
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
            }
            let (out, content) = Self::padded(ui, &mut add);

            self.remember_field_focus(&child, keys);
            // After the body has drawn: the only moment its size exists.
            if class == ViewportClass::Immediate {
                self.fit(&child, content);
            }
            out
        });
        (frame, result)
    }

    /// Remember where the OS has put the window, and publish its client
    /// rectangle, in desktop coordinates, for the harness.
    fn track_window(&self, child: &egui::Context) {
        let (outer, inner) = child.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
        // `with_position` takes the OUTER position; storing the inner one
        // would walk the window up-left by its title bar on every reopen.
        if let Some(outer) = outer {
            self.remember(child, outer.min);
        }
        if let Some(inner) = inner {
            diag::viewport_inner(self.id, inner);
        }
    }

    /// Draw the body inside the window's margin, and say how big a window it
    /// wants.
    ///
    /// The size is the INNER ui's plus the margin as a constant. Measuring the
    /// padded ui would feed the margin back into [`Self::fit`] and grow the
    /// window every frame.
    fn padded<R>(ui: &mut egui::Ui, add: &mut impl FnMut(&mut egui::Ui) -> R) -> (R, Vec2) {
        let margin = Self::BODY_MARGIN_PTS;
        // `Frame::NONE`: any other frame brings a fill and a border of its own.
        let (out, content) = egui::Frame::NONE
            .inner_margin(egui::Margin::same(margin as i8))
            .show(ui, |ui| (add(ui), ui.min_rect().size()))
            .inner;
        (out, content + egui::vec2(margin * 2.0, margin * 2.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Two dialogs get two windows**, which is the whole reason the id is
    /// derived from a caller-supplied string rather than counted.
    #[test]
    fn each_dialog_gets_its_own_viewport() {
        let a = Host::new("print", "Print", Vec2::splat(100.0), Vec2::splat(10.0));
        let b = Host::new(
            "insert-image",
            "Insert image",
            Vec2::splat(100.0),
            Vec2::splat(10.0),
        );
        assert_ne!(a.id, b.id);
    }

    /// …and the same dialog gets the same window every time, so a reopen is the
    /// same window rather than a second one beside it.
    #[test]
    fn one_dialog_keeps_one_viewport_across_constructions() {
        let a = Host::new("print", "Print", Vec2::splat(100.0), Vec2::splat(10.0));
        let b = Host::new("print", "Print", Vec2::splat(900.0), Vec2::splat(90.0));
        assert_eq!(a.id, b.id, "the id must key on the NAME, not on the size");
    }

    /// **A host with nothing remembered reports nothing**, so the first open
    /// is placed rather than restored.
    ///
    #[test]
    fn a_fresh_host_remembers_no_position() {
        let ctx = egui::Context::default();
        let h = Host::new("print", "Print", Vec2::splat(100.0), Vec2::splat(10.0));
        assert!(h.remembered(&ctx).is_none());
    }

    /// …and once it has been told, it answers with what it was told — for
    /// **that dialog only**.
    #[test]
    fn a_position_is_remembered_per_dialog() {
        let ctx = egui::Context::default();
        let print = Host::new("print", "Print", Vec2::splat(100.0), Vec2::splat(10.0));
        let about = Host::new("about", "About", Vec2::splat(100.0), Vec2::splat(10.0));
        print.remember(&ctx, Pos2::new(320.0, 240.0));
        assert_eq!(print.remembered(&ctx), Some(Pos2::new(320.0, 240.0)));
        assert!(
            about.remembered(&ctx).is_none(),
            "one dialog's position must not answer for another's"
        );
    }
}
