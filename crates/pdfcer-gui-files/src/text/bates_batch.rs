//! # `text::bates_batch` — the words for **Bates numbering across files**
//!
//! Tools ▸ Batch ▸ Bates numbering…: its file list, its naming and folder
//! choices, the refusals its preflight reports per file, and the outcome of a
//! run. Design: `docs/modules/pdfcer-gui-pagedialogs/dialogs/bates_batch.md`.

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Bates numbering across files"
}

/// The title of the file picker that chooses the documents.
#[must_use]
pub const fn pick_title() -> &'static str {
    "Choose the PDFs to Bates number, in any order"
}

/// The title of the folder picker for the copies.
#[must_use]
pub const fn folder_title() -> &'static str {
    "Choose the folder for the numbered copies"
}

/// The standing rule, first line of the window.
#[must_use]
pub const fn intro() -> &'static str {
    "Numbers every page of each file in the order listed, carrying the count \
     from one file to the next. Each file is written as a numbered copy; the \
     originals are not changed."
}

/// A row's page count while the file is still being read.
#[must_use]
pub const fn reading() -> &'static str {
    "reading\u{2026}"
}

/// Move a row up.
#[must_use]
pub const fn up() -> &'static str {
    "Up"
}

/// Move a row down.
#[must_use]
pub const fn down() -> &'static str {
    "Down"
}

/// Take a row out of the batch.
#[must_use]
pub const fn remove() -> &'static str {
    "Remove"
}

/// Add more files to the end of the list.
#[must_use]
pub const fn add() -> &'static str {
    "Add files\u{2026}"
}

/// The empty-list line.
#[must_use]
pub const fn empty() -> &'static str {
    "No files. Add the PDFs to number."
}

/// Folder choice: beside each original.
#[must_use]
pub const fn beside() -> &'static str {
    "In the same folder as each original"
}

/// Label of the naming choice.
#[must_use]
pub const fn naming() -> &'static str {
    "File names"
}

/// Label of the text-before box.
#[must_use]
pub const fn before() -> &'static str {
    "Before the name"
}

/// Label of the text-after box.
#[must_use]
pub const fn after() -> &'static str {
    "After the name"
}

/// The replace-existing choice.
#[must_use]
pub const fn replace_existing() -> &'static str {
    "Replace numbered copies already there"
}

/// The batch's first and last label and the number after it.
#[must_use]
pub fn summary(files: usize, first: &str, last: &str, next: u64) -> String {
    format!("{files} file(s), {first} to {last}. The next number after this batch is {next}.")
}

/// A file the engine would refuse to number, with the engine's reason in the
/// operator's terms.
#[must_use]
pub fn refused(name: &str, why: &str) -> String {
    format!("{name}: {why}")
}

/// The file could not be read as a PDF.
#[must_use]
pub fn unreadable(detail: &str) -> String {
    format!("cannot be read ({detail}). Remove it from the list.")
}

/// The file needs a password to open.
#[must_use]
pub const fn needs_password() -> &'static str {
    "needs a password. Open it, remove its security, save, then add the saved copy."
}

/// The file is signed.
#[must_use]
pub fn signed(signatures: usize) -> String {
    format!(
        "carries {signatures} digital signature(s). Numbering it would add \
         changes after the signing, so it is left to be numbered by itself. \
         Remove it from the list."
    )
}

/// Any other refusal the engine gives before writing.
#[must_use]
pub fn engine_refused(detail: &str) -> String {
    format!("cannot be numbered: {detail}. Remove it from the list.")
}

/// The run button.
#[must_use]
pub const fn run() -> &'static str {
    "Number files"
}

/// The cancel and close button.
#[must_use]
pub const fn close() -> &'static str {
    "Close"
}

/// While the run is writing.
#[must_use]
pub fn running(done: usize, of: usize) -> String {
    format!("Numbering file {} of {of}\u{2026}", (done + 1).min(of))
}

/// A run that stopped before writing because copies already exist.
#[must_use]
pub fn exists(names: &[String]) -> String {
    format!(
        "Nothing was written: {} already exist(s). Tick \u{201c}{}\u{201d} or change the naming.",
        names.join(", "),
        replace_existing()
    )
}

/// A run that failed on one file; nothing was written.
#[must_use]
pub fn failed(name: &str, detail: &str) -> String {
    format!("Nothing was written: {name} failed ({detail}).")
}

/// The outcome of a run.
#[must_use]
pub fn done(files: usize, pages: usize, first: &str, last: &str, next: u64) -> String {
    format!(
        "Wrote {files} numbered cop(ies), {pages} page(s), {first} to {last}. The \
         next number is {next}; Bates numbering starts there next time."
    )
}
