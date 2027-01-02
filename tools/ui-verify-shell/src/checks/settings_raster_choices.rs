//! `the_drawing_choices_are_saved_and_redraw_the_page` — **each question on
//! Settings ▸ How pages are drawn takes an answer, Save writes all four, and
//! the open page is drawn again.** Driven off the desktop with the scripted
//! pointer.
//!
//! Design and rationale: `docs/modules/ui-verify-shell/checks/settings_raster_choices.md`.

use std::path::Path;

use super::dimdrive::{into_view_of, launch_with, press, ui_rect_event};
use super::settings_render_limits::{
    DIALOG, OPEN_SETTINGS, PAGE_BODY, PLAIN, SAVE, SAVED, tones_after,
};
use crate::checks::driving::{declared, declared_in, declared_names, list};
use crate::checks::scripteddrive::{setting_written, userdata};
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::Session;
use crate::report::CheckReport;

const HEADING: &str = "settings.heading.drawing";
const REGIONS: &str = "settings.raster."; // ui-text-exempt: a trace region prefix, never displayed
/// Each question's settings-file key and an answer that is not its normal one.
const PICKS: [(&str, &str); 4] = [
    ("image_edges", "antialiased"), // ui-text-exempt: a settings-file key and value
    ("text_stroke_width", "one_pixel_floor"), // ui-text-exempt: a settings-file key and value
    ("sub_pixel_fill", "coverage"), // ui-text-exempt: a settings-file key and value
    ("glyph_raster", "exact"),      // ui-text-exempt: a settings-file key and value
];

/// See the module documentation.
pub struct TheDrawingChoicesAreSavedAndRedrawThePage;

impl Check for TheDrawingChoicesAreSavedAndRedrawThePage {
    fn name(&self) -> &'static str {
        "the_drawing_choices_are_saved_and_redraw_the_page"
    }

    fn defect(&self) -> &'static str {
        "Settings ▸ How pages are drawn does not offer one of its four choices, does not save \
         it, or leaves the open page drawn as it was"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

/// The page draws, every question is answered and saved, the page is redrawn.
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, pointer) = launch_with(ctx, report, &PLAIN, OPEN_SETTINGS, "raster", &[])?;
    let before = tones_after(&session, 0)?;
    if before.is_none() {
        return Err(Error::new("the page finished no render before the change."));
    }
    let data = userdata(ctx)?;
    if let Some((key, value)) = first_not(&data, |value, written| written != Some(value)) {
        return Err(Error::new(format!(
            "this sandbox already has {key} = {value} saved, so choosing it would prove nothing."
        )));
    }
    if let Some(failure) = answer_all(ctx, &session, &pointer)? {
        return Ok(Some(failure));
    }
    let saved = session.trace()?.mark();
    press(ctx, &session, &pointer, SAVE)?;
    if session.trace()?.last_after(SAVED, saved).is_none() {
        return Ok(Some(format!(
            "Save was pressed and no `{SAVED}` line followed."
        )));
    }
    let after = tones_after(&session, saved)?;
    report.note(format!("tones drawn before: {before:?}; after: {after:?}"));
    let _ = pointer.gone(&session);
    drop(session);
    if let Some((key, value)) = first_not(&data, |value, written| written == Some(value)) {
        return Ok(Some(format!(
            "`{value}` was chosen and saved, and the settings file says {key} = {:?}.",
            setting_written(&data, key)
        )));
    }
    Ok(after.is_none().then(|| {
        "the choices were saved and no render followed: the open page still shows the picture \
         drawn without them."
            .to_owned()
    }))
}

/// Open the page and give each question its answer from [`PICKS`].
fn answer_all(
    ctx: &CheckContext,
    session: &Session,
    pointer: &ScriptedPointer,
) -> Result<Option<String>> {
    let ui_rect = ui_rect_event(ctx)?;
    let trace = session.trace()?;
    if declared_in(&trace, ui_rect, DIALOG).is_none() {
        return Err(Error::new(format!(
            "`{OPEN_SETTINGS}` was invoked and no `{DIALOG}` appeared."
        )));
    }
    if declared_in(&trace, ui_rect, HEADING).is_none() {
        return Ok(Some(format!(
            "the Settings window declares no `{HEADING}`. Headings: {}.",
            list(&declared_names(&trace, ui_rect, "settings.heading."))
        )));
    }
    press(ctx, session, pointer, HEADING)?;
    for (key, value) in PICKS {
        let region = format!("{REGIONS}{key}.{value}");
        into_view_of(ctx, session, pointer, &region, PAGE_BODY)?;
        let trace = session.trace()?;
        if declared_in(&trace, ui_rect, &region).is_none() {
            return Ok(Some(format!(
                "the page declares no `{region}`. Declared: {}.",
                list(&declared_names(&trace, ui_rect, REGIONS))
            )));
        }
        press(ctx, session, pointer, &region)?;
    }
    if declared(&session.trace()?, ui_rect, SAVE).is_none() {
        return Ok(Some(format!("the Settings window declares no `{SAVE}`.")));
    }
    Ok(None)
}

/// The first of [`PICKS`] whose line in the settings file under `data` is not
/// `as_wanted(value, written)`.
fn first_not(
    data: &Path,
    as_wanted: impl Fn(&str, Option<&str>) -> bool,
) -> Option<(&'static str, &'static str)> {
    PICKS
        .into_iter()
        .find(|(key, value)| !as_wanted(value, setting_written(data, key).as_deref()))
}

#[cfg(test)]
mod tests {
    use super::{PICKS, first_not};

    #[test]
    fn one_choice_missing_from_the_file_is_found() {
        let dir = std::env::temp_dir().join(format!("raster-choices-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let file = dir.join("settings.txt");
        let chosen = |value: &str, written: Option<&str>| written == Some(value);
        let all: Vec<String> = PICKS.iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
        std::fs::write(&file, all.concat()).expect("it writes");
        assert_eq!(first_not(&dir, chosen), None);
        std::fs::write(&file, all[..3].concat()).expect("it writes");
        assert_eq!(first_not(&dir, chosen), Some(PICKS[3]));
        std::fs::remove_dir_all(&dir).expect("it is removed");
    }
}
