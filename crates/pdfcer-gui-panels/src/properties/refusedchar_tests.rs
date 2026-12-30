//! The panel body draws the refused-character offer.

/// A text host whose restyle raises nothing; this test never restyles.
const NO_RESTYLE: pdfcer_gui_textedit::props::text::Host = pdfcer_gui_textedit::props::text::Host {
    restyle_or_runs: |_, _, _, _, _, _| {},
};

/// `body_sections` calls `refusedchar::section`: a recorded refusal is
/// adopted by the panel, not only by the section on its own.
#[test]
fn the_panel_body_adopts_a_recorded_refusal() {
    let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("subset-font-floor.pdf");
    let mut state = crate::PanelsState::default();
    let mut actions = Vec::new();
    // The engine's refusal for this fixture; see
    // `fixtures/subset-font-floor.PROVENANCE.md`.
    pdfcer_gui_textedit::props::refusedchar::record(
        0,
        0,
        'q',
        "SUBSET+pdfceSubsetDemo".to_owned(),
        false,
        None,
    ); // old-name-exempt: a BaseFont name the engine writes into the file
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 900.0),
        )),
        ..Default::default()
    };
    for _ in 0..2 {
        let _ = ctx.run_ui(input.clone(), |ui| {
            super::body(ui, &doc, &mut state, NO_RESTYLE, &mut actions);
        });
    }
    assert_eq!(state.refused_char_mut().showing(), Some('q'));
}
