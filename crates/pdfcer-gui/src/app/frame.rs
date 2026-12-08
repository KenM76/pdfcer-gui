//! # `app::frame` — the per-frame update, in the one order it may happen in
//!
//!
//! ## The seam is a real one, not a line count
//!
//! `app/mod.rs` answers *"what is the application, and how is it built?"* —
//! the state, its fields, its one constructor, and the two surfaces
//! (`ribbon_band`, `docks`) that are pure layout. This file answers *"what
//! happens, in what order, sixty times a second?"*, which is the question with
//! the ordering constraints in it.
//!
//! Those constraints are the reason the split is worth making rather than
//! merely necessary. Almost every comment in [`PdfcerApp::ui`] is about
//! **sequence** — the theme before any widget, the keyboard before any widget
//! can consume a key, the dialogs after the docks so they are painted over
//! rather than under, the zoom anchor after the commands that raise one, the
//! rasterize last so it measures a settled frame. A reader auditing that order
//! now has it in one file with nothing else in it, which is the condition
//! under which an ordering bug is visible at all.
//!
//! The old shell is the argument: two independent regressions of the same key
//! landed two days apart in a 25,005-line `main.rs`, and neither noticed the
//! other.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/frame.md`.

use eframe::egui;

use super::state::Status;
use super::{PdfcerApp, REGION_CENTRAL_PANEL, keyboard, modes, window};

/// **A command to invoke once, from `PDFCER_DIAG_INVOKE`.**
fn scripted_invoke() -> Option<String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    /// How many of the listed commands have been rung.
    static RUNG: AtomicUsize = AtomicUsize::new(0);
    if !crate::diag::enabled() {
        return None;
    }
    let list = std::env::var("PDFCER_DIAG_INVOKE")
        .ok()
        .filter(|s| !s.is_empty())?;
    // ONE PER FRAME, not all at once. The commands are ordered because they
    // depend on each other — mode, then the tool the mode permits — and a mode
    // change is applied by draining the action queue, which happens at the end
    // of the frame that raised it. Ringing both in one frame would ask the
    // second command a question the first has not yet answered, and it would
    // decline for a reason that looks exactly like the feature being broken.
    let n = RUNG.load(Ordering::Relaxed);
    let id = list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .nth(n)?;
    RUNG.store(n.saturating_add(1), Ordering::Relaxed);
    Some(id.to_owned())
}

impl eframe::App for PdfcerApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        crate::insets::apply(ctx, raw_input);
        crate::softkeys::apply(raw_input);
    }

    /// **Flush what the debounce is still holding, before the process
    /// goes** — `OPERATOR_REQUESTS.md` O80.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // `flush` is a no-op when nothing is pending, so this costs an
        // `Option` read on the common exit and writes only when the debounce
        // was genuinely still holding something.
        self.remember_every_view();
        let wrote = self.layout.flush();
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            //
            // Traced even when nothing was written, because "the exit hook ran
            // and had nothing to do" and "the exit hook never ran" are the two
            // states this defect was hiding between, and a line that only
            // appeared on the write would not tell them apart.
            format!("exit-flush layout-written={wrote}")
        });
    }

    /// eframe 0.35's entry point is `ui`, **not** `update`.
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        crate::app::pace::frame();
        crate::diag::begin_ui_frame();
        let ctx = ui.ctx().clone();
        crate::insets::reserve(ui);
        // FIRST — read the OpenGL error flag, before this frame does any
        // GL work of its own.
        //
        // The ordering is the whole of why this is the first statement.
        // `eframe` runs all of `ui` and only then paints, so the uploads this
        // frame orders are performed after it returns and the errors they
        // raise are readable at the top of the NEXT frame. What is on the flag
        // right now therefore belongs to the previous frame, and
        // `pressure::poll` is handed the previous frame's record to match it
        // against. Move this later and every failure is attributed to a frame
        // that had not uploaded anything yet.
        //
        // In a release build nothing else reads that flag at all — `egui_glow`
        // gates its own check on `debug_assertions` — so a page raster that
        // failed for want of graphics memory is silent, and the canvas draws
        // an empty rectangle at full frame rate. That is O219.
        crate::render::pressure::poll(&ctx, frame.gl().map(std::sync::Arc::as_ref));
        crate::render::pressure::trace_texture_limit(&ctx);
        crate::render::card::keep(&ctx, frame.gl());
        // The window every dialog is owned BY, published once a frame.
        // See `dialogs::host::set_owner` for why it travels this way, and the
        // host's G3 section for what ownership buys.
        crate::dialogs::host::set_owner(&ctx, self.window);
        crate::canvas::clipseq::settle(&ctx);
        crate::canvas::keys::note_popup_at_frame_start(&ctx);
        crate::app::prefs::formstyle::keep(&ctx, &mut self.prefs, &self.form_defaults);
        crate::app::prefs::markuptools::keep(&ctx, &mut self.prefs);
        self.note_open_documents();
        if std::mem::take(&mut self.form_preview_due) {
            self.dialogs.open_xfa_preview(&ctx, &self.status);
        }
        crate::diag::trace_on_change("root-focus", || {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("focused={:?}", ctx.input(|i| i.viewport().focused))
        });

        // Step 0 — install the theme. See `DEFECTS.md` D10.
        //
        //
        // Two things are installed, and the second is the one whose absence
        // was invisible: `apply` writes the palette into **both** of egui's
        // light and dark `Style`s, and it stashes the whole `Theme` in
        // `ctx.data` where `Theme::of` retrieves it. `egui-shell`'s ribbon,
        // dock and splitter all call `Theme::of` for roles that have nowhere
        // to live in an `egui::Style` — the content backdrop, the label
        // plate. Without the stash they silently got the DEFAULT theme, so
        // the framework's chrome and egui's widgets painted from two
        // different palettes. `apply`'s own doc comment names that failure
        // and calls it the thing the module exists to prevent.
        //
        // **Per frame, not once at startup**, which is what that doc
        // prescribes: a theme change then takes effect immediately, with no
        // restart and no cache to invalidate. It is a handful of field writes
        // against a struct egui already owns.
        //
        //
        //
        // > There is also **no way to choose a preset**: the settings dialog is
        // > one of the unsalvaged Class-B surfaces, so even once `apply` is
        // > wired, the preset is whatever the code picks until that dialog
        // > lands.
        //
        // # The DRAFT wins over the live settings, and only for the theme
        //
        // Every other setting in that window is draft-until-Save. A theme
        // cannot be judged from a radio label — you choose it by *seeing* it —
        // so while the window is open the draft's token is the one installed.
        // The draft still governs what is SAVED; it just no longer governs
        // what is SHOWN, and the window's own radius line says so.
        //
        // Cancel drops the draft, so the look reverts with it. That is why
        // this is a two-line lookup rather than a separate "preview theme"
        // field with its own lifecycle: there is nothing to undo and nothing
        // that can get out of step with what will be written.
        //
        // # `unwrap_or_default`, and what it is covering
        //
        // A token this build does not recognise — from a settings file written
        // by a NEWER pdfcer — falls back to the default preset and the token is
        // **kept, not overwritten**. The window says so, quoting the name. The
        // alternative, silently rewriting it to `quiet` on the next save, would
        // destroy a setting the operator made in a different version of the
        // program they also run from the same folder.
        let theme_token = self
            .settings_draft
            .as_ref()
            .map_or(self.settings.theme.as_str(), |draft| {
                draft.working.theme.as_str()
            });
        let preset = egui_shell::theme::Preset::from_key(theme_token).unwrap_or_default();
        let theme = if preset == egui_shell::theme::Preset::System {
            // The accent is read once: the registry is not a per-frame source,
            // and a change made in Windows Settings applies on the next start.
            static ACCENT: std::sync::OnceLock<Option<[u8; 3]>> = std::sync::OnceLock::new();
            let accent = *ACCENT.get_or_init(native_window::system_accent);
            let dark = ctx.system_theme() == Some(egui::Theme::Dark);
            egui_shell::theme::Theme::for_system(dark, accent)
        } else {
            egui_shell::theme::Theme::new(preset)
        };
        theme.apply(&ctx);
        crate::diag::trace_changed("theme-caption", || {
            format!("theme-caption pts={}", theme.metrics.ribbon_caption_pts) // ui-text-exempt: diagnostic trace
        });
        crate::app::caption::sync(&ctx);
        // Step 0a-bis — publish the application's own colour roles.
        //
        // Beside `apply` rather than in `configure_context`, for `apply`'s own
        // reason: the operator can change the preset from the Settings window,
        // and a one-time install would mean a restart to see the effect.
        //
        // `FEATURES.md` carried the absence of this call as a ⬜ row for a whole
        // phase — `snap_indicator_tint` returned `None` on every frame and the
        // snap marker silently fell back to the selection stroke, which is the
        // shape of failure `Overlays::get`'s `Option` makes invisible: nothing
        // looks broken, the cue is simply not there.
        crate::canvas::overlays::install(&ctx, &theme);

        //
        // # Why it is here and not in `configure_context`
        //
        // Same reason the theme is: the operator can change it, so a one-time
        // call at start-up would mean a restart to see the effect.
        //
        // # Why the epsilon guard, given that egui already guards
        //
        // `Context::set_zoom_factor` (`egui-0.35.0/src/context.rs:2269-2280`) does test
        // before acting — but on **exact float equality**. A bit-identical
        // `f32` handed straight back is absorbed and costs nothing, so this
        // guard is not covering a naive upstream.
        //
        // What `!=` misses is every *derived* value, which is what a
        // continuous, operator-settable quantity actually produces: a
        // percentage that has been formatted and re-parsed through the
        // preferences file, a slider mid-drag, anything that has been through
        // `normalise_ui_scale`. Those land a hair off the stored value, egui's
        // equality test sees a change, and the cost is real — a trip requests a
        // repaint on **every viewport** and re-derives `screen_rect` on the
        // next pass (`egui-0.35.0/src/context.rs:431-443`). An epsilon is the right *kind* of
        // guard for a quantity with no exact representation; exact equality is
        // the right kind for a token.
        //
        // Note also that `zoom_factor()` does not reflect a set until the pass
        // **ends** (`egui-0.35.0/src/context.rs:2258`), so this read returns what the previous
        // frame settled on — which is exactly what "has it changed since last
        // frame?" wants, and is why a set-then-read-back within one frame would
        // prove nothing.
        //
        // # The draft wins, exactly as it does for the theme
        //
        // These two are the only settings in the window that take effect
        // before Save, and the argument is identical in both cases: **you
        // cannot judge either from a label.** A theme is chosen by seeing it;
        // a scale is chosen by seeing whether you can read the ribbon at it.
        // The draft still governs what is SAVED — Cancel drops it and the size
        // reverts with it, with no separate preview state to get out of step.
        //
        // The settings window's own radius line says so, so this is disclosed
        // rather than merely true.
        //
        // # What it does NOT do, and why that is right
        //
        // It does not touch the page. `set_zoom_factor` moves
        // `ctx.pixels_per_point`, which `viewer::raster_scale` already reads —
        // so the canvas re-rasterises at the new device density and the
        // document stays exactly the same size **relative to the window**. A
        // bigger UI genuinely does mean a smaller visible page, because the
        // ribbon and the panels take more of the window; that is the honest
        // consequence of the setting and not something to compensate for.
        //
        // The rasters keyed on `pixels_per_point` — the page texture, the
        // strip, the Pages thumbnails — invalidate through their own existing
        // keys, so nothing here has to know about them.
        let ui_scale = self
            .settings_draft
            .as_ref()
            .map_or(self.prefs.ui_scale, |draft| draft.working_prefs.ui_scale);
        // A tenth of a step: finer than any change an operator can make with
        // the control, coarse enough that float noise never trips the setter.
        if (ctx.zoom_factor() - ui_scale).abs() > crate::app::prefs::UI_SCALE_STEP / 10.0 {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "ui-scale from={:.2} to={ui_scale:.2} ppp={:.3}",
                    ctx.zoom_factor(),
                    ctx.pixels_per_point(),
                )
            });
            ctx.set_zoom_factor(ui_scale);
        }

        // Step 0b¹ — **publish the root window's size in POINTS, and the
        // pixels-per-point it was drawn at.**
        //
        // ```text
        // pdfcer-diag window-inner rect=[[0.0 0.0] - [1100.0 800.0]] ppp=1.000 zoom=1.00
        // ```
        //
        // # Why the application has to say this, rather than a harness working it out
        //
        // A harness can measure the OS window with `GetClientRect`, which gives
        // **physical pixels**, and it can read a `ui-rect` line, which is in
        // **egui logical points**. The number that joins them is
        // `pixels_per_point`, and until this line existed nothing published it
        // — so every check that needed it multiplied the OS DPI ratio by the
        // scale it had just *asked for*, which is not a measurement of
        // anything. It is the assumption restated.
        //
        //
        // # What a reader may and may not conclude from it
        //
        // `rect` is `ctx.content_rect()` — the root viewport's own area, in
        // points, origin at the client area's top-left corner, which is the
        // same origin every `ui-rect` line uses. `ppp` is
        // `ctx.pixels_per_point()`, the number egui is *actually* drawing at
        // this frame. `zoom` is `ctx.zoom_factor()`, the preference's
        // contribution to it; `ppp = native_ppp × zoom`, so publishing both
        // lets a reader separate "the operator asked for a bigger UI" from
        // "the monitor is at 150%".
        //
        // ⚠ **It is the application reporting on itself, so it needs an
        // independent calibration and the check performs one**: `client_px /
        // rect.width` must equal `ppp`, and the left side comes from the OS.
        // A build that published a `ppp` it was not drawing at is caught by
        // that comparison rather than believed.
        //
        // Emitted through `trace_on_change`, so a window sitting still costs
        // one string compare per frame and a resize reports its travel.
        crate::diag::trace_on_change("window-inner", || {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "rect={:?} ppp={:.3} zoom={:.2}",
                ctx.content_rect(),
                ctx.pixels_per_point(),
                ctx.zoom_factor(),
            )
        });

        // Step 0b² — **carry the persisted Smart-Selector answer into the
        // canvas's live copy** — `OPERATOR_REQUESTS.md` O70.
        //
        // One direction only, and written every frame rather than seeded once:
        // `Prefs` is where the answer survives a restart and `egui::Memory` is
        // where the click path can read it, so this is a mirror rather than a
        // second opinion. Writing it every frame means a change made anywhere
        // that touches `Prefs` — the file on disk, a future Settings row —
        // reaches the canvas on the next frame without that surface having to
        // know this mechanism exists.
        //
        // `sync`, not `set_enabled`: the latter also LEAVES whatever
        // container the operator is inside, which is right for a deliberate
        // press and wrong for a mirror that runs sixty times a second.
        crate::canvas::smart::sync(&ctx, self.prefs.smart_select);

        // Step 0b³ — **the same mirror for the chunk boxes** —
        // `OPERATOR_REQUESTS.md` O215. One direction, every frame, for the
        // reason stated immediately above; `crate::canvas::chunks` carries why
        // that switch has two homes at all.
        crate::canvas::chunks::sync(&ctx, self.prefs.text_chunks);
        crate::canvas::textedit::promote::sync(&ctx, self.prefs.open_paragraphs);

        // Step 0b⁴ — **the same mirror for the recognised-text colour** —
        // `OPERATOR_REQUESTS.md` O229. One direction, every frame, for the
        // reason stated above; `crate::canvas::ocrlayer::COLOUR_KEY` carries
        // why the painter needs a copy it can reach with a context alone.
        crate::canvas::ocrlayer::sync(&ctx, self.prefs.ocr_layer_colour);

        // Coloured icons (O232): from the draft while Settings is open, so
        // ticking the box previews at once, as `ui_scale` above does.
        let colour_icons = self
            .settings_draft
            .as_ref()
            .map_or(self.prefs.colour_icons, |d| d.working_prefs.colour_icons);
        crate::icons::accent::sync(&ctx, colour_icons);

        // Step 0b² bis — **measure the page's content digest**, on the one
        // frame-level `&mut` this shell has.
        //
        //
        // Silent when a render is in flight and the `Arc` is shared. That is
        // safe rather than lucky: the digest is stored with the epoch it was
        // measured at, and is ignored once that epoch is stale.
        if let Status::Open(doc) = &mut self.status {
            doc.refresh_content_generation();
            crate::canvas::runsplit::refresh(doc);
            crate::app::handsigned::refresh(&ctx, doc);
        }

        crate::diag::frame_phase("prelude");
        // Step 0b³ — **publish whether this mode edits page content**, for
        // the canvas helpers that have no `Capabilities` to hand (O71).
        //
        // Before anything draws, so no surface can read last frame's answer.
        // `capability::publish_edit_content`'s docs carry why this is a
        // published value rather than a fifth parameter threaded through two
        // call chains — and the obligation that comes with it: one writer, and
        // it is this line.
        let caps = self.capabilities();
        crate::app::modes::capability::publish_edit_content(&ctx, caps.edit_content);
        //
        // `canvas::tool::store_capabilities` was called from exactly one place:
        // `on_mode_capabilities_changed`, which runs **when the mode CHANGES**.
        // Its own comment argued that was the right home — *"this is the ONE
        // function that runs when the answer changes"* — and for a value read
        // only after a mode switch it was.
        //
        // ⇒ **On a fresh launch nothing has changed.** The application starts in
        // Read, no mode switch has happened, nothing was ever stored, and
        // `canvas::tool::capabilities` returns its `Capabilities::FULL`
        // fallback — a deliberately permissive default, chosen so a unit test
        // with a bare `Context` is not silently gated.
        //
        // That was harmless while the only reader was `panels::tool::idle`,
        // which uses it to pick a *sentence*. It stopped being harmless the
        // moment `panels::bookmarks` used it to decide whether to draw the
        // AUTHORING half of a panel: on first launch, in Read, the panel read
        // FULL and drew Add, Rename, Remove, Copy and Cut — the exact defect
        // that gating was written to remove, surviving in the one state an
        // operator always starts in.
        //
        // The lesson is not "publish more". It is that a value stored **on
        // change** has no value **before the first change**, and a permissive
        // fallback turns that gap into a silently-ungated surface. A gate whose
        // default is "allow" must be published unconditionally or not read at
        // all.
        //
        // Beside `publish_edit_content` and for its stated reason: before
        // anything draws, so no surface can read last frame's answer, and one
        // writer. `store_capabilities` is an `insert_temp` of a `Copy` struct —
        // the per-frame cost is a hash-map write.
        //
        // `on_mode_capabilities_changed` keeps its job: RETIRING what a new
        // mode forbids. That is genuinely a change-triggered act and must not
        // run every frame.
        crate::canvas::tool::store_capabilities(&ctx, caps);

        // Step 0c — clear any bitmap cursor, BEFORE anything draws.
        //
        // `egui::PlatformOutput::take` keeps `cursor_image` across frames —
        // *"sticky between frames"*, in its own comment — and `egui-winit`'s
        // `apply_cursor` prefers the image over `cursor_icon` whenever one is
        // present. So a bitmap set once by the canvas outlives every later
        // `set_cursor_icon` from anywhere in the application: the crosshair
        // would follow the pointer onto the ribbon, into the panels, over the
        // scrollbars, and stay there after the document was closed.
        //
        // One place resets and one place asks. `canvas::interact` re-asserts it
        // on the frames it wants it, which is strictly later in this function,
        // so a frame where the canvas does not run — no document, or a full
        // overlay — cannot leave a stale cursor behind. That last case is the
        // one a "clear it when the tool retires" version would miss.
        //
        // Costs one `Option` write per frame. See `canvas::cursor` for why the
        // application supplies its own crosshair at all.
        ctx.set_cursor_image(None);

        // Step 0d — **publish which document every surface is drawing**,
        // before any of them draws.
        //
        // One writer, at a known point in the frame, before anything reads —
        // which is the property that makes `crate::pagedrag::ActiveDocument`
        // safe to keep in the context rather than thread through three
        // signatures. `egui_shell::theme::Theme::of` is the precedent and the
        // same shape.
        //
        // Cleared when nothing is open, rather than left stale: a page drag
        // that outlived its document would otherwise name a slot that is no
        // longer there.
        match &self.status {
            Status::Empty => crate::pagedrag::clear_active(&ctx),
            _ => {
                let label = self
                    .active_path()
                    .map(|p| crate::text::doctabs::tab_label(p, false))
                    .unwrap_or_default();
                crate::pagedrag::publish_active(&ctx, self.active_slot, label);
            }
        }

        // Step 0e — rotate the page drag's landing slots, before any
        // surface can write one.
        //
        // `crate::pagedrag::begin_frame` is the single owner of the clear, and
        // its docs carry the argument: two surfaces can resolve a landing and
        // neither is in a position to clear the other's, so the clear cannot
        // belong to a surface at all.
        crate::pagedrag::begin_frame(&ctx);

        // Step 0f — **the window title**, from what is open.
        //
        // The only surface that reaches an operator who is not looking at the
        // application: Alt-Tab, the taskbar and the accessibility window list
        // all read it, and none of them can see the tab strip. See
        // `crate::text::doctabs::window_title` for the three forms and for why
        // the count is in it.
        //
        // Step 0f′ — **the way out of read mode, resolved once**, before
        // either surface that states it draws.
        //
        // `OPERATOR_REQUESTS.md` O115: *"I didn't see a way to get back out of
        // read mode."* Read mode hides the ribbon, and the only control that
        // turns it off is on the ribbon — so the mode hides its own exit and the
        // chord is the whole of what is left.
        //
        // One writer, here, from `self.shell` — which is the same map
        // `keyboard::commands` dispatches from twenty lines below. The title and
        // the status bar then both read `window::exit_chord`, so the two
        // statements cannot disagree with each other, and neither can disagree
        // with the key. See `app::window`'s "Getting back out" section for why a
        // hard-coded `Ctrl+H` in the catalog would be worse than saying nothing.
        //
        // Costs one keymap scan (~60 entries, no allocation unless bound) and
        // two `insert_temp`s per frame. It is unconditional rather than gated on
        // `read_mode(&ctx)` for the reason `store_capabilities` above it is:
        // **a value stored only when a state is entered has no value before the
        // first entry**, and the failure mode of publishing too little here is a
        // silent surface in the one state it was written for.
        crate::app::window::publish_exit_chord(&ctx, self.shell.as_ref());

        // Sent only when it changes — see `last_window_title`.
        //
        // The read-mode statement is threaded in rather than appended by this
        // caller: `crate::text::doctabs::window_title` owns where it goes (the
        // front, so the taskbar's ellipsis cannot eat it) and R1 puts the joined
        // string an operator reads in the catalog, not in a `format!` here.
        let read_mode_exit = crate::app::window::read_mode(&ctx).then(|| {
            crate::app::window::exit_chord(&ctx).map_or_else(
                || crate::text::window::title_read_mode_unbound().to_owned(),
                |chord| crate::text::window::title_read_mode(&chord),
            )
        });
        let title = crate::text::doctabs::window_title(
            self.active_path(),
            self.document_count(),
            read_mode_exit.as_deref(),
            crate::text::doctabs::stamp_for_title(env!("PDFCER_BUILD_TIME")),
        );
        if title != self.last_window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("window-title {title:?}")
            });
            self.last_window_title = title;
        }

        // Step 0½ — THE SCRIPTED KEYSTROKE, for a window OS input cannot
        // reach.
        //
        // Before `collect` and before `commands`, because it is delivering a
        // key press and a key press arrives before anything reads one. See
        // [`keyboard::scripted_press`] for why a seam that called the action
        // directly would be worthless, and why `PDFCER_DIAG_INVOKE` cannot do
        // this job: the zoom and page verbs have no registered command id, and
        // giving them one to suit a harness would be a ribbon decision.
        keyboard::scripted_press(&ctx);

        crate::diag::frame_phase("setup");
        // Step 1 — keyboard, before any widget can consume a key.
        let page_count = match &self.status {
            Status::Open(doc) => Some(doc.pages.len()),
            _ => None,
        };
        let mut actions = keyboard::collect(&ctx, page_count);
        // Documents Android's picker returned since the last frame; see `filedialog`.
        #[cfg(target_os = "android")]
        actions.extend(
            crate::filedialog::take_picked(&ctx)
                .into_iter()
                .map(crate::app::actions::Action::Open),
        );
        #[cfg(target_os = "android")]
        crate::app::dispatch::models::answered(&mut self.dialogs, &self.status);
        #[cfg(target_os = "android")]
        crate::app::dispatch::phoneprint::report_failure(&self.status);

        // Step 1 — **files dragged onto the window**, read before anything
        // is drawn.
        //
        // `egui` reports drops on the CONTEXT, not on a widget: `RawInput`
        // carries `dropped_files` for the whole window and nothing narrows it to
        // a rect. So this is the only correct place for it — reading it inside
        // the canvas would miss a drop on the ribbon or on a dock panel, and the
        // operator would learn that the program accepts drops *sometimes*, which
        // is worse than never.
        //
        // Nothing in this shell read that field at all until 2026-08-19. The
        // operator's report — *"can't drag and drop a jpg file onto a new
        // pdf"* — was entirely true, and it made a WORKING Insert-image button
        // look broken, because both were tried in the same minute and only one
        // of them told him anything.
        //
        //
        // `crate::app::filedrag` records the drop and the point it landed on,
        // and any surface drawn later this frame may CLAIM it: the Pages panel
        // claims a document dropped onto its thumbnails and inserts the pages
        // at the gap under the pointer. Whatever nobody claims falls through to
        // `dropped::resolve` below, unchanged — which is why the reading and
        // the acting are now at opposite ends of the frame.
        crate::app::filedrag::poll(&ctx);

        // Step 1a — the chords the MANIFEST binds.
        //
        // This is the second half of the one-owner-per-chord fix. The
        // keymap is data — `egui-shell` deliberately does not dispatch it,
        // because "the application owns the question of what has focus and
        // what a chord means" — so until now every binding in it was a
        // documented promise with nothing behind it, and `keyboard::collect`
        // quietly bound two of the same chords to something else.
        //
        // `keyboard::commands` returns command *ids*, which go through the
        // same dispatcher a ribbon click does. That is what makes a chord and
        // its button incapable of disagreeing.
        //
        // Owned rather than borrowed (`Vec<String>`) because dispatching
        // needs `&mut self` and the keymap lives in `self.shell`. It is empty
        // on all but the handful of frames where a chord was actually
        // pressed.
        //
        //
        // The ribbon hides a tab and the canvas asks `Capabilities`; between
        // them sat this, dispatching by id and consulting neither — so Read
        // hid the Edit tab and `Ctrl+E` still reached `edit.text`. The rule
        // lives in `modes::capability::offers_command`, beside the other
        // statement of what a mode permits, rather than here: this is the
        // choke point that *applies* it, and a second copy of the rule at the
        // point of application is how the two come to disagree.
        //
        // Filtered rather than refused inside `dispatch_command`, because a
        // command the mode does not offer is not a command that *failed* —
        // there is nothing to report and nothing to trace as declined. The
        // chord simply is not bound in this mode, which is what the operator
        // sees: no tab, no button, no effect.
        let chord_commands =
            keyboard::commands(&ctx, self.shell.as_ref().and_then(|s| s.keymap.as_ref()));
        let mode = self.ribbon.mode().map(str::to_owned);
        for id in chord_commands {
            if !modes::capability::offers_command(self.shell.as_ref(), mode.as_deref(), &id) {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed.
                        "chord-not-offered id={id} mode={}",
                        mode.as_deref().unwrap_or("-")
                    )
                });
                continue;
            }
            self.dispatch_command(&ctx, &id, &mut actions);
        }

        // Step 1a½ — THE SCRIPTED INVOCATION, once, for a headless run.
        //
        // See [`scripted_invoke`]. It is here rather than earlier because it
        // must reach the SAME choke point a chord reaches, one line above:
        // a seam that bypassed `dispatch_command` would be exercising a path
        // no operator has, which is the failure this whole channel exists to
        // avoid.
        if let Some(id) = scripted_invoke() {
            //
            // `view.panel_float`, `_dock` and `_close` act on *the panel the
            // operator right-clicked*, which arrives through
            // `PdfcerApp::dock_menu_panel` — see `dispatch::panels`' header.
            // A harness has no pointer and no menu, so without this the three
            // commands were **unreachable headlessly**: the seam would fire
            // them, they would find no parked panel, and they would correctly
            // do nothing — which is symptom-identical to the feature being
            // broken.
            //
            // `D:/dev/rag/egui/a_harness_seam_that_fires_one_command_cannot_reach_anything_behind_a_mode.md`
            // is the same finding one turn earlier: that one added the comma
            // list because a capability could take two commands to reach; this
            // adds the operand because a capability can take a command **and a
            // noun**. Both are the same rule — a seam that can express less
            // than the interface can leaves part of the interface unverifiable
            // — and the answer is to widen the seam rather than to write a
            // check that asserts something easier.
            //
            // Spelled `view.panel_float@view.panel_layers`: the id, an `@`,
            // and the PanelId. `@` because it appears in no command id and no
            // panel id, so the split cannot be ambiguous.
            let (id, operand) = match id.split_once('@') {
                Some((id, panel)) => (id.to_owned(), Some(panel.to_owned())),
                None => (id, None),
            };
            self.dock_menu_panel = operand.as_deref().map(egui_shell::dock::PanelId::new);
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("diag-invoke id={id} operand={operand:?}")
            });
            self.dispatch_command(&ctx, &id, &mut actions);
            // Drained whether or not the command read it, so a seam-supplied
            // operand cannot survive into the next frame's dispatch — the same
            // one-call window `dispatch::panels::take_menu_panel` enforces for
            // the menu path.
            self.dock_menu_panel = None;
        }
        self.remote_poll(&ctx, &mut actions);
        self.siblings_poll(&ctx, &mut actions);
        self.overprint_seed_poll(&ctx);

        crate::diag::frame_phase("input");
        // Step 1b — the ribbon, above the canvas.
        //
        // Added before the `CentralPanel` because panel composition order is
        // load-bearing for both geometry and Tab focus: a panel added later
        // carves its space from what is left, so the canvas must be last or
        // it takes the whole window and the ribbon draws over it.
        //
        // The shell executes nothing. `show` returns the handler tokens the
        // operator invoked this frame, and they are translated into
        // `Action`s here — the same one-choke-point discipline every other
        // surface follows. A token with no arm yet is not an error; at S2
        // most of the ribbon is scaffolding for behaviour that lands later,
        // and `dispatch_token` says so per token rather than silently.
        // Read mode's whole effect is here: the ribbon and the docks are not
        // added to the frame. Why it is not `mode.read`, why the status bar
        // below stays and how the operator gets back out are all in [`window`];
        // a composition step deciding any of that would be a second rule.
        // Full screen on an open document is the page alone; with nothing open
        // the ribbon stays, or the window would be a blank rectangle.
        let page_only = window::page_only(&ctx) && matches!(self.status, Status::Open(_));
        let chrome = window::draws_chrome(&ctx) && !page_only;
        let phone = egui_shell::ribbon::phone::is_phone(&ctx);
        crate::app::pageonly::hint(&ctx, page_only);
        if chrome {
            self.ribbon_band(ui, &mut actions);
        }
        // Drawn in Read mode too: a question nobody can see is a refusal.
        self.remote_banner(ui);

        crate::diag::frame_phase("ribbon");
        // Step 1b¹ — the DOCUMENT TAB STRIP, under the ribbon and over
        // everything else.
        //
        // Composition order, not preference, and the same rule the ribbon and
        // the status bar are placed by: a full-width bar must be added before
        // any side panel or it starts at the dock's edge instead of spanning
        // the window.
        //
        // `exact_size`, never `default_height`, for the reason the status bar
        // carries at greater length: a chrome surface whose height follows its
        // content, sitting above a viewport that fits a page to itself, is a
        // measured feedback loop (R128). The strip's height is a constant in
        // `egui_shell` and this is where that constant is honoured.
        //
        // Behind `chrome` with the ribbon and the docks. Read mode's stated
        // purpose is the largest possible page, and an operator who has asked
        // for that has not asked to keep a tab strip — `Ctrl+Tab` still
        // switches documents, exactly as every other command still works from
        // the keymap while its button is hidden.
        //
        // Drawn even with ONE document open. Chrome, VS Code and Acrobat all
        // do, and the alternative costs the feature its discoverability: an
        // operator who has never seen a tab has no reason to believe a second
        // document is possible. `app::doctabs` §2 carries the argument.
        if chrome && !phone && self.document_count() > 0 {
            egui::Panel::top("document-tabs")
                .exact_size(egui_shell::tabstrip::STRIP_HEIGHT)
                .show(ui, |ui| {
                    self.document_tabs(ui, &mut actions);
                });
        }
        // The signing strip, under the tab of the document it counts; drawn
        // in Read mode too, since a signing task is not chrome.
        self.sign_strip(ui, &mut actions);

        crate::diag::frame_phase("strips");
        // Step 1b² — the status bar, before the docks.
        //
        // **Order, not preference.** This module's own header states the rule
        // the old shell was bitten by: *"a full-width bar must be added
        // before any side panel, or it starts at the side panel's edge
        // instead of spanning the window."* A status bar that stops at the
        // dock is not a status bar.
        //
        // `exact_size`, never `default_height`: a content-driven status
        // height and a per-frame fit-to-viewport zoom form a measured
        // feedback loop — 230 % → 224 % → 215 % drift from a status line
        // that grew (R128, `D:\dev\rag\egui\bottom_panel_height_...md`).
        if !page_only {
            egui::Panel::bottom("status")
                .exact_size(crate::app::status::height_for(&theme))
                .show(ui, |ui| {
                    // Three disjoint field borrows through `self`, as at the
                    // canvas call site below: the bar reads the status and
                    // writes the Find toggle's and the selection filter's own
                    // state.
                    //
                    // The filter is compared before and after rather than
                    // reporting its own change. `PickFilter` is `Copy` and
                    // eleven bytes wide, so a snapshot costs less than the
                    // dirty flag it replaces — and, more to the point, it
                    // cannot be forgotten by a future row added to the popup.
                    // A control that mutated the filter without setting a flag
                    // would persist nothing and look completely correct.
                    let filter_before = self.pick_filter;
                    // Same comparison seam as the filter, for the same reason:
                    // a snapshot of a `Copy` value cannot be forgotten by a future
                    // control added to the popup, where a dirty flag can.
                    let max_zoom_before = self.prefs.max_zoom_percent;
                    // And the wheel-paging choice, snapshotted for the same
                    // reason and saved by the same branch — O30. Two preferences
                    // reachable from one bar, and the file is written whole, so
                    // one comparison and one save covers both. Adding a second
                    // save call here would write the file twice on the frame a
                    // future control changed both.
                    let wheel_before = self.prefs.wheel_paging;
                    crate::app::status::show(
                        ui,
                        &self.status,
                        &self.commands,
                        &mut self.find,
                        &mut self.pick_filter,
                        &mut self.prefs.max_zoom_percent,
                        &mut self.prefs.wheel_paging,
                        &mut self.remote,
                        &mut actions,
                    );
                    let wheel_now = self.prefs.wheel_paging;
                    // THE WHEEL CHOICE REACHES THE OPEN DOCUMENTS AT ONCE —
                    // O30, and it is the one preference that must not wait for a
                    // Settings apply.
                    //
                    // `OpenDoc::prefs` is a SNAPSHOT, adopted when the Settings
                    // window is applied, and its contract is about values baked
                    // into cached rasters — `render_quality` is the reason it
                    // exists. `wheel_paging` bakes into nothing; it is a live
                    // preference about an input gesture, and the operator who
                    // just pressed the toggle expects the very NEXT notch to obey.
                    // Left to the snapshot, the control would look correct, write
                    // the file correctly, and change nothing on screen until the
                    // Settings window was opened and applied — which is exactly
                    // the shape of a silently-inert control this project has
                    // shipped before.
                    if self.prefs.wheel_paging != wheel_before {
                        let adopt = |status: &mut crate::app::state::Status| {
                            if let crate::app::state::Status::Open(doc) = status {
                                doc.prefs.wheel_paging = wheel_now;
                            }
                        };
                        adopt(&mut self.status);
                        for parked in &mut self.parked {
                            adopt(parked);
                        }
                    }
                    if (self.prefs.max_zoom_percent - max_zoom_before).abs() > f32::EPSILON
                        || self.prefs.wheel_paging != wheel_before
                    {
                        // The preferences file is written whole, and the error is
                        // traced rather than shown: losing a maximum-zoom choice
                        // across a restart is an inconvenience, where a modal about
                        // a preferences file raised at the moment he picked from a
                        // menu would be worse than what it reports.
                        if let Err(err) = self.prefs.save() {
                            crate::diag::trace(|| {
                                format!(
                                    // ui-text-exempt: diagnostic trace, never displayed.
                                    "prefs-save-failed after=max-zoom err={err}"
                                )
                            });
                        }
                    }
                    if self.pick_filter != filter_before {
                        // Immediately, not debounced: a filter can only change
                        // on a discrete click, so one change is already one
                        // operator decision. `pickstore`'s header carries the
                        // contrast with the dock layout, which needs a delay
                        // because a splitter drag reports one per frame.
                        //
                        // The error is traced and not shown. Losing a filter
                        // across a restart is an inconvenience; a modal about a
                        // preferences file, raised at the moment the operator
                        // ticked a checkbox, would be worse than what it
                        // reports.
                        if let Err(err) = crate::app::pickstore::save(self.pick_filter) {
                            crate::diag::trace(|| {
                                format!(
                                    // ui-text-exempt: diagnostic trace, never displayed.
                                    "pick-filter-save-failed kind={}",
                                    err.kind()
                                )
                            });
                        }
                    }
                });
        }

        crate::diag::frame_phase("status");
        // Step 1c — the docks, between the ribbon and the canvas.
        //
        // Order is load-bearing twice over. The ribbon is a full-width bar
        // and must be added *before* any side panel, or it would start at
        // the dock's edge instead of spanning the window. The canvas must
        // be added *after* both, because a `CentralPanel` takes whatever is
        // left and there must be something left for it to take.
        if chrome && !phone {
            self.docks(ui, &mut actions);
            crate::diag::frame_phase("docks");
        } else if chrome {
            self.phone_panels(ui, &mut actions);
        }

        // Step 1c² — the debounced workspace write, dock drawn or not. Moved
        // out of `Self::docks` when read mode landed; [`window`] §3 has why the
        // debounce belongs to the frame and what quitting from read mode would
        // otherwise lose.
        if let Some(after) = self.layout.tick(std::time::Instant::now()) {
            ctx.request_repaint_after(after);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            // Declare the panel's own rect before drawing into it. This is
            // the outermost named region the application owns, and it is the
            // one a screenshot oracle uses to tell "the control is drawn but
            // clipped out of its pane" from "the control is not drawn" —
            // `PROJECT_PLAN.md` §4.2 prerequisite 2 records two cases where a
            // traced rect was correct and the control was still clipped.
            crate::diag::ui_rect(REGION_CENTRAL_PANEL, ui.max_rect());
            self.central(ui, &mut actions);
        });

        crate::diag::frame_phase("canvas");
        // Step 2a² — the FIND OVERLAY, over the page.
        //
        // After the canvas, and the order IS the placement. The box is an
        // `egui::Area` positioned from the CANVAS VIEWPORT's rect, which
        // `canvas::show` records through `zoom::remember_frame` as the last
        // thing it does — so drawing it before the canvas would position this
        // frame's box from last frame's layout, visible as a one-frame lag
        // every time a dock splitter is dragged.
        //
        // Before the dialogs, because a modal takes the frame and must be over
        // everything, this included.
        //
        // It draws nothing when the bar is closed and nothing when no document
        // is open, so on the overwhelming majority of frames this line costs
        // one boolean. Two disjoint field borrows through `self`, as at the
        // canvas call site: `&mut self.find` and `&self.status`.
        self.show_find_bar(ui, &mut actions);

        // Step 2a³ — drain any `Action::Command` raised by a surface that is
        // not the ribbon, and route it through the one dispatch choke point.
        //
        // Here, and not in the apply phase, and the position is the design.
        //
        // The Find bar's OCR offer is the first control outside the ribbon that
        // means an existing *command* rather than a document change. Wiring it
        // straight to `DialogsState::open_ocr` would have been one line and
        // would have put `file.ocr`'s guards in two places — the failure this
        // module's "one choke point for dispatch" invariant exists to prevent.
        //
        // It has to run **now** rather than at step 3 for two reasons, both
        // hard rather than stylistic: `dispatch_command` needs an
        // `&egui::Context` and the apply phase is deliberately given none, and
        // a dialog opened by the dispatch must be drawn by `DialogsState::show`
        // three lines below — on this frame, not the next one.
        //
        // A command a dialog or a floating panel raises is drained again after
        // they draw, below; what it opens draws on the next frame.
        self.drain_commands(&ctx, &mut actions);

        crate::diag::frame_phase("find");
        // Step 2b — modal dialogs, LAST among the surfaces.
        //
        // After the canvas and the docks, because egui draws in call order
        // and a dialog shown before them would be painted under the very
        // content it is modal over. It takes `&self.status` so it can close
        // itself when the document does — a print dialog outliving its
        // document would offer to print pages that are gone.
        // The keymap and the registry are threaded in for ONE window: the
        // keyboard reference derives every row from them rather than holding a
        // list. That is `DEFECTS.md` D5 made unrepresentable — see
        // `dialogs::shortcuts` — and it is why this call takes two arguments
        // that no other dialog reads.
        // The password prompt is driven by the document's STATE, not by an
        // event, and that is what makes it robust.
        //
        // `Status::NeedsPassword` is a state a document sits in until it is
        // resolved, so asking here — every frame, idempotently on the path —
        // means the prompt appears whether the document arrived from the Open
        // dialog, from a command-line argument, from a recent-files entry or
        // from a tab the operator switched back to. An event-driven prompt
        // would have to be raised at each of those sites and would be missing
        // from whichever one was added last.
        //
        // `ask_for_password` returns immediately when it is already asking for
        // this path, so calling it unconditionally costs one comparison.
        if let Status::NeedsPassword { path, .. } = &self.status {
            let path = path.clone();
            self.dialogs.ask_for_password(&path);
        }
        let keymap = self.shell.as_ref().and_then(|s| s.keymap.as_ref());
        // Read out BEFORE `self.dialogs` is borrowed, which is the whole
        // reason it is a local rather than a field access in the literal below:
        // `panels` and `dialogs` are sibling fields, and taking one mutably
        // while the other is mutably borrowed is what the borrow checker exists
        // to stop. It is a small owned value, so the copy costs nothing and the
        // appearance that travels is this frame's.
        let redact_appearance = self.panels.redact_mut().appearance.to_core();
        self.dialogs.show(crate::dialogs::Frame {
            ctx: &ctx,
            status: &self.status,
            actions: &mut actions,
            window: self.window,
            keymap,
            registry: &self.commands,
            // O166 put this here; O173 and O196 have since added four more
            // writers. The count, and why a prose count of a mutable
            // reference's callers decays silently, are on `dialogs::Frame`'s
            // own field -- this comment deliberately does not repeat the
            // number, because repeating it is how the last one went stale.
            prefs: &mut self.prefs,
            // One look for all four marking routes — see the field.
            redact_appearance,
        });
        crate::diag::frame_phase("dialogs");

        // **Step 4a — the FLOATING PANELS' own windows.**
        //
        // The dock's second per-frame call, and it is here rather than
        // inside `Self::docks` for the reason `egui_shell::dock::floatwin`'s
        // header states: opening a child viewport runs a complete nested
        // pass for another window, and doing that from inside a
        // half-composed side panel would make the rest of this frame's
        // layout depend on what a different window did. The dialogs are
        // hosted from this same point, for this same reason.
        //
        // After the dialogs, deliberately. A modal dialog takes the
        // frame; a panel window is a peer surface the operator can work in
        // while a dialog is up. Drawing the panels first would put them
        // above a modal in the composition order for no benefit and one
        // real cost — a dialog raised *from* a panel window would be behind
        // the window that raised it.
        //
        self.floating_panels(&ctx, &mut actions);
        crate::diag::frame_phase("floating");
        self.drain_commands(&ctx, &mut actions);
        crate::diag::frame_phase("commands");
        if let Status::Open(doc) = &self.status {
            crate::panels::align::show_handles(&ctx, doc, self.panels.align, &mut actions);
            crate::panels::properties::layer::window(&ctx, doc, &mut actions);
        }

        // The unsaved-edits answer, drained IMMEDIATELY after the dialogs
        // draw and before anything else in this frame reads the document.
        //
        // Here rather than in `dispatch` for the reason the calibration round
        // trip below is: it is not a command. It is a frame-level observation
        // that a window the operator was looking at has been answered — and
        // the act it authorises (close, open, replace) belongs to the
        // application rather than to a dialog, which is why the window parks an
        // answer instead of calling `close_document` itself.
        //
        // Before the calibration edges, not after, and the ordering is real:
        // both of those manipulate a window that describes the open document,
        // and this line may have just replaced it.
        self.resume_after_unsaved();

        // The signature warning's answer, drained on the same line of
        // reasoning and immediately after — a frame-level observation that a
        // window has been answered, whose act (a write, possibly over the
        // operator's own file) belongs to the application rather than to a
        // dialog.
        //
        // AFTER the unsaved drain, and `resume_after_signature`'s own header
        // carries why: that drain may close or replace the open document, and
        // a save resumed before it could then write a document the operator
        // was never asked about. The two questions cannot currently be live at
        // once; the order is fixed in the direction that stays correct if that
        // ever changes.
        self.resume_after_signature();

        // O122's answer, drained on the same line of reasoning as its two
        // neighbours and immediately after them — a frame-level observation
        // that a window has been answered, whose acts (a write, a process
        // launch and a close) belong to the application rather than to a
        // dialog.
        //
        // LAST of the three, and the order is real rather than incidental.
        // This drain can **close the document**, and both of the drains above
        // read it: running it first would let a signature warning resume over a
        // document that had already been handed to Acrobat and closed. The
        // three questions cannot currently be live at once; the order is fixed
        // in the direction that stays correct if that ever changes.
        self.resume_after_open_in_acrobat();

        // **THE WINDOW'S ✕, AND THE QUIT CYCLE** —
        // `OPERATOR_REQUESTS.md` O102. Read here, after both drains, because
        // an answer given this frame may have cleaned or closed the very
        // document the cycle would otherwise ask about next — and asking twice
        // about a document the operator has just dealt with is the one thing
        // this cycle must not do.
        self.step_quit_cycle(&ctx);

        // The calibration round trip: dialog -> canvas gesture -> dialog.
        //
        // Two edges, read once per frame, in this order.
        //
        // FIRST, "the operator pressed *Measure it on the drawing*": close the
        // window so it is not over the page they are about to click, and arm
        // the two-point pick. Read-and-clear, so a request cannot re-arm on
        // every subsequent frame.
        //
        // SECOND, "the pick just completed": put the window back with the
        // measured length in it, and disarm, so the next click is an ordinary
        // one rather than the start of another reference line.
        //
        // Here rather than in `dispatch` because neither edge is a command —
        // one is a button inside a dialog and the other is the canvas noticing
        // its own state machine finished. Both are frame-level observations,
        // which is what this function is for.
        // **The placement round trip** — `OPERATOR_REQUESTS.md` O66, and
        // it is THREE edges where the scale round trip below has two. The third
        // is the difference that matters: a placement can be abandoned, and the
        // window has to come back when it is.
        //
        // Edge 3 is an explicit no-op arm rather than an absent one, because
        // the sentence it carries is the whole design: **nothing happens on a
        // cancel, because the dialog un-hides itself.** Being hidden is derived
        // from the pending record, so clearing that record IS the un-hide.
        {
            let page = match &self.status {
                crate::app::state::Status::Open(doc) => doc.view.page_index,
                _ => 0,
            };
            if let Some((kind, page)) = self.dialogs.take_place_request(page) {
                crate::canvas::placing::arm(&ctx, kind, page);
            }
            if let Some((kind, rect)) = crate::canvas::placing::take_result(&ctx) {
                self.dialogs.deliver_placement(kind, rect, page);
            }
            if let Some(kind) = crate::canvas::placing::take_cancelled(&ctx) {
                // Nothing for a window that un-hides itself. The Add-link round
                // trip has no window until the box is drawn, so its wait ends.
                if kind == crate::canvas::placing::PlaceKind::Link {
                    self.dialogs.link.cancelled();
                }
            }
            // …and the invariant that closes every route nobody enumerated:
            // a placement pending for a window that has gone. Closing the
            // document drops the dialog, and without this the canvas would wait
            // in a placement tool for a window that no longer exists. One
            // `Option` read per frame.
            if crate::canvas::placing::pending(&ctx)
                .is_some_and(|p| !self.dialogs.has_requester(p.kind))
            {
                crate::canvas::placing::cancel(&ctx);
            }
        }
        //
        if self.dialogs.take_scale_calibrate_request() {
            crate::canvas::tool::select(
                &ctx,
                crate::canvas::tool::CanvasTool::Measure(
                    crate::canvas::measure::MeasureKind::Scale,
                ),
            );
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "scale-calibrate armed=true".to_owned()
            });
        }
        if let Some((measured, page)) = crate::canvas::measure::take_completed_scale_line(&ctx) {
            // Delivery FIRST, and the fallback only if there is nowhere to
            // deliver to. The ordinary case is a window that is merely hidden,
            // still holding everything the operator entered before they went
            // to point at the page.
            //
            // It also fixes a bug nobody reported, by construction. The
            // fallback resolves the group from `active_group` — the *canvas's*
            // authoring group — and that was the only path. Since O193 gave the
            // window its own group picker the two can differ, so an operator
            // who aimed the window at the detail group and then measured a line
            // would have recalibrated whatever the canvas was drawing into.
            // Delivering into the window uses the window's group, which is the
            // one with the operator's name on it.
            if !self
                .dialogs
                .deliver_scale_length(&self.status, measured, page)
            {
                // No window: the pick completed with nowhere to land. Rebuild
                // one rather than discard the measurement. `active_group`
                // answers `None` only when no measure state exists, which
                // cannot happen on the frame a pick completes — handled rather
                // than unwrapped because an `expect` here would turn an
                // impossible ordering into a crash in the one gesture whose
                // whole output is a number the operator is trusting.
                if let Some(group) = crate::canvas::measure::active_group(&ctx) {
                    self.dialogs
                        .open_scale_calibrated(&self.status, group, measured, page);
                }
            }
            // And this is the un-hide: disarming the tool is the whole of it.
            crate::canvas::tool::select(&ctx, crate::canvas::tool::CanvasTool::Select);
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "scale-calibrate measured_pt={measured:.3}"
                )
            });
        }

        crate::diag::frame_phase("placing");
        // Step 2b(ii) — the Settings window.
        //
        // Drawn beside the other dialogs but held separately, because its draft
        // has to be readable at the TOP of the frame where the theme is
        // installed. See `crate::dialogs::settings`' header.
        self.settings_window(&ctx);

        // Step 2b½ — **the drop nobody claimed**, which is every drop that
        // is not a document landing on the thumbnails.
        //
        // Last among the surfaces on purpose: a claim is a statement that some
        // surface knows what this file means *there*, and it can only be made
        // once that surface has laid itself out. The fallback is
        // unconditional, so a surface that forgets to claim costs a feature
        // and never a file.
        if let Some(landing) = crate::app::filedrag::unclaimed(&ctx) {
            crate::app::dropped::land(self, &ctx, &landing, &mut actions);
        }

        // Step 2c — give every pending zoom an anchor, in ONE place.
        //
        // `ZoomIn`, `ZoomOut` and `ZoomTo` are raised from five call sites —
        // `view.zoom_actual` in the dispatcher, the keyboard, and three
        // status-bar controls. Anchoring them where they are raised would
        // mean the same rule spelled six times, and a seventh surface added
        // later would silently zoom to the top-left corner: the exact defect
        // this closes, which is why it is one statement here rather than six
        // there.
        //
        // The rule it applies lives in `canvas::zoom::anchor_point` and
        // nowhere else: **a zoom holds one page point still, and that point
        // is where the operator is looking** — the pointer when it is over
        // the canvas, the viewport's centre when it is not.
        //
        // It skips an action whose anchor is already armed, so the framing
        // verbs (fit, zoom-to-selection, region zoom) and the Ctrl+wheel keep
        // the anchors they set deliberately.
        if let Status::Open(doc) = &mut self.status {
            crate::canvas::zoom::arm_for_actions(&ctx, doc, &actions);
        }

        // Step 2d — **a text draft the operator has navigated away from is
        // written, not dropped**, and the rule is derived rather than spelled
        // at each exit. `OPERATOR_REQUESTS.md` O222 and O223.
        //
        // > *"when I add or edit text then click to another navigation tool my
        // > changes don't show. If I click elsewhere on the page it works and
        // > shows me my changes."*
        //
        // A draft lives in `egui::Memory` and is painted by `canvas::painting`
        // only while the caret tool is armed, so arming any other tool makes it
        // invisible while leaving it uncommitted — the operator's text is
        // neither on the page nor on screen, and only a later click on the
        // canvas resurrects it. Settling here is what makes the ribbon press
        // mean what it looks like it means.
        //
        // ## Why it is one statement here and not one per exit
        //
        // Step 2c's argument exactly, and it has already been paid once: the
        // tool changes from the Navigate row, from `tool::disarm_any`, from
        // `tool::retire_forbidden` on a mode change, from `tool::arm_text_edit`
        // re-pressing the ribbon button, and from every manifest chord bound to
        // any of those. A rule spelled at each of those sites is a rule the next
        // one added does not carry, and the failure is silent — the draft simply
        // stops existing. The condition — *a draft exists and the armed tool is
        // not its caret* — is a property of the state, so it is read from the
        // state.
        //
        // `selected` and not `resolve`: a SPACE-held hand is composed over the
        // operator's tool for as long as the bar is down and is not something
        // they chose, so reading the composed answer would settle the draft of
        // anyone who typed a space.
        //
        // Guarded on an open document because the commit it raises is applied
        // against one. With none, the draft stays in memory exactly as it did.
        if matches!(self.status, Status::Open(_))
            && let Some(draft) = crate::canvas::textedit::read(&ctx)
            && !crate::canvas::textedit::owned_by(&draft, crate::canvas::tool::selected(&ctx))
        {
            crate::canvas::textedit::settle(&ctx, &mut actions);
        }
        if let Status::Open(doc) = &mut self.status {
            crate::canvas::snapshot::settle(&ctx, doc);
        }
        crate::canvas::inkpick::settle(&ctx);

        crate::diag::frame_phase("late");
        // Step 3 — apply, after the frame is drawn.
        let pixels_per_point = ctx.pixels_per_point();
        self.apply_actions(actions, pixels_per_point);
        self.properties_forward(&ctx);
        self.remote_settle(&ctx);
        self.siblings_picker(&ctx);
        // After the actions, so the in-font draft is laid out for the text
        // this frame's keystrokes produced.
        if let Status::Open(doc) = &self.status {
            crate::canvas::textedit::shaped::refresh(&ctx, doc);
        }

        crate::diag::frame_phase("apply");
        // Step 4 — decide whether the picture on screen still matches the
        // state that was just updated, and start a render if not.
        self.settle_and_rasterize(&ctx, pixels_per_point);

        // LAST — close the frame's region census.
        //
        // Every `diag::ui_rect` call for this frame has happened by now, so
        // this is the first moment at which "which regions were NOT drawn this
        // frame?" has an answer. It emits `ui-rect-gone` for each, and
        // `crate::diag::end_ui_frame` carries the argument for why a trace
        // that only reports appearances is not merely incomplete but
        // actively misleading.
        //
        // After `settle_and_rasterize` rather than before it, because that
        // call can still declare regions — and a census closed one line early
        // would retire whatever it was about to draw, every frame, forever.
        crate::diag::frame_phase("settle");
        crate::diag::end_ui_frame();
    }
}
