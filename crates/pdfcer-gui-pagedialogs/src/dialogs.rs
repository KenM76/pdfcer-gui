//! # `dialogs` — the page-structure windows
//!
//! Page size, crop, insert blank pages, insert pages, page labels, split,
//! extract, Bates numbering, the Bates batch, Import text, running headers and
//! footers, and a PDF dropped on the page (insert or place). Each queues a
//! [`pdfcer_gui_base::subactions::PageAction`] (or runs its own batch) and reaches the
//! file system only through [`crate::actions::Host`]. `pdfcer-gui` owns their
//! slots and reaches them as `dialogs::*`.

pub mod bates;
pub mod bates_batch;
pub mod drop_pdf;
pub mod extract_pages;
pub mod import_text;
pub mod insert_blank;
pub mod insert_pages;
/// The four "where do the pages land" radios the insert dialogs share.
pub mod insert_where;
pub mod labels;
pub mod new_document;
pub mod page_crop;
pub mod page_size;
pub mod running;
pub mod split_pages;
