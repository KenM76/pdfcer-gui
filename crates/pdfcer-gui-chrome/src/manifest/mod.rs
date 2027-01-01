//! # `manifest` — pdfcer's ribbon, as an `egui_shell::Shell` value
//!
//! [`built_in`] returns the complete shell: the tabs, the modes, the
//! quick-access toolbar, the trailing region, the left rail, the keymap and
//! the context menus. It is the lowest layer of `egui_shell::manifest::merge`.
//! What only the application can name arrives in [`Parts`]. [`keys`] rebuilds
//! the keymap from the operator's own lines.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-chrome/manifest/mod.md`.

use egui_shell::manifest::{Item, Mode, Shell};
use egui_shell::menu::Menus;
use pdfcer_gui_base::text::ribbon;
use pdfcer_gui_prefs::prefs::PasteChords;

use crate::railmanifest as rail;
use crate::ribbonladder as ladder;
use crate::ribbontabs::{
    ACROBAT_AVAILABLE, FONT_COLOUR, FONT_FACE, FONT_SIZE, LINE_SPACING, MARKUP_DASH,
    MARKUP_ENDINGS, MARKUP_FILL, MARKUP_OPACITY, MARKUP_STROKE, MARKUP_WIDTH, RECENT_FILES,
    clipboard, edit, file, format, forms, markup, measure, pages, security, tools, view,
};

pub mod keys;

/// What the application supplies to [`built_in`].
pub struct Parts {
    /// Every context menu. `Shell::validate` does not walk these, so the
    /// application checks that each command they name is registered.
    pub menus: Menus,
    /// The command that shows or hides a scan's hidden text layer. The blend
    /// slider beside its button is drawn only while this command is selected.
    pub ocr_layer_command: &'static str,
}

/// Bind Ctrl+V and Ctrl+Shift+V to paste and duplicate in the operator's `order`.
pub fn apply_paste_chords(shell: &mut Shell, order: PasteChords) {
    let Some(keymap) = shell.keymap.as_mut() else {
        return;
    };
    // ui-text-exempt: keymap chord spellings, never displayed.
    for chord in ["Ctrl+V", "Ctrl+Shift+V"] {
        keymap.0.remove(chord);
    }
    keymap
        .0
        .insert(order.new_field_chord().to_owned(), "edit.paste".to_owned());
    keymap.0.insert(
        order.duplicate_chord().to_owned(),
        "edit.paste_duplicate".to_owned(),
    );
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "paste-chords order={order:?} new={} duplicate={}",
            order.new_field_chord(),
            order.duplicate_chord()
        )
    });
}

/// The complete shell, with the collapse ladder applied over the finished tabs.
#[must_use]
pub fn built_in(parts: Parts) -> Shell {
    let shell = with_chrome(with_modes(Shell::new()), parts.ocr_layer_command);
    let mut shell =
        navigation_and_stacking_chords(clipboard_and_tool_chords(document_chords(shell)));
    shell.menus = Some(parts.menus);
    ladder::apply(&mut shell);
    shell
}

/// The three modes, ordered by capability: each shows every tab the one before
/// it shows. The contextual Format tab is in no mode's list and in all three.
fn with_modes(shell: Shell) -> Shell {
    shell
        .with_mode(
            Mode::new(
                "read",
                ribbon::mode_read(),
                ["file", "clipboard", "view", "security"],
            )
            .with_bottom_bar([
                "view.panel_pages",
                "edit.find",
                "markup.comments",
                "file.sign",
            ]),
        )
        .with_mode(Mode::new(
            "review",
            ribbon::mode_review(),
            [
                "file",
                "clipboard",
                "view",
                "pages",
                "markup",
                "measure",
                "security",
            ],
        ))
        .with_mode(Mode::new(
            "edit",
            ribbon::mode_edit(),
            [
                "file",
                "clipboard",
                "view",
                "pages",
                "edit",
                "markup",
                "forms",
                "measure",
                "security",
                "tools",
            ],
        ))
}

/// The tabs, the quick-access toolbar, the trailing region and the left rail.
fn with_chrome(shell: Shell, ocr_layer_command: &str) -> Shell {
    shell
        .with_tab(file::tab())
        .with_tab(clipboard::tab())
        .with_tab(view::tab(ocr_layer_command))
        .with_tab(pages::tab())
        .with_tab(edit::tab())
        .with_tab(markup::tab())
        .with_tab(forms::tab())
        .with_tab(measure::tab())
        .with_tab(security::tab())
        .with_tab(tools::tab())
        .with_contextual_tab(format::tab())
        .with_qat(["file.open", "file.save", "edit.undo", "edit.redo"])
        // A condition rather than a registration: the path to Acrobat is a setting,
        // so setting one must make the button appear without a restart.
        .with_trailing([Item::command("file.open_in_acrobat").shown_when(ACROBAT_AVAILABLE)])
        .with_rail(rail::groups())
}

// The keymap is the only place a chord is bound to a command, whatever surface
// the command's control is on. Chords stay opaque strings so a manifest can be
// read without egui. Delete, Backspace and the arrows are absent because which
// surface they belong to depends on focus, which a global binding cannot
// express; Page Up, Page Down, Home, End and the zoom keys are viewer
// navigation, bound in the application's keyboard layer.

/// File, select, align and undo chords.
fn document_chords(shell: Shell) -> Shell {
    shell
        .with_binding("Ctrl+N", "file.new")
        // Ctrl+Alt is AltGr on some layouts; the command is also in the File tab.
        .with_binding("Ctrl+Alt+N", "file.new_from_template")
        .with_binding("Ctrl+O", "file.open")
        .with_binding("Ctrl+P", "file.print")
        // The canvas meaning: a caret or a text selection reads Ctrl+A first.
        .with_binding("Ctrl+A", "edit.select_all")
        .with_binding("Ctrl+Shift+A", "edit.align")
        // Laid out like the keypad. egui reads a keypad digit and a top-row
        // digit as one key, so both rows answer.
        .with_binding("Ctrl+Alt+4", "edit.align_left")
        .with_binding("Ctrl+Alt+6", "edit.align_right")
        .with_binding("Ctrl+Alt+8", "edit.align_top")
        .with_binding("Ctrl+Alt+2", "edit.align_bottom")
        .with_binding("Ctrl+Alt+7", "edit.align_centre_x")
        .with_binding("Ctrl+Alt+1", "edit.align_centre_y")
        .with_binding("Ctrl+Alt+5", "edit.align_centre")
        .with_binding("Ctrl+S", "file.save")
        .with_binding("Ctrl+Shift+S", "file.save_copy")
        .with_binding("Ctrl+Z", "edit.undo")
        .with_binding("Ctrl+Y", "edit.redo")
        .with_binding("Ctrl+Shift+Z", "edit.redo")
}

/// Clipboard, duplicate, tool-letter, text and format chords.
fn clipboard_and_tool_chords(shell: Shell) -> Shell {
    shell
        .with_binding("Ctrl+X", "edit.cut")
        // A swept text range reads Ctrl+C first, so text wins over a selected mark.
        .with_binding("Ctrl+C", "edit.copy")
        .with_binding("Ctrl+V", "edit.paste")
        .with_binding("Ctrl+Shift+V", "edit.paste_duplicate")
        .with_binding("Ctrl+D", "edit.duplicate")
        // Bare letters are safe because the canvas and the keymap both stand aside
        // while a text field has the keyboard.
        .with_binding("V", "view.tool_select")
        .with_binding("A", "view.tool_node")
        .with_binding("T", "view.tool_text")
        .with_binding("H", "view.tool_hand")
        .with_binding("Ctrl+E", "edit.text")
        .with_binding("Ctrl+Shift+E", "edit.add_text")
        .with_binding("Ctrl+B", "format.bold")
        .with_binding("Ctrl+I", "format.italic")
        .with_binding("Ctrl+U", "format.underline")
}

/// Document cycling, page, stacking, window and mode chords.
fn navigation_and_stacking_chords(shell: Shell) -> Shell {
    shell
        // egui's focus walker ignores Tab with these modifiers. A bare Tab would
        // move focus and fire the command.
        .with_binding("Ctrl+Tab", "view.next_document")
        .with_binding("Ctrl+Shift+Tab", "view.previous_document")
        .with_binding("Ctrl+W", "file.close")
        .with_binding("Ctrl+Shift+C", "file.copy_page_text")
        .with_binding("Ctrl+F", "edit.find")
        .with_binding("Ctrl+0", "view.zoom_actual")
        .with_binding("[", "pages.rotate_left")
        .with_binding("]", "pages.rotate_right")
        .with_binding("Alt+Up", "pages.move_up")
        .with_binding("Alt+Down", "pages.move_down")
        // Shift makes the step go all the way: one place without it, the whole stack with.
        .with_binding("Ctrl+Shift+]", "markup.bring_to_front")
        .with_binding("Ctrl+]", "markup.bring_forward")
        .with_binding("Ctrl+[", "markup.send_backward")
        .with_binding("Ctrl+Shift+[", "markup.send_to_back")
        .with_binding("Ctrl+G", "markup.group")
        .with_binding("Ctrl+Shift+G", "markup.ungroup")
        .with_binding("Ctrl+H", "view.read_mode")
        .with_binding("F11", "view.fullscreen")
        .with_binding("Ctrl+1", "mode.read")
        .with_binding("Ctrl+2", "mode.review")
        .with_binding("Ctrl+3", "mode.edit")
}

/// Registered commands whose only ribbon control is an [`Item::Custom`], each
/// with the item that draws it and why a button cannot.
///
/// A command is listed here because it needs an operand a button cannot ask
/// for. The application's tests hold every entry to the registry and the tabs.
pub const CUSTOM_BACKED: &[(&str, &str, &str)] = &[
    (
        "file.recent",
        RECENT_FILES,
        "The Recent menu in File ▸ File. The command opens a document from the recent list, \
         and WHICH document is a ten-way choice a button cannot express — so the ribbon \
         control is a menu the application draws, which parks the chosen \
         path and returns this command's token. Same shape as `file.open`, whose operand comes \
         from a file dialog: the picker asks, the command acts.",
    ),
    (
        "format.font",
        FONT_FACE,
        "The face chooser in Format ▸ Font. WHICH of the fonts this page carries is a choice \
         with as many answers as the page has fonts, which a button cannot ask; and the list is \
         built from the document's own inventory rather than from a list of typefaces, because \
         `set_font` SELECTS an existing resource and does not create one.",
    ),
    (
        "format.font_size",
        FONT_SIZE,
        "The size field in Format ▸ Font. A point size is a number the operator types or \
         drags, and a button is a control with one value. It commits on release rather than on \
         change, because each commit is a content-stream rewrite and one undo entry.",
    ),
    (
        "format.font_colour",
        FONT_COLOUR,
        "The colour swatch in Format ▸ Font. A colour is a three-dimensional choice and the \
         control must also SHOW the current one, neither of which a button does — and for a \
         run painted in CMYK or a spot colour the swatch is replaced by a sentence, which is a \
         second thing a button has no way to express.",
    ),
    (
        "format.line_spacing",
        LINE_SPACING,
        "The line-spacing chooser in Format ▸ Font. It shows the spacing the paragraph has, \
         offers four multiples of single spacing and takes an exact distance in points, and a \
         button can neither show a value nor ask for one.",
    ),
    (
        "format.colour",
        MARKUP_STROKE,
        "The line-colour swatch in Format ▸ Markup. A colour is a three-dimensional choice and \
         the control must also SHOW the mark's current one, neither of which a button does — and \
         a mark drawn in CMYK or a spot colour gets the default swatch rather than a converted \
         near-match, which is a second thing a button has no way to express.",
    ),
    (
        "format.fill",
        MARKUP_FILL,
        "The fill swatch in Format ▸ Markup. A colour is a three-dimensional choice, and this \
         one has a fourth state a button cannot carry: NO FILL, which is where every mark pdfcer \
         authors starts and the state an operator must be able to get back to. It is drawn only \
         for the subtypes that have an interior.",
    ),
    (
        "format.line_width",
        MARKUP_WIDTH,
        "The line-width field in Format ▸ Markup. A width in points is a number the operator \
         drags or types, and a button is a control with one value. It commits on release rather \
         than on change, because each commit regenerates the appearance and is one undo entry.",
    ),
    (
        "format.opacity",
        MARKUP_OPACITY,
        "The opacity field in Format ▸ Markup. A percentage is a number the operator drags, and \
         a button is a control with one value. Same release-not-change commit rule as the width \
         field beside it, and for the same reason.",
    ),
    (
        "format.line_style",
        MARKUP_DASH,
        "The line-style chooser in Format ▸ Markup. Solid or one of three dashes is a four-way \
         choice and the control must also show the current answer — and it has a FIFTH thing to \
         say that no button and no four-position toggle can: the mark carries a dash the file \
         states and this shell does not offer, which the engine now preserves through a restyle \
         rather than solidifying. It is drawn only for the subtypes with a border.",
    ),
    (
        "format.arrowheads",
        MARKUP_ENDINGS,
        "The arrowhead chooser in Format ▸ Markup. WHICH ends carry a head is a four-way choice \
         and the control must also show the current answer, neither of which a button does. It \
         is drawn for `/Line` alone, because nothing else has ends to put one on.",
    ),
];
