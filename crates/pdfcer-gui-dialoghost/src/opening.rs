//! **Opening a dialog's window**: telling a fresh opening from a continuing
//! frame, the window the platform is asked for, and asking for the keyboard
//! while the dialog opens.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-dialoghost/opening.md`.

use egui::{Vec2, ViewportBuilder};
use pdfcer_gui_foundation::diag;

use crate::{Host, placement, pointerscripted};

/// How many passes from opening a dialog goes on asking for the keyboard.
///
/// The backstop, not the terminator: see [`ENGAGED`]. A dialog that loses the
/// keyboard after this is not a reason to raise it; the page records why.
const FOCUS_FRAMES: u64 = 8;

/// Marker written when a dialog first receives input of its own.
const ENGAGED: bool = true;

/// Where one pass falls in a dialog's opening.
#[derive(Clone, Copy)]
pub(crate) struct Opening {
    /// This pass's number.
    now: u64,
    /// The number of the pass the dialog opened on.
    opened_at: u64,
    /// Whether the dialog is still asking for the keyboard.
    asking: bool,
}

impl Opening {
    /// Whether this is the pass the dialog opened on.
    pub(crate) fn fresh(self) -> bool {
        self.now == self.opened_at
    }
}

impl Host {
    /// Record this pass and say where it falls in the dialog's opening.
    pub(crate) fn opening(&self, ctx: &egui::Context) -> Opening {
        let now = ctx.cumulative_pass_nr();
        let (opened_at, last) = match ctx.data(|d| d.get_temp::<(u64, u64)>(self.seen_key)) {
            // A gap means it was closed and reopened. Measured against a
            // couple of passes, not `FOCUS_FRAMES`, which would make a dialog
            // reopened within half a second look like a continuation.
            Some((_, last)) if now.saturating_sub(last) > 2 => (now, now),
            Some((opened, _)) => (opened, now),
            None => (now, now),
        };
        if opened_at == now {
            ctx.data_mut(|d| d.remove::<bool>(self.engaged_key));
            // The fit's guards are per opening: a reopened window is created
            // at its default size again and must be measured again, or it
            // stays clipped there.
            self.forget_fit(ctx);
        }
        ctx.data_mut(|d| d.insert_temp(self.seen_key, (opened_at, last)));
        let engaged = ctx.data(|d| d.get_temp::<bool>(self.engaged_key)) == Some(ENGAGED);
        Opening {
            now,
            opened_at,
            asking: !engaged && now.saturating_sub(opened_at) < FOCUS_FRAMES,
        }
    }

    /// The window to ask the platform for. `placing` is true on the pass the
    /// dialog opens on, the only one that states a position.
    pub(crate) fn builder(&self, ctx: &egui::Context, placing: bool) -> ViewportBuilder {
        let (inner, min, max) = fitted(ctx, self.default_size, self.min_size);
        let mut builder = ViewportBuilder::default()
            .with_title(self.title.clone())
            .with_inner_size(inner)
            .with_min_inner_size(min)
            // Off unless asked for: a minimised dialog is a transaction left
            // open with no surface saying so.
            .with_minimize_button(self.minimizable)
            .with_maximize_button(self.maximizable)
            // In the window list, so a dialog behind something can be found.
            .with_taskbar(true);
        if let Some(max) = max {
            builder = builder.with_max_inner_size(max);
        }
        // A scripted run's keys need no OS keyboard; a new window the OS
        // activates takes the operator's typing.
        if pointerscripted::scripted() {
            builder = builder.with_active(false);
        }
        if placing {
            self.placed(ctx, builder)
        } else {
            builder
        }
    }

    /// `builder` with the position this dialog opens at.
    ///
    /// Only on the opening pass: egui turns each changed builder property into
    /// a window command, so a position stated every frame drags the window
    /// back to where it was a frame ago, and can take its activation with it.
    fn placed(&self, ctx: &egui::Context, builder: ViewportBuilder) -> ViewportBuilder {
        // Where the operator left it outranks any position the program or the
        // caller computed.
        if let Some(at) = self.remembered(ctx) {
            return builder.with_position(at);
        }
        match placement::app_window(ctx) {
            Some(app) => {
                builder.with_position(placement::opening(app, self.default_size, self.preferred))
            }
            // The application window's place is unknown on the first frame and
            // in a headless harness; the platform places the dialog.
            None => builder,
        }
    }

    /// Ask the platform for the keyboard while the dialog opens, until the
    /// operator uses it. `child` is the dialog's own window.
    pub(crate) fn ask_for_keyboard(&self, child: &egui::Context, opening: Opening) {
        // Only the operator's own events count. `!events.is_empty()` is true
        // on almost every pass: a viewport receives focus, motion and
        // screen-rect events it never asked for.
        let used = child.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { pressed: true, .. }
                        | egui::Event::Text(_)
                        | egui::Event::PointerButton { pressed: true, .. }
                )
            })
        });
        if used {
            child.data_mut(|d| d.insert_temp(self.engaged_key, ENGAGED));
        } else if opening.asking && !pointerscripted::scripted() {
            // Never under a script: its keys reach this viewport without the
            // OS keyboard, and an off-screen dialog that takes the keyboard
            // takes the operator's typing.
            child.send_viewport_cmd_to(self.id, egui::ViewportCommand::Focus);
            // The ask, as distinct from the grant `dialog-focus` reports: the
            // two together tell "never requested" from "refused".
            diag::trace(|| {
                let Opening { now, opened_at, .. } = opening;
                // ui-text-exempt: diagnostic trace, never displayed.
                format!(
                    "dialog-refocus title={:?} now={now} opened_at={opened_at}",
                    self.title
                )
            });
        }
    }
}

/// Room the embedded window's frame and title bar take, in points.
const EMBEDDED_CHROME: Vec2 = Vec2::new(16.0, 48.0);

/// The dialog's size, minimum and maximum. Where dialogs are drawn inside the
/// application's window (Android, which has one window) all three are held to
/// that window, else a desktop size puts the dialog's right side and its
/// buttons off the screen. The maximum is what holds every frame: egui uses
/// the size only the first time and remembers the window's size after that.
fn fitted(ctx: &egui::Context, size: Vec2, min: Vec2) -> (Vec2, Vec2, Option<Vec2>) {
    if !ctx.embed_viewports() {
        return (size, min, None);
    }
    let room = (ctx.content_rect().size() - EMBEDDED_CHROME).max(Vec2::splat(64.0));
    (size.min(room), min.min(room), Some(room))
}
