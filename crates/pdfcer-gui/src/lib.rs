//! # pdfcer-gui — native desktop shell (rebuild), library root
//!
//! **This crate is a library with a thin binary in front of it.** The
//! binary (`src/main.rs`) does one thing: read `argv`, call [`run`]. Every
//! module, every type and every test lives here.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/lib.md`.

#![forbid(unsafe_code)]

pub mod app;
// The OS clipboard: the formats other programs read. Not `canvas::clipboard`,
// which carries page objects within pdfcer only.
pub use pdfcer_gui_base::clipboard;
/// The region tool's wording, kept in its feature crate.
pub use pdfcer_gui_redact::text::region as region_text;
// Screen-anchored dialogs: one transaction each, with a start and an end.
pub mod dialogs;
// The system file pickers: rfd on the desktop, the platform's picker on Android.
pub use pdfcer_gui_filedialog as filedialog;
// The system bars' insets, which eframe reports only on iOS.
pub mod insets;
// The documents open last run, reopened on a host that ends the process.
pub mod reopen;
// Text an on-screen keyboard typed that the window system drops (Android).
pub mod softkeys;
// The pdfcer shell definition — the seven-tab ribbon, three modes, QAT and
// keymap, expressed as DATA over `egui-shell`'s manifest types rather than
// as rendering code. See SHELL_FRAMEWORK.md; this module is the sole
// consumer of `text::{ribbon, commands}`.
pub mod shell;
pub mod text;

pub use pdfcer_gui_base::viewer;

// The lower crates' modules, re-exported so `crate::diag::…` and the rest
// resolve here. They live in `pdfcer-gui-base` (or a feature crate beneath it),
// which cannot call back up into this one; the boundary is in the crate graph.
#[cfg(feature = "signing")]
pub use pdfcer_gui_base::sign;
pub use pdfcer_gui_base::{
    acrobat, diag, ocr, ocrwidgets, pagedrag, pagetree, redact, secret, stamps, trust, units,
};
/// The layer panel's wording, from the layers crate.
pub use pdfcer_gui_layers::text::panels::layers as layer_text;
/// The signature wording, from the signing crate.
pub use pdfcer_gui_signdialog::text::signature as signature_text;

use std::path::PathBuf;

/// The window's opening size, in egui points.
///
/// Large enough that a fit-to-page US Letter sheet is legible without any
/// resizing, which is the first thing an operator does after launching.
const INITIAL_WINDOW_SIZE: [f32; 2] = [1100.0, 800.0];

/// The command-line flag naming the one-based page to show; see `main.rs`.
pub const PAGE_ARG: &str = "--page"; // ui-text-exempt: a command-line flag

/// The smallest window the shell will let the operator make.
const MIN_WINDOW_SIZE: [f32; 2] = [640.0, 480.0];

/// Start the application, optionally opening a document.
fn window_icon() -> egui::IconData {
    /// Must match `WINDOW_ICON_SIZE` in `tools/make-icon.py`.
    const SIZE: u32 = 64;
    let rgba = include_bytes!("../assets/window-icon-64.rgba").to_vec();
    debug_assert_eq!(
        rgba.len(),
        (SIZE * SIZE * 4) as usize,
        // ui-text-exempt: a debug assertion message, read from a panic in a
        // developer build. Never rendered.
        "window-icon-64.rgba is not 64x64 RGBA — regenerate it with tools/make-icon.py"
    );
    egui::IconData {
        rgba,
        width: SIZE,
        height: SIZE,
    }
}

pub fn run(initial: Option<PathBuf>, page: Option<usize>) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(text::window_title())
        .with_icon(window_icon())
        .with_inner_size(INITIAL_WINDOW_SIZE)
        .with_min_inner_size(MIN_WINDOW_SIZE);

    // Test-harness placement (`tools/ui-verify`): an explicit position, often
    // off the desktop, without taking focus. Not `with_visible(false)`: a
    // hidden window stops being laid out, so the interactions under test
    // would not happen.
    if let Some(spec) = std::env::var_os("PDFCER_DIAG_VIEWPORT") {
        let nums: Vec<f32> = spec
            .to_string_lossy()
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if let [x, y, w, h] = nums[..] {
            viewport = viewport
                .with_position([x, y])
                .with_inner_size([w, h])
                .with_active(false);
        }
    }

    // Every printer is read on its own thread from launch, so the Print
    // dialog finds its answers waiting rather than asking a dead device.
    pdfcer_gui_print::printspooler::probe::start();

    let native_options = eframe::NativeOptions {
        viewport,
        // The swap's wait for the display is per window, so a frame with a
        // dialog window open waited once for each; `app::pace` waits once.
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: false,
            ..Default::default()
        },
        ..Default::default()
    };
    app::pace::enable();
    launch(native_options, initial, page)
}

/// The stack the thread that calls [`launch`] is sure to have, in bytes.
///
/// Windows gives a program's main thread 1 MiB, and Android gives an activity's
/// native thread a little less than that. Elsewhere it is no smaller than what
/// the engine assumes. Raising it here without raising the real stack lets a
/// deeply nested page overflow it.
pub const UI_THREAD_STACK: usize = if cfg!(windows) {
    1 << 20
} else if cfg!(target_os = "android") {
    960 << 10
} else {
    pdfcer_render::ASSUMED_THREAD_STACK
};

/// Tells the engine how much stack the calling thread has, so that a page
/// drawn on it (a clipboard copy, a snapshot) stops nesting before the stack
/// ends.
pub fn declare_ui_thread_stack() {
    pdfcer_render::declare_thread_stack(UI_THREAD_STACK);
}

/// Starts the application with platform options the caller has built.
///
/// [`run`] is the desktop caller. The Android entry point (`crates/pdfcer-android`)
/// is the other: it supplies the `AndroidApp` handle in
/// `NativeOptions::android_app`, which only exists on that target, so the type
/// never has to be named here.
pub fn launch(
    native_options: eframe::NativeOptions,
    initial: Option<PathBuf>,
    page: Option<usize>,
) -> eframe::Result {
    diag::trace(|| format!("start argv1={initial:?}"));
    declare_ui_thread_stack();

    eframe::run_native(
        "pdfcer",
        native_options,
        Box::new(move |cc| {
            app::configure_context(&cc.egui_ctx);
            let mut app = app::PdfcerApp::new();
            // The window handle, captured once. See `PdfcerApp::window` for
            // what owns what, and why an unowned driver dialog is a state the
            // operator cannot get out of.
            app.window = app::window_handle(cc);
            diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("window-handle present={}", app.window.is_some())
            });
            let hooked = app.window.is_some_and(native_window::pastechord::install);
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            diag::trace(|| format!("paste-hook installed={hooked}"));
            // `app::frame` applies the scale every frame too; setting it here,
            // before frame 1, stops a scaled profile's first frame being laid
            // out at 1.0.
            cc.egui_ctx.set_zoom_factor(app.prefs.ui_scale);
            // Traced even at 1.0: the per-frame hook traces only a change, so
            // this is the evidence the preference was read.
            diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("ui-scale-initial to={:.2}", app.prefs.ui_scale)
            });
            if let Some(path) = initial {
                app.open_path(path);
                if let Some(page) = page {
                    app.show_page(page);
                }
            }
            Ok(Box::new(app))
        }),
    )
}
