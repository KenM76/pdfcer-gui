//! A selection dragged off this window's canvas and released over another
//! pdfcer-gui window is copied there: this window copies it to the clipboard
//! and asks the other to paste at the release point. Shift held at the
//! release moves it instead, by cutting it here once the other window has
//! taken it. The convention is the file manager's across containers: a drag
//! copies, Shift moves.
//!
//! The canvas decides on the release frame (`selectiondrop::selection_released`) and the
//! frame acts on it afterwards ([`PdfcerApp::selection_drop_poll`]), because
//! the canvas holds the document borrowed and the copy and the send need the
//! window. The peers' rectangles reach the canvas through the context, written
//! each frame by `siblings_poll` through `selectiondrop::share_peers`.

use eframe::egui;

use super::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use crate::text::siblings::WindowMoveRefusal;
use pdfcer_gui_siblings::selectiondrop::{self, Dropped};

/// The answer to one paste request, carried back to the frame.
pub(super) struct DropReply {
    pid: u32,
    result: Result<(), String>,
    /// The document and edit epoch to cut from when the drop was a move.
    then_cut: Option<(std::path::PathBuf, u64)>,
}

impl PdfcerApp {
    /// Copy a selection dropped on another window and ask that window to
    /// paste it, then settle the answers to earlier requests.
    pub(super) fn selection_drop_poll(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if let Some(drop) = selectiondrop::take_dropped(ctx) {
            self.send_selection(ctx, drop);
        }
        let replies: Vec<DropReply> = self.siblings.drop_replies.1.try_iter().collect();
        for reply in replies {
            self.settle_drop(ctx, reply, actions);
        }
    }

    fn send_selection(&mut self, ctx: &egui::Context, drop: Dropped) {
        let Some(peer) = self
            .siblings
            .peers
            .iter()
            .find(|w| w.pid == drop.pid)
            .cloned()
        else {
            return;
        };
        let Status::Open(doc) = &self.status else {
            return;
        };
        let copied = pdfcer_gui_canvas::clipboard::copy(ctx, doc);
        if !pdfcer_gui_clipverbs::clipboard::report_copy(doc, copied) {
            return;
        }
        let then_cut = drop.shift.then(|| (doc.path.clone(), doc.edit_epoch));
        let replies = self.siblings.drop_replies.0.clone();
        let wake = ctx.clone();
        let (pid, pipe) = (peer.pid, peer.pipe);
        let egui::Pos2 { x, y } = drop.desktop;
        std::thread::spawn(move || {
            let result = super::wire::send_paste(&pipe, x, y);
            let _ = replies.send(DropReply {
                pid,
                result,
                then_cut,
            });
            wake.request_repaint();
        });
    }

    /// Say why the other window did not paste, or finish a move by cutting
    /// here what it pasted.
    fn settle_drop(&mut self, ctx: &egui::Context, reply: DropReply, actions: &mut Vec<Action>) {
        if let Err(why) = reply.result {
            // ui-text-exempt: diagnostic trace, never displayed
            crate::diag::trace(|| format!("window-paste-refused to={} why={why:?}", reply.pid));
            pdfcer_gui_statusbar::decline::record_window_move(WindowMoveRefusal::SelectionNotSent(
                why,
            ));
            return;
        }
        // ui-text-exempt: diagnostic trace, never displayed
        crate::diag::trace(|| format!("window-paste-sent to={}", reply.pid));
        // A move cuts only what was copied: the same document, unedited since.
        let Some((path, epoch)) = reply.then_cut else {
            return;
        };
        let unchanged = matches!(&self.status, Status::Open(doc)
            if doc.path == path && doc.edit_epoch == epoch);
        if unchanged {
            self.dispatch_command(ctx, "edit.cut", actions);
        }
    }

    /// Paste the clipboard at a desktop point another window named.
    pub(super) fn paste_requested(
        &mut self,
        ctx: &egui::Context,
        x: f32,
        y: f32,
        actions: &mut Vec<Action>,
    ) {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "window-paste-received pid={} desktop={x:.0},{y:.0}",
                std::process::id()
            )
        });
        let at = ctx.input(|i| i.viewport().inner_rect).map(|inner| {
            (egui::pos2(x, y).to_vec2() / ctx.pixels_per_point() - inner.min.to_vec2()).to_pos2()
        });
        let caps = self.capabilities();
        pdfcer_gui_clipverbs::clipboard::paste_at(&self.status, caps, ctx, at, actions);
    }
}
