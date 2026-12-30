//! # `panels::bookmarks` — the Bookmarks panel, re-exported from `pdfcer-gui-bookmarks`, and the clipboard it reaches

pub use pdfcer_gui_bookmarks::*;

use pdfcer_gui_canvas::clipboard::{self, Clipped};

/// The app's clipboard, as the panel's cut, copy and paste reach it.
pub const CLIPBOARD: Clipboard = Clipboard {
    read: read_outline,
    store: store_outline,
};

/// The clipboard's content, when it is a copied branch.
fn read_outline(ctx: &egui::Context) -> Option<OutlineClipped> {
    match clipboard::read(ctx)? {
        Clipped::Outline { clip, deepest_page } => Some(OutlineClipped { clip, deepest_page }),
        _ => None,
    }
}

/// Put a copied branch on the clipboard.
fn store_outline(ctx: &egui::Context, clipped: OutlineClipped) {
    let OutlineClipped { clip, deepest_page } = clipped;
    clipboard::store(ctx, Clipped::Outline { clip, deepest_page });
}
