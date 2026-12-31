//! # `actions::redactimg` — say at MARK time that a region covers an image
//!
//! ## What this closes
//!
//! **Ken:** *"every time I've tried the redact feature it tells me it can't
//! because there is objects that weren't redacted."*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-redact/actions/redactimg.md`.

use pdfcer_gui_base::canvastarget::{CanvasTargetProvider, TargetId};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::pick::PickClass;
use pdfcer_vector::{FormMarquee, MarqueeMode};

/// How many of `targets` on `page_index` are raster images.
fn image_count(doc: &OpenDoc, page_index: usize, targets: &[TargetId]) -> usize {
    let Some(provider) = doc.page_objects() else {
        return 0;
    };
    targets
        .iter()
        .filter(|t| {
            matches!(
                provider.object_class(page_index, **t),
                Some(PickClass::Image)
            )
        })
        .count()
}

/// **Does anything the operator just selected sit on a raster image?**
#[must_use]
pub fn images_in_selection(doc: &OpenDoc) -> usize {
    let page_index = doc.view.page_index;
    let targets = doc.selection.targets_on(page_index);
    image_count(doc, page_index, &targets)
}

/// **How many raster images are anywhere on `page_index`.**
#[must_use]
pub fn images_on_page(doc: &OpenDoc, page_index: usize) -> usize {
    let Some(provider) = doc.page_objects() else {
        return 0;
    };
    let Some(page) = doc.pages.get(page_index) else {
        return 0;
    };
    // The sheet in CANVAS space, taken from the render geometry rather than
    // from the media box directly: canvas space is the page's device space at
    // scale 1.0, and `page_device_geometry` is the one place that mapping
    // lives. Building the rectangle from `/MediaBox` by hand would be a second
    // statement of it, and the two would disagree the first time a page carried
    // a `/Rotate` or a crop.
    let (w, h, _) = pdfcer_gui_base::viewer::canvas_geometry(page);
    let whole = pdfcer_gui_foundation::pagespace::PageRect::from_min_max(
        pdfcer_gui_foundation::pagespace::page_pt(0.0, 0.0),
        pdfcer_gui_foundation::pagespace::page_pt(f64::from(w), f64::from(h)),
    );
    // `Exclude`, and the choice is about MEANING rather than about the
    // number. This question is *"is there ink here that redaction cannot
    // destroy?"*, and a form's `/BBox` is a clipping extent (§8.10.1), not
    // ink — so a container has no business in the answer. The count is
    // unchanged either way today, because `object_class` reports a form as
    // `PickClass::FormXObject` and never as `PickClass::Image`; stating
    // `Exclude` is what keeps that from being the reason, because the day a
    // form starts classing as an image is the day this would start warning
    // about a page with no images on it.
    //
    // Images INSIDE a form are still counted — leaves are candidates under
    // both policies. That is the half that matters: a logo in a title block
    // is the commonest raster on a CAD sheet.
    let hits = provider.hit_test_rect(
        page_index,
        whole,
        MarqueeMode::Touched,
        FormMarquee::Exclude,
    );
    image_count(doc, page_index, &hits)
}
