//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

pub mod ocrmanage;

/// Tools ▸ Batch ▸ Bates number files…: its window.
pub mod bates_batch;

/// Tools ▸ Batch ▸ Batch print…: its file picker.
pub mod batch_print;

/// Markup ▸ Media clip: a video or audio clip played from a page region.
pub mod screenannot;

/// Markup ▸ Attach sound: a recording stored in the PDF behind an icon.
pub mod soundannot;

/// Every word Pages ▸ Split… shows, its preview and its receipt.
pub mod split_pages;

/// **The words of the Import-text window** — the return journey's chooser.
/// Its header carries the one way it departs from `export_text`'s shape:
/// exporting names LOSSES and importing names INVENTIONS, so this window is a
/// chooser rather than a warning.
pub mod import_text;

pub mod export_form;

/// The sized-New dialog's copy — the size list, the orientation pair, the
/// custom fields and the one refusal. Consumed by
/// `pdfcer_gui_pagedialogs::dialogs::new_document`.
pub mod new_document;
