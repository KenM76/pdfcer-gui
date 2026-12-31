//! # `pagefracs` — a canvas rectangle as fractions of its page
//!
//! The application owns the canvas geometry and fills this pointer; a panel
//! that reveals a region on the canvas takes it as an argument.

use crate::pagespace::PageRect;

/// A canvas-space rectangle on a page, as fractions of the page's extent:
/// `(min, max)` corners, as the application's reveal-rectangle action takes
/// them.
pub type PageFracs = fn(PageRect, &pdfcer_model::page_tree::Page) -> ((f64, f64), (f64, f64));
