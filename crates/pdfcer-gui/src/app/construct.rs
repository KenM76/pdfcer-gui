//! Building a [`PdfcerApp`]: shell, ribbon, dock and the operator's saved state.

use egui_shell::commands::CommandRegistry;
use egui_shell::manifest::Shell;

use super::{PdfcerApp, Status, forward, prefs, quitting, remote, siblings};

impl PdfcerApp {
    /// Build the application, including its shell definition.
    #[must_use]
    #[allow(
        clippy::new_without_default,
        reason = "a defaulted PdfcerApp would have no shell manifest, no command registry, no panel registry and no settings store — a state this constructor can never produce and every method assumes away. See the type's own docs." // ui-text-exempt: lint justification, never displayed
    )]
    pub fn new() -> Self {
        let commands = registered_commands();
        let mut shell = validated_shell(&commands);
        trace_shell_size(&commands);
        let mut ribbon = seeded_ribbon(shell.as_ref());
        let panel_registry = registered_panels(&commands);
        let crate::app::modes::Startup {
            modes,
            layout,
            dock,
        } = start_modes(shell.as_ref(), &panel_registry, &mut ribbon);
        let recent = load_recent();
        let (settings, settings_store) = load_settings();
        let prefs = load_prefs();
        apply_paste_chords(shell.as_mut(), &prefs);
        Self {
            // Down, always. A fresh application is not quitting — see
            // `quitting`'s own test, which pins that because the failure
            // mode of the opposite is trying to quit on the first frame.
            quitting: quitting::Quitting::default(),
            status: Status::default(),
            // The operator's saved selection filter, or everything the shell
            // can pick if they have never set one. Never fails; see
            // `pickstore`'s header for the three on-disk states.
            pick_filter: pdfcer_gui_canvas::pickstore::load(),
            // Nothing is parked because nothing is open. `document_count()`
            // reads this pair as "no documents at all" rather than "one empty
            // document", which is what keeps the tab strip off the screen
            // until there is something to put in it.
            parked: Vec::new(),
            active_slot: 0,
            shell,
            commands,
            ribbon,
            phone: egui_shell::ribbon::phone::PhoneState::default(),
            phone_panel: None,
            panel_registry,
            dock,
            // No panel is parked until a tab menu chooses one.
            dock_menu_panel: None,
            modes,
            layout,
            recent,
            // Nothing has been created yet, so the first `file.new` of this
            // session makes `Untitled 1`. Not restored from disk — see the
            // field's own note on why yesterday's numbering is of no use to
            // anybody.
            created_documents: 0,
            // Not a title anything sets, so the first frame always sends one.
            last_window_title: String::new(),
            closing_others: None,
            tab_menu_target: None,
            recent_choice: None,
            font_change: None,
            markup_change: None,
            forward: forward::Forward::default(),
            panels: panels_state(&prefs),
            find: find_state(&prefs),
            dialogs: crate::dialogs::DialogsState::default(),
            settings,
            settings_store,
            settings_draft: None,
            form_preview_due: false,
            // Filled by `crate::run` the moment the window exists — the
            // constructor runs before it does. `None` here is the honest
            // starting value and is what a test-built app keeps.
            window: None,
            pen: pdfcer_gui_annots::markup::pen::Pen::default(),
            form_defaults: pdfcer_gui_base::formdraft::Remembered::with_look(prefs.form_style.look),
            acrobat: startup_acrobat(&prefs),
            prefs,
            remote: remote::Link::default(),
            siblings: siblings::Siblings::default(),
        }
    }
}

/// Every command this build has, plus the start-up hooks dialogs, canvas and editor need.
fn registered_commands() -> CommandRegistry {
    let mut commands = CommandRegistry::new();
    crate::shell::commands::register(&mut commands);
    // Save as PDF in the Print and Imposition windows asks through the app's picker.
    crate::dialogs::print::set_save_picker(|suggested, title| {
        match crate::app::files::pick_save_path(suggested, title) {
            crate::app::files::Picked::Path(path) => Some(path),
            _ => None,
        }
    });
    // Tab onto a field off screen scrolls it into view through the canvas's reveal.
    pdfcer_gui_forms::canvas::set_reveal(pdfcer_gui_forms::canvas::Reveal {
        fracs: pdfcer_gui_canvas::minreveal::fracs_for_canvas_rect,
        grace_frames: pdfcer_gui_canvas::minreveal::REVEAL_GRACE_FRAMES,
    });
    // The text editor copies through the shell's clipboard and asks Save's question.
    pdfcer_gui_textedit::hooks::set_hooks(pdfcer_gui_textedit::hooks::Hooks {
        copy: pdfcer_gui_canvas::textsel::clipboard::copy,
        has_file: crate::app::save::has_a_file,
    });
    // A typed letter's subset may grow from this computer's fonts; a suite never reads them.
    pdfcer_gui_textedit::installed::search_os_fonts(!cfg!(test));
    commands
}

/// The built-in manifest merged against `commands`, or `None` if it fails validation.
fn validated_shell(commands: &CommandRegistry) -> Option<Shell> {
    //
    // The comment on this constructor already said the merge resolves
    // every item against the registry and that *"resolution is what makes
    // a capability that is not compiled in disappear from the ribbon
    // rather than render as a dead control (R8, SHELL_FRAMEWORK.md §5b)"*.
    // It was describing a call that was not here: the built-in manifest
    // went straight to `validate_against`, which is **strict by design**
    // and rejects any reference to an unregistered command.
    //
    // ⇒ In a `--no-default-features` build, `file.sign` would have failed
    // validation, `shell` would have been `None`, and — because
    // `Capabilities::for_mode` returns FULL when the shell is absent —
    // **every authoring capability would have been granted to every mode**,
    // including Read. That is the exact failure a previous session hit from
    // the other direction, turning eight mode-gating tests red at once. A
    // lite build would have lost its ribbon and gained every permission.
    //
    // This is the fourth recorded instance of the same shape: a rule
    // written in a comment beside the code it governs is not a mechanism.
    // What makes it one now is `crate::shell::tests::the_built_in_manifest
    // _survives_a_build_without_an_optional_capability`, which merges
    // against a registry with the conditional commands withheld and
    // asserts the shell still validates.
    let built_in = crate::shell::built_in();
    let merged = egui_shell::manifest::merge(
        egui_shell::manifest::MergeInput::built_in(&built_in),
        commands,
    );
    // Disclosed, never silent — `manifest::merge`'s own rule, and the
    // reason it returns the report by value: *"a silently dropped ribbon
    // item is the operator seeing a button missing and concluding the
    // application removed it."* In a default build this loop runs zero
    // times, so the line's presence in a trace is itself the signal that
    // the binary was built smaller.
    for skip in merged.report.skips() {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("shell-item-skipped {skip}")
        });
    }
    let built_in = merged.shell;
    match built_in.validate_against(commands) {
        Ok(()) => Some(built_in),
        Err(error) => {
            // Not a panic. A validation bug in one tab must not cost
            // the operator the ability to open and read a document —
            // the ribbon is how you reach commands, not how you reach
            // the page. The trace names the offending item; the status
            // surface will say the ribbon is unavailable once it has
            // somewhere to say it (S2 gives it a home).
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed.
                    "shell-invalid {error}"
                )
            });
            None
        }
    }
}

/// Traces how much of the specified ribbon surface this build carries.
fn trace_shell_size(commands: &CommandRegistry) {
    // What this build does NOT have, stated once at start-up.
    //
    // `PLANNED` and `DIRECTED` are registries of deferred and
    // operator-directed ribbon entries. Reporting their sizes here is
    // not decoration: it is the one place a harness — or a person
    // reading a trace from a machine they cannot see — can learn how
    // much of the specified surface this binary actually carries. It
    // also keeps both lists live, so a stale entry is a compile
    // failure's neighbour rather than an unread comment.
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed.
            "shell commands={} planned={} directed={}",
            commands.ids().count(),
            pdfcer_gui_chrome::commandregisters::PLANNED.len(),
            pdfcer_gui_chrome::commandregisters::DIRECTED.len(),
        )
    });
}

/// A ribbon seeded with the manifest's first mode.
fn seeded_ribbon(shell: Option<&Shell>) -> egui_shell::ribbon::RibbonState {
    // Start in the first mode the manifest declares — Read.
    //
    // `RibbonState::new()` leaves the mode unset, and the shell reads an
    // unset mode as "this manifest has no modes, show every tab". That
    // is right for an application with no modes and wrong for one with
    // three: it renders a mode selector whose three positions govern
    // nothing, and every tab regardless. Setting it here removes the
    // inconsistent state rather than letting the first click repair it.
    //
    // Read rather than Edit because that is the operator's stated
    // intent for the feature — pdfcer should open looking like a reader
    // (`MODES_AND_PANELS.md` Part 1). It becomes a setting when the
    // settings surface lands; the default-mode choice is noted there.
    let mut ribbon = egui_shell::ribbon::RibbonState::new();
    if let Some(first) = shell.and_then(|s| s.modes().first()) {
        ribbon.set_mode(first.id.clone());
    }
    ribbon
}

/// One dock panel per registered panel command, labelled as that command.
fn registered_panels(commands: &CommandRegistry) -> egui_shell::dock::PanelRegistry {
    // Register every panel this build has, and open with the two that
    // answer "where am I" and "what is on this page" — the pair a
    // drafting reviewer reaches for first. Everything else is one
    // click away on View ▸ Panels rather than crowding the first
    // frame; `RIBBON_IA.md`'s progressive-disclosure argument applies
    // to the dock exactly as it does to the ribbon.
    // A panel's dock identity IS its ribbon command's id, and its
    // label and tooltip are that command's.
    //
    // One source of truth, and it buys two properties for free. The
    // tab in the dock and the toggle on View ▸ Panels can never
    // disagree about what a panel is called — they read the same
    // string. And a panel whose command is not registered is simply
    // never registered here either, so a capability that is not
    // compiled in loses its dock tab exactly as it loses its ribbon
    // control (`R8`, `SHELL_FRAMEWORK.md` §5b). The dock's fail-soft
    // loader then drops any saved layout entry naming it, and says so.
    let mut panel_registry = egui_shell::dock::PanelRegistry::new();
    for panel in pdfcer_gui_base::panelid::Panel::ALL {
        let id = panel.command_id();
        if let Some(command) = commands.get(id) {
            let mut info = egui_shell::dock::PanelInfo::new(id, command.label.clone())
                .with_icon(command.icon.clone());
            if let Some(tooltip) = &command.tooltip {
                info = info.with_tooltip(tooltip.clone());
            }
            panel_registry.register(info);
        }
    }
    panel_registry
}

/// The persisted modes, layout and dock; the ribbon takes the restored mode.
fn start_modes(
    shell: Option<&Shell>,
    panel_registry: &egui_shell::dock::PanelRegistry,
    ribbon: &mut egui_shell::ribbon::RibbonState,
) -> crate::app::modes::Startup {
    // The dock's arrangement is not this function's to invent any more.
    //
    // `modes::start` loads the persisted layout, adopts the manifest's
    // first mode, and applies that mode's remembered workspace — or its
    // built-in default on a first run. The hand-built `DockState` this
    // replaces was a placeholder from S3 that could not survive a
    // restart and did not vary with the mode selector, so the selector
    // changed which tabs the ribbon showed and nothing else.
    //
    // Every default is filtered through the live `PanelRegistry`, which
    // is what makes a compiled-out capability lose its dock tab as well
    // as its ribbon control (`R8`) rather than mounting an empty pane.
    let startup = crate::app::modes::start(shell, panel_registry);

    // THE RIBBON TAKES THE RESTORED MODE, and until 2026-09-06 it did
    // not — so *"open in the mode you were last in"* had been dead since
    // the day it shipped.
    //
    // `RibbonState` was set to the manifest's **first** mode a few dozen
    // lines above, because an unset mode makes the shell show every tab.
    // `Startup` then restored the operator's remembered mode into `Modes`,
    // the dock and the layout — but **not** into the ribbon, because the
    // ribbon had already been built. `Self::docks` reconciles the two once
    // per frame by comparing `ribbon.mode()` against `modes.active()`, and
    // the ribbon is the side it treats as authoritative. So the restored
    // mode survived exactly one frame and was then overwritten by Read.
    //
    // The trace said it was working, which is why nobody caught it.
    // `Modes::assemble` emits `mode-restore stored=Some("review")
    // using=Some("review")` — a true statement about what `assemble`
    // adopted — and one frame later `mode-changed from=Some("review")
    // to=read` undid it, forty lines further down a 230-line trace. ⇒ **A
    // start-up trace records what a stage decided, not what the frame
    // settled on**, and the two are different claims whenever a later
    // stage can overrule an earlier one. Measured by launching the release
    // binary off screen against a `layout.ron` holding `mode: Some(
    // "review")`, twice, once on a profile written fresh for the purpose.
    //
    // Why this is the operator's defect and not a tidy-up. `modes/mod.rs`
    // `assemble` carries the whole argument for remembering the mode, from
    // his own report of 2026-08-26 — *"I can't figure out how to click on
    // objects to edit them"* — and ends: *"Someone who spent an afternoon
    // in Edit came back the next morning to a program that had silently
    // forgotten."* That is precisely what has been happening. It bites
    // markup hardest, because markup is authored in **Review** and the
    // program reopened in Read every time.
    //
    // The `or_else` keeps the original behaviour for the three declines
    // `assemble` documents — no stored id, an id the manifest no longer
    // declares, no modes at all — where `active()` is `None` and the first
    // mode is still the right answer.
    if let Some(mode) = opening_ribbon_mode(startup.modes.active(), ribbon.mode()) {
        ribbon.set_mode(mode);
    }
    startup
}

/// The recent-files list; empty and unsaved under `cfg(test)`.
fn load_recent() -> crate::app::recent::RecentFiles {
    // The recent list is loaded for real, EXCEPT under `cfg(test)`.
    //
    // `RecentFiles::default()` points nowhere and can write nothing, which
    // is exactly what a unit test needs: several tests in this crate call
    // `PdfcerApp::new()` and then `open_path(engine_fixture(…))`, and
    // without this every `cargo test` run would file
    // `D:\Dev\pdfcer\fixtures\…` paths into the operator's own recent list
    // — scribbling on real user state from a test suite, in a folder the
    // operator owns and did not ask us to touch.
    //
    // The list's own behaviour is tested against a temporary directory
    // through `RecentFiles::load_in`, so nothing is left uncovered by
    // this; what is skipped is only the resolution of the real location,
    // which `recent::tests::the_recent_file_lives_beside_the_layout_file`
    // asserts against `pdfcer-core`'s answer without loading anything.
    if cfg!(test) {
        crate::app::recent::RecentFiles::default()
    } else {
        crate::app::recent::RecentFiles::load()
    }
}

/// The settings and where they live; defaults with no store under `cfg(test)`.
fn load_settings() -> (pdfcer_settings::Settings, pdfcer_settings::StoreLocation) {
    // Settings, loaded for real EXCEPT under `cfg(test)`, for exactly the
    // reason the recent list above is.
    //
    // `Settings::load` never fails — a missing file, an unreadable one, a
    // broken line or a newer schema all yield defaults with a reason in the
    // report — so the risk here is not a crash. It is that a unit test
    // would run against **the operator's own configuration**, so a suite
    // that passes on this machine could fail on another because somebody
    // had chosen `unmappable_code = omit`. A test asserting what the
    // application does must not depend on what its user prefers.
    //
    // `settings_report` is deliberately dropped rather than stored. Its
    // notes are a start-up disclosure — "line 4 is not a setting and was
    // skipped" — which belongs in the status bar, and wiring that surface
    // is a separate piece of work from making the settings reachable. What
    // must not happen is the notes being *shown in a dialog*: a
    // configuration problem may not stop pdfcer opening a file.
    let settings_store = if cfg!(test) {
        pdfcer_settings::StoreLocation {
            path: None,
            kind: pdfcer_settings::StoreKind::None,
        }
    } else {
        pdfcer_settings::resolve_store()
    };
    //
    // ⇒ Deleted rather than left, per the rule that a shell which keeps
    // overriding a default it agrees with is a second source of truth
    // waiting to disagree.
    let (settings, _report) = pdfcer_settings::Settings::load(settings_store.clone());
    (settings, settings_store)
}

/// The operator's preferences; defaults under `cfg(test)`.
fn load_prefs() -> prefs::Prefs {
    // Same `cfg(test)` reasoning as the settings and the recent list above:
    // a suite that read the developer's own preferences would pass on this
    // machine and fail on another because somebody had chosen `faster`.
    let prefs = if cfg!(test) {
        prefs::Prefs::default()
    } else {
        prefs::Prefs::load().0
    };
    if !cfg!(test) {
        let _ = pdfcer_gui_textedit::installed::warm(&prefs);
    }
    prefs
}

/// Points the paste chords and shortcuts at the operator's preferences.
fn apply_paste_chords(shell: Option<&mut Shell>, prefs: &prefs::Prefs) {
    // POINT THE TWO PASTE CHORDS AT THE OPERATOR'S CHOSEN ORDER —
    // `OPERATOR_REQUESTS.md` O58.
    //
    // Here rather than inside `built_in()` because the manifest is the
    // SHIPPED default and this is a preference: baking the choice into the
    // built-in layer would make the checked-in `built_in.ron` depend on
    // whoever last ran the program, and its equality test would fail on
    // every machine but one.
    //
    // After the load, necessarily — the preference does not exist until
    // then — and after `validate_against`, which is what decides whether
    // there is a keymap to edit at all.
    if let Some(shell) = shell {
        // The harness override wins for one run, if it is set. See
        // `PasteChords::from_environment` for why a seam exists here rather
        // than a check writing the operator's own preferences file.
        let order = prefs::PasteChords::from_environment().unwrap_or(prefs.paste_chords);
        pdfcer_gui_chrome::manifest::keys::apply(shell, order, &prefs.shortcuts);
    }
}

/// The panels, with page previews switched and budgeted as the operator left them.
fn panels_state(prefs: &prefs::Prefs) -> pdfcer_gui_panels::PanelsState {
    //
    // ⚠ `force_on` is the ONLY writer of the tick, and this call
    // is one of three, none of which is really an exception to
    // *“nothing but the operator writes it”*: what each replays is the
    // operator's own last instruction rather than a judgement pdfcer
    // formed. The distinction is the whole of O151 and is why
    // `ThumbnailCache::on` could go back to a plain `bool`: there is
    // still exactly one party deciding.
    //
    let mut panels = pdfcer_gui_panels::PanelsState::default();
    let pages = panels.pages_mut();
    pages.cache.force_on(prefs.page_previews);
    pages
        .cache
        .set_budget(pdfcer_gui_pages::thumbnails::budget_from_millis(
            prefs.page_preview_budget_ms,
        ));
    panels
}

/// The find state, with the operator's jump and trim choices.
fn find_state(prefs: &prefs::Prefs) -> pdfcer_gui_find::FindState {
    let mut find = pdfcer_gui_find::FindState::default();
    find.set_zoom_on_jump(prefs.find_zoom_on_jump);
    find.set_trim_query(prefs.find_trim_query);
    find
}

/// The Acrobat install on this machine; `None` under `cfg(test)`.
fn startup_acrobat(prefs: &prefs::Prefs) -> Option<crate::acrobat::Viewer> {
    // Loaded for real EXCEPT under `cfg(test)`, for exactly the
    // reason the settings and the recent list above are: a suite that
    // read the developer's own preferences would pass on this machine
    // and fail on another because somebody had chosen `faster`.
    // O122. Resolved here, once, and NOT under `cfg(test)` — the
    // same rule the three loads above follow, and for a stronger
    // reason than any of them. Resolving spawns `reg.exe`, so a suite
    // that did it would (a) be slower by five process launches per
    // constructed application and (b) produce a DIFFERENT verdict on
    // every machine, passing here where Acrobat Pro is installed and
    // failing on a build server where it is not. Everything about the
    // decision is asserted over values in `crate::acrobat::tests`,
    // where a fake machine can be described instead of found.
    if cfg!(test) {
        None
    } else {
        crate::acrobat::resolve(&crate::acrobat::windows::Windows, Some(&prefs.acrobat_path))
    }
}

/// **Which mode the ribbon opens in** — the restored one if there is one, and
/// otherwise whatever it was already set to.
fn opening_ribbon_mode(restored: Option<&str>, current: Option<&str>) -> Option<String> {
    restored.or(current).map(str::to_owned)
}

#[cfg(test)]
mod opening_mode_tests {
    use super::opening_ribbon_mode;

    /// The restored mode wins over whatever the ribbon was seeded with.
    #[test]
    fn a_restored_mode_beats_the_seeded_first_mode() {
        assert_eq!(
            opening_ribbon_mode(Some("review"), Some("read")).as_deref(),
            Some("review"),
        );
    }

    /// With nothing restored, the seed stands — the three declines
    /// `modes::assemble` documents (no stored id, an id the manifest no longer
    /// declares, no modes at all) all arrive here as `None` and must not clear
    /// a mode the ribbon already holds. Clearing it would make the shell show
    /// every tab in every mode, which is the state the seed exists to prevent.
    #[test]
    fn nothing_restored_keeps_the_seed() {
        assert_eq!(
            opening_ribbon_mode(None, Some("read")).as_deref(),
            Some("read"),
        );
    }

    /// Neither side has an answer — a manifest that failed to validate, so
    /// there are no modes to be in. `None`, not a fabricated id.
    #[test]
    fn no_modes_at_all_stays_unset() {
        assert_eq!(opening_ribbon_mode(None, None), None);
    }
}
