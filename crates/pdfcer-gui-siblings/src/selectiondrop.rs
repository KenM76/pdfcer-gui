//! A selection dragged off a window's canvas and released over another
//! pdfcer-gui window. The canvas decides on the release frame
//! ([`selection_released`]); the app's frame acts afterwards on what
//! [`take_dropped`] hands it. The peers' rectangles reach the canvas through
//! the context, written each frame by [`share_peers`].

use crate::wire::Peer;

/// The other windows, as the app last read them.
#[derive(Clone, Default)]
struct PeerRects(Vec<Peer>);

/// A selection released over another window, waiting for the frame.
#[derive(Clone, Copy)]
pub struct Dropped {
    /// The window it was released over.
    pub pid: u32,
    /// The release point, in desktop pixels.
    pub desktop: egui::Pos2,
    /// Shift held at the release: a move, not a copy.
    pub shift: bool,
}

fn peers_id() -> egui::Id {
    egui::Id::new("pdfcer.siblings.peer-rects") // ui-text-exempt: a memory key
}

fn dropped_id() -> egui::Id {
    egui::Id::new("pdfcer.siblings.selection-drop") // ui-text-exempt: a memory key
}

/// Hand the other windows to the canvas for this frame.
pub fn share_peers(ctx: &egui::Context, peers: &[Peer]) {
    ctx.data_mut(|d| d.insert_temp(peers_id(), PeerRects(peers.to_vec())));
}

/// The desktop pixel under `at`, a point in this window.
#[must_use]
pub fn desktop_px(ctx: &egui::Context, at: egui::Pos2) -> Option<egui::Pos2> {
    let inner = ctx.input(|i| i.viewport().inner_rect)?;
    Some(((inner.min + at.to_vec2()).to_vec2() * ctx.pixels_per_point()).to_pos2())
}

/// The drop [`selection_released`] recorded, removed from the context.
#[must_use]
pub fn take_dropped(ctx: &egui::Context) -> Option<Dropped> {
    ctx.data_mut(|d| {
        let drop = d.get_temp::<Dropped>(dropped_id());
        d.remove::<Dropped>(dropped_id());
        drop
    })
}

/// A move drag of the selection has been released. When the pointer is
/// outside this window and over another, the drop is recorded for the frame
/// and `true` says the move must not be committed here.
pub fn selection_released(ctx: &egui::Context, shift: bool) -> bool {
    let Some(at) = ctx.input(|i| i.pointer.interact_pos()) else {
        return false;
    };
    if ctx.content_rect().contains(at) {
        return false;
    }
    let Some(desktop) = desktop_px(ctx, at) else {
        return false;
    };
    let peers = ctx.data(|d| d.get_temp::<PeerRects>(peers_id()).unwrap_or_default());
    let Some(peer) = peers.0.iter().find(|w| w.contains(desktop.x, desktop.y)) else {
        return false;
    };
    let pid = peer.pid;
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "window-selection-dropped onto={pid} desktop={:.0},{:.0} shift={shift}",
            desktop.x, desktop.y
        )
    });
    ctx.data_mut(|d| {
        d.insert_temp(
            dropped_id(),
            Dropped {
                pid,
                desktop,
                shift,
            },
        );
    });
    ctx.request_repaint();
    true
}
