//! Wiring for [`pdfcer_gui_forms::fieldclip`]: the app's clipboard slot as its
//! [`Host`], and each verb's action queued as `Action::Field`.

use pdfcer_gui_forms::fieldclip::{ClippedField, Host, PasteAs, Refusal};
use pdfcer_gui_foundation::pagespace::PagePt;

use super::clipboard::{self, Clipped};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_forms::fieldclip as clip;

/// The slot every clip kind shares, and its same-page displacement.
pub const HOST: Host = Host {
    store: |ctx, fields| clipboard::store(ctx, Clipped::FormField(Box::new(fields))),
    read: |ctx| match clipboard::read(ctx)? {
        Clipped::FormField(fields) => Some(*fields),
        _ => None,
    },
    offset_pt: clipboard::PASTE_OFFSET_PT,
};

/// [`clip::copy`] into the shared slot.
pub fn copy(ctx: &egui::Context, doc: &OpenDoc) -> Result<ClippedField, Refusal> {
    clip::copy(HOST, ctx, doc)
}

/// [`clip::cut`], queuing the delete of every selected box.
pub fn cut(
    ctx: &egui::Context,
    doc: &OpenDoc,
    actions: &mut Vec<Action>,
) -> Result<ClippedField, Refusal> {
    let (clipped, delete) = clip::cut(HOST, ctx, doc)?;
    actions.extend(delete.map(Action::Field));
    Ok(clipped)
}

/// [`clip::paste`] onto `page`, queued.
pub fn paste(
    ctx: &egui::Context,
    doc: &OpenDoc,
    page: usize,
    mode: PasteAs,
    target: Option<PagePt>,
    actions: &mut Vec<Action>,
) -> Result<(), Refusal> {
    actions.push(Action::Field(clip::paste(
        HOST, ctx, doc, page, mode, target,
    )?));
    Ok(())
}

/// [`clip::duplicate`], queued.
pub fn duplicate(doc: &OpenDoc, actions: &mut Vec<Action>) -> Result<(), Refusal> {
    actions.push(Action::Field(clip::duplicate(HOST, doc)?));
    Ok(())
}

/// [`clip::carries_actions`] of the shared slot.
#[must_use]
pub fn carries_actions(ctx: &egui::Context) -> Option<bool> {
    clip::carries_actions(HOST, ctx)
}
