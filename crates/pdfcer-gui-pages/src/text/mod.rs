//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// Pages ▸ Stamp ▸ Bates numbering…: its window and its receipt.
/// Consumed by `pdfcer_gui_pages::dialogs::bates`.
pub mod bates;
/// This crate's share of the `bates_batch` wording.
pub mod bates_batch;
/// This crate's share of the `doctabs` wording.
pub mod doctabs;
/// This crate's share of the `dropped` wording.
pub mod dropped;
/// Every word Pages ▸ Extract… shows, and its receipt.
pub mod extract_pages;
/// This crate's share of the `files` wording.
pub mod files;
/// This crate's share of the `import_text` wording.
pub mod import_text;
/// **What the import says AFTERWARDS** — the receipt and the refusals. Its
/// header records why the engine's own `PlaceTextReport::disclosures` are not
/// printed: they are correct, useful to a developer, and written in the
/// implementer's voice.
pub mod importtext;
/// Pages ▸ Insert blank pages… — the dialog's own copy.
pub mod insertblank;
pub mod insertfields;
pub mod insertoutline;
/// Pages ▸ Stamp ▸ Number pages…: its window and its receipts.
/// Consumed by `pdfcer_gui_pages::dialogs::labels`.
pub mod labels;
pub mod merge;
/// This crate's share of the `new_document` wording.
pub mod new_document;
/// The words for **the visible area of a sheet** — the Crop… window and the
/// disclosures its commit raises. Consumed by `pdfcer_gui_pages::dialogs::page_crop`
/// and `pdfcer_gui::app::actions::pagesize::crop`.
pub mod page_crop;
/// What scaling copied or reused among objects shared with unscaled sheets.
pub mod page_scale;
/// The words for **changing the paper an open drawing sits on** — the
/// sheet-size window and the disclosures its commit raises. Consumed by
/// `pdfcer_gui_pages::dialogs::page_size` and
/// `pdfcer_gui::app::actions::pagesize`. Its header carries the one sentence
/// the whole module exists for: a `/MediaBox` change
/// changes the **paper**, and does not move or scale anything drawn on the
/// page — which is the opposite of what every other "page size" control an
/// operator has ever used does.
pub mod page_size;
/// This crate's share of the `pages` wording.
pub mod pages;
/// This crate's share of the `split_pages` wording.
pub mod split_pages;
