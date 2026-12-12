//! The system's open, save and folder pickers: the one type every caller uses.
//!
//! On the desktop this is `rfd::FileDialog`, re-exported unchanged. On Android
//! it is a builder with the same methods, answered by the [`Picker`] the entry
//! point installs (`crates/pdfcer-android`, which calls Android's document
//! picker through the activity).
//!
//! **Android's picker cannot block.** The app's native thread must keep
//! answering activity lifecycle events while the picker is up, or the activity
//! deadlocks on its own pause. So a pick named with [`keyed::ask_as`] starts
//! the picker on a thread of its own and returns `None` at once; the answer is
//! taken on a later frame (see [`keyed`]). An unnamed multi-file pick on a PDF
//! filter opens what is chosen, through [`take_picked`], exactly like a drop;
//! a document another app opens in pdfcer arrives the same way, through
//! [`deliver`]. A folder pick answers with a local copy of the folder, whose
//! new and changed files are copied back (see `mirror`). [`waiting::show`]
//! draws the row with Cancel while a pick is outstanding.
//!
//! **A save is written first and placed afterwards.** `save_file` answers at
//! once with a path in the app's own storage, named as suggested, and the
//! caller writes there as it would anywhere. A thread waits for the file to
//! appear and stop growing, then hands it to Android's create-document picker,
//! which copies it wherever the operator chooses. Cancelling that picker
//! leaves the file only in the app's storage.

pub mod keyed;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod mirror;
pub mod text;
pub mod waiting;

#[cfg(not(target_os = "android"))]
pub use rfd::FileDialog;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{
    FileDialog, Picker, cancel, deliver, install, print_later, take_picked, take_print_failure,
};

/// Abandons the outstanding pick. The desktop's pickers block, so none is.
#[cfg(not(target_os = "android"))]
pub fn cancel() {
    keyed::cancel();
}
