//! # `app::bands_tests` — the ribbon bands against this application's registry
//!
//! The bands live in `pdfcer-gui-bands`, below the register that names their
//! commands, so the pairing of the two is asserted here.

#![cfg(test)]

use pdfcer_gui_bands::{fontband, markupband};
use pdfcer_gui_measure::measure::MeasureKind;

/// Every custom kind the register lists for a band is drawn by it for that
/// command, and the command is registered.
fn drawn_as_registered(command_for: fn(&str) -> Option<&'static str>) {
    let mut registry = egui_shell::commands::CommandRegistry::new();
    crate::shell::commands::register(&mut registry);
    let mut seen = 0;
    for (id, kind, _) in pdfcer_gui_chrome::manifest::CUSTOM_BACKED {
        // Another renderer's kind.
        let Some(mapped) = command_for(kind) else {
            continue;
        };
        seen += 1;
        assert_eq!(
            mapped, *id,
            "`{kind}` is registered as backing `{id}` and its band draws it for `{mapped}`"
        );
        assert!(
            registry.get(id).is_some(),
            "`{id}` is drawn by its band and is not in the registry, so the control would \
             silently vanish"
        );
    }
    assert!(seen > 0, "the register lists none of this band's kinds");
}

#[test]
fn every_font_kind_in_the_register_is_drawn_by_its_band() {
    drawn_as_registered(fontband::command_for);
}

#[test]
fn every_markup_kind_in_the_register_is_drawn_by_its_band() {
    drawn_as_registered(markupband::command_for);
}

/// The tool banner names a measuring tool by its command, and the scale kind,
/// armed from inside a window, has none.
#[test]
fn every_measure_kind_but_scale_has_an_arming_command() {
    use crate::shell::commands::measure_command;
    for kind in [
        MeasureKind::Linear,
        MeasureKind::Perimeter,
        MeasureKind::Area,
        MeasureKind::Circular,
    ] {
        assert!(!measure_command(kind).is_empty(), "{kind:?}");
    }
    assert_eq!(measure_command(MeasureKind::Scale), "");
}
