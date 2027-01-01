//! What the strip holds for a page the reader leaves and comes back to.

use super::StripOrders;
use crate::opendoc::{OpenDoc, fixtures::open_fixture};
use pdfcer_gui_render::raster::PageTexture;

const FOUR_PAGES: &str = "pageops/four-pages.pdf";

/// Page 1 of a document on screen, drawn at the page's current epoch.
fn showing_the_first_page() -> OpenDoc {
    let mut doc = open_fixture(FOUR_PAGES);
    let ctx = egui::Context::default();
    let picture = egui::ColorImage::example();
    let [w, h] = picture.size.map(|side| side as u32);
    pdfcer_gui_render::pressure::record_other(
        &ctx,
        pdfcer_gui_render::pressure::Surface::Canvas,
        w,
        h,
    );
    let texture = ctx.load_texture("t", picture, Default::default());
    doc.page_texture = Some(PageTexture {
        texture,
        key: doc.render_key_for(0, 1.0),
        diagnostics: Default::default(),
        elapsed: Default::default(),
        card: Default::default(),
    });
    doc.page_texture_epoch = doc.page_epochs.get(0);
    doc
}

/// Turn to the second page and back.
fn away_and_back(doc: &mut OpenDoc) {
    for page in [1, 0] {
        doc.view.page_index = page;
        doc.rehome_current_page(doc.render_key_for(page, 1.0));
    }
}

#[test]
fn a_picture_of_the_old_settings_does_not_come_back() {
    let mut doc = showing_the_first_page();
    doc.page_epochs.bump_all();
    // Edits are counted separately, and the two counters can agree by chance.
    doc.edit_epoch = doc.page_epochs.get(0);
    away_and_back(&mut doc);
    assert!(doc.page_texture.is_none());
}

#[test]
fn a_page_drawn_after_a_settings_change_is_kept() {
    let mut doc = open_fixture(FOUR_PAGES);
    doc.page_epochs.bump_all();
    let mut shown = showing_the_first_page();
    doc.page_texture = shown.page_texture.take();
    doc.page_texture_epoch = doc.page_epochs.get(0);
    away_and_back(&mut doc);
    assert!(doc.page_texture.is_some());
    assert_eq!(doc.page_texture_epoch, doc.page_epochs.get(0));
}
