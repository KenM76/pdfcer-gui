//! # `machine` — what this computer lends the renderer
//!
//! The render funnel (`pdfcer_gui_base::settings`) reads two things from the
//! machine rather than from the document or the settings: the image-decode
//! budget its memory affords, and the CJK substitute faces its font folders
//! hold. Each is looked up once per process; the engine never queries the
//! machine itself (`pdfcer_host`).
//!
//! Design and rationale: `docs/modules/pdfcer-gui-foundation/machine.md`.

use pdfcer_host::cjk_fonts::{CjkFaces, CjkSearch};
use pdfcer_render::RenderOptions;

/// `options` with this machine's image-decode budget and CJK faces: the
/// operator's `memory` / `max_pixels` figures, else half the physical memory
/// (read once per process), else the engine's fallback; and the faces every
/// render shares, so a page needing a collection searches it once.
#[must_use]
pub fn lend(options: RenderOptions, memory: Option<u64>, max_pixels: Option<u64>) -> RenderOptions {
    static PHYSICAL: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let physical = *PHYSICAL.get_or_init(pdfcer_host::physical_memory_bytes);
    let limits = pdfcer_host::resolve_decode_limits(memory, max_pixels, physical).limits;
    let mut options = options.with_decode_limits(limits);
    cjk_faces().attach(&mut options.fonts);
    options
}

/// The CJK substitute faces every render shares: one search per process,
/// each collection searched on the first page that needs it. The Fonts panel
/// reads [`CjkFaces::report`] from the same value the renders attach.
pub fn cjk_faces() -> &'static CjkFaces {
    static FACES: std::sync::OnceLock<CjkFaces> = std::sync::OnceLock::new();
    FACES.get_or_init(|| CjkFaces::new(CjkSearch::for_this_machine()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_faces_are_one_value_per_process() {
        assert!(std::ptr::eq(super::cjk_faces(), super::cjk_faces()));
    }
}
