//! Row widths: shortening a label to fit, and the width a scrolling list declares.

/// The width a scrolling container must declare so its rows are not
/// squeezed.
#[must_use]
pub fn content_width(row_widths: impl IntoIterator<Item = f32>, viewport: f32) -> f32 {
    row_widths
        .into_iter()
        .filter(|w| w.is_finite())
        .fold(viewport, f32::max)
}

/// The character `pdfcer-gui` ends a shortened row with.
pub const ELLIPSIS: char = '\u{2026}';

/// **Shorten `label` until it fits `available`, or say that it already does** —
/// `OPERATOR_REQUESTS.md` **O123**: *"rows that ellipsise with a tooltip
/// instead of hard-clipping mid-character."*
#[must_use]
pub fn elide_to_width(
    label: &str,
    available: f32,
    measure: impl Fn(&str) -> f32,
) -> Option<String> {
    if !available.is_finite() || available <= 0.0 {
        // No width to fit into. Nothing sensible to shorten to, and returning
        // `None` here is deliberate: the caller draws the whole label, `egui`
        // clips it, and the frame in which a pane has no width is not one worth
        // making a layout decision inside.
        return None;
    }
    if measure(label) <= available {
        return None;
    }
    let chars: Vec<char> = label.chars().collect();
    // `lo` always fits, `hi` never does. `lo` starts at zero because the bare
    // ellipsis is the floor of what this function will return.
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push(ELLIPSIS);
        if measure(&candidate) <= available {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push(ELLIPSIS);
    Some(out)
}

/// Measure the intrinsic width of a row's text, in points.
#[must_use]
pub fn text_width(ui: &egui::Ui, text: &str) -> f32 {
    let font_id = egui::TextStyle::Body.resolve(ui.style());
    ui.painter()
        .layout_no_wrap(text.to_owned(), font_id, egui::Color32::PLACEHOLDER)
        .rect
        .width()
}
