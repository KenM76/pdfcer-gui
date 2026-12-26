//! The words for **Pages ▸ Split…** — the window, its preview and its receipt.

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Split Document"
}

/// The sentence at the top of the window.
#[must_use]
pub const fn intro() -> &'static str {
    "Writes this document as several new PDFs, divided where you choose. This \
     document is not changed."
}

/// The heading over the three rules.
#[must_use]
pub const fn rule_heading() -> &'static str {
    "Start a new file"
}

/// The output folder box's label.
#[must_use]
pub const fn folder_label() -> &'static str {
    "Folder"
}

/// The native folder picker's title.
#[must_use]
pub const fn folder_dialog_title() -> &'static str {
    "Choose the folder for the split files"
}

/// The preview when the window's document is no longer the one on screen.
#[must_use]
pub fn other_document(name: &str) -> String {
    format!("This window splits {name}. Switch back to it to split it.")
}

/// The receipt once every file is written.
#[must_use]
pub fn wrote(files: usize, folder: &str) -> String {
    if files == 1 {
        format!("Wrote 1 file to {folder}.")
    } else {
        format!("Wrote {files} files to {folder}.")
    }
}

/// The receipt's second sentence when the page labels were left out.
#[must_use]
pub const fn labels_dropped() -> &'static str {
    "The page labels were left out, so each file numbers its pages from 1."
}

/// The receipt when a file could not be made or written. `written` files
/// before it are on disk.
#[must_use]
pub fn failed(written: usize, detail: &str) -> String {
    match written {
        0 => format!("Nothing was split. {detail}"),
        1 => format!("The split stopped after 1 file. {detail}"),
        n => format!("The split stopped after {n} files. {detail}"),
    }
}
