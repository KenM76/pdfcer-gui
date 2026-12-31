//! The clipboard checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod clipboard_mode;
pub mod copy_as_vector;
pub mod copy_as_vector_scripted;
/// A selection copied in one window pastes as objects in another.
pub mod cross_window_paste;
pub mod object_clipboard;
/// A picture another program copied pastes at the pointer; the newer copy wins.
pub mod os_image_paste;
/// Ctrl+V pastes another program's picture when the clipboard holds no text.
pub mod paste_chord;
pub mod read_image_copy;
pub mod region_commands;
/// The Region tool's right-click menu offers every region verb.
pub mod region_menu;
/// A snapshot box's outline marches and the page inside it holds still.
pub mod snapshot_ants;
/// A snapshot box stays on its page area through a zoom.
pub mod snapshot_box;
/// Copy with a snapshot box laid puts the box on the clipboard, cut to it.
pub mod snapshot_copy;
/// The snapshot resolution typed in Settings survives a restart.
pub mod snapshot_dpi;
/// A snapshot box moves, resizes and clears with its tool.
pub mod snapshot_grips;
/// A snapshot copy pastes back into pdfcer as a drawing, not a picture.
pub mod snapshot_paste;
pub mod snapshot_picture;
pub mod snapshot_save;
pub mod snapshot_two_copies;
pub mod vector_paste_cut;
