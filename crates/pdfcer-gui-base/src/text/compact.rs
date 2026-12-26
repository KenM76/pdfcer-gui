//! # `text::compact` — what the Save-a-compacted-copy window says before it
//! throws anything away
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/compact.md`.

use pdfcer_core::optimize::resubset::ResubsetPlan;
use pdfcer_core::optimize::{CleanupPlan, DiscardObject, ObjectDiscard, SkipReason};
use pdfcer_core::optimize::{ContentChange, ContentSkip, Unrounded};

/// The window's title bar.
#[must_use]
pub const fn window_title() -> &'static str {
    "Save a compacted copy"
}

/// The opening sentence.
#[must_use]
pub const fn intro() -> &'static str {
    "pdfcer normally saves by adding your changes to the end of the file, which keeps the earlier \
     version of your drawing inside it. This writes the whole file fresh instead, so anything no \
     longer used is dropped."
}

/// A byte count in the units an operator thinks in.
pub fn bytes(n: u64) -> String {
    let mib = n as f64 / (1024.0 * 1024.0);
    if mib >= 1024.0 {
        format!("{:.1} GB", mib / 1024.0)
    } else if mib >= 0.1 {
        format!("{mib:.1} MB")
    } else {
        format!("{:.0} KB", n as f64 / 1024.0)
    }
}

/// The document is signed and the copy will not be.
#[must_use]
pub fn signature_line(count: usize) -> String {
    format!(
        "This document carries {count} digital signature(s). A compacted copy CANNOT keep them — \
         rewriting the file moves every byte they cover, and nothing later can repair that. Your \
         original file keeps its signatures."
    )
}

/// The button that writes it.
#[must_use]
pub const fn save_button() -> &'static str {
    "Choose where to save…"
}

/// The button that does not.
#[must_use]
pub const fn cancel_button() -> &'static str {
    "Cancel"
}

/// The disclosure after a compacted copy is written.
///
/// It repeats the size because that is the outcome, and names the **file**
/// because a copy an operator cannot find is a copy they will make twice.
#[must_use]
pub fn written(path: &str, before: u64, after: u64) -> String {
    if after >= before {
        return format!("Wrote a compacted copy to {path}. It is no smaller — nothing was unused.");
    }
    format!(
        "Wrote a compacted copy to {path} — {} instead of {}.",
        bytes(after),
        bytes(before)
    )
}

/// What tidying the drawing instructions did, as one sentence; `None` when
/// nothing was tidied.
#[must_use]
pub fn content<'a>(changes: impl IntoIterator<Item = &'a ContentChange>) -> Option<String> {
    let (mut parts, mut before, mut after, mut removed, mut shortened) = (0usize, 0, 0, 0, 0);
    let (mut rounded, mut farthest) = (0u64, 0.0f64);
    for change in changes {
        parts += 1;
        before += change.decoded_before;
        after += change.decoded_after;
        removed += change.operators_removed;
        shortened += change.numbers_shortened;
        rounded += change.numbers_rounded;
        farthest = farthest.max(change.max_displacement);
    }
    (parts > 0).then(|| {
        let moved = if rounded > 0 {
            format!(
                " {rounded} line position(s) rounded, none moving more than {} pt.",
                distance(farthest)
            )
        } else {
            String::new()
        };
        format!(
            "Drawing instructions in {parts} part(s) tidied from {} to {} before compression: \
             {removed} instruction(s) that changed nothing removed, {shortened} number(s) written \
             shorter.{moved}",
            space_bytes(before),
            space_bytes(after)
        )
    })
}

/// Why tidying a part's drawing instructions left it as stored.
#[must_use]
pub fn content_left_because(why: &ContentSkip) -> String {
    match why {
        ContentSkip::Mismatch => {
            "tidying their drawing instructions did not read back the same, so pdfcer kept them \
             as stored"
                .to_owned()
        }
        other => other.to_string(),
    }
}

/// A distance in points with no trailing zeros.
#[must_use]
pub fn distance(units: f64) -> String {
    let s = format!("{units:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Why rounding left some drawing instructions as they were, one line per
/// reason with how many parts it covers.
#[must_use]
pub fn unrounded<'a>(changes: impl IntoIterator<Item = &'a ContentChange>) -> Vec<String> {
    let mut counts = std::collections::BTreeMap::new();
    for why in changes.into_iter().filter_map(|c| c.unrounded) {
        *counts.entry(unrounded_because(why)).or_insert(0usize) += 1;
    }
    counts
        .into_iter()
        .map(|(why, n)| format!("Line positions left unrounded in {n} part(s): {why}."))
        .collect()
}

/// Why one part was not rounded, in the operator's terms.
fn unrounded_because(why: Unrounded) -> String {
    match why {
        Unrounded::UnknownStart => {
            "they are drawn inside another part, or after one pdfcer cannot follow, so their scale on the page is not known".to_owned()
        }
        Unrounded::UnknownMatrix => {
            "a change of scale pdfcer cannot follow stopped the rounding part way".to_owned()
        }
        other => other.to_string(),
    }
}

/// What cutting the fonts did, one sentence each: the total, each font cut,
/// each copy merged, and each font kept whole with why.
#[must_use]
pub fn resubset(plan: &ResubsetPlan) -> Vec<String> {
    let mut lines = Vec::new();
    if !plan.targets.is_empty() {
        lines.push(format!(
            "{} embedded font(s) cut down to the characters used, saving {}.",
            plan.targets.len(),
            bytes(plan.saving())
        ));
    }
    for cut in &plan.targets {
        let merged = match cut.merged.len() {
            0 => String::new(),
            n => format!(", with {n} other copy(ies) merged into it"),
        };
        // A PDF/A-1 cut adds the character list the standard requires, which
        // is a change to the file and is said.
        let listed = if cut.listed.is_empty() {
            ""
        } else {
            ", and the character list PDF/A-1 asks for written"
        };
        lines.push(format!(
            "{}: {} of {} characters kept{merged}{listed}.",
            cut.name_before, cut.glyphs_kept, cut.glyphs_total
        ));
    }
    for copies in &plan.unmerged {
        lines.push(format!(
            "Copies of {} kept apart: {}.",
            copies.face, copies.why.reason
        ));
    }
    for kept in &plan.refused {
        lines.push(format!("{} kept whole: {}.", kept.name, kept.why.reason));
    }
    lines
}

/// What the document-object removals took, one sentence per class.
#[must_use]
pub fn discarded(objects: &[ObjectDiscard]) -> Vec<String> {
    DiscardObject::ALL
        .into_iter()
        .filter_map(|class| {
            let of: Vec<&ObjectDiscard> = objects.iter().filter(|o| o.object == class).collect();
            let bytes: u64 = of.iter().map(|o| o.bytes).sum();
            if class == DiscardObject::FlattenLayers {
                return (!of.is_empty()).then(|| merged_layers(&of));
            }
            if class == DiscardObject::MergeImageFragments {
                return (!of.is_empty()).then(|| merged_strips(&of, bytes));
            }
            if class == DiscardObject::SmoothLines {
                return (!of.is_empty()).then(|| smoothed(&of, bytes));
            }
            let what = match class {
                DiscardObject::Bookmarks => "Bookmarks".to_owned(),
                DiscardObject::Tags => "Tags".to_owned(),
                DiscardObject::PrintSettings => "Print settings".to_owned(),
                DiscardObject::AlternateImages => {
                    format!("Alternate images of {} picture(s)", of.len())
                }
                DiscardObject::FormActions => {
                    format!("Form submit and reset actions in {} place(s)", of.len())
                }
                DiscardObject::ExternalReferences => {
                    format!("Links to other files in {} place(s)", of.len())
                }
                DiscardObject::ObjectData => {
                    format!("Object data in {} place(s)", of.len())
                }
                DiscardObject::FormFields => "Form fields".to_owned(),
                DiscardObject::Multimedia => "Sound and video".to_owned(),
                DiscardObject::ThreeDModels => "3D models".to_owned(),
                DiscardObject::SearchIndex => "The search index".to_owned(),
                _ => return None,
            };
            (!of.is_empty()).then(|| format!("{what} removed, about {} KB.", bytes.div_ceil(1024)))
        })
        .collect()
}

/// The layers merged into the page, by name; the engine words a layer's
/// location as `layer 9 0: Notes`.
fn merged_layers(of: &[&ObjectDiscard]) -> String {
    let names: Vec<&str> = of
        .iter()
        .map(|o| {
            o.location
                .split_once(": ")
                .map_or(o.location.as_str(), |(_, n)| n)
        })
        .collect();
    format!(
        "{} layer(s) merged into the page: {}.",
        names.len(),
        names.join(", ")
    )
}

/// The pictures whose strips were merged, page by page; the engine words a
/// page as `page 1: 40 strips into 1 image (800x1100)`.
fn merged_strips(of: &[&ObjectDiscard], bytes: u64) -> String {
    let pages: Vec<String> = of
        .iter()
        .map(|o| o.location.replacen(": ", ", ", 1))
        .collect();
    format!(
        "Picture strips merged: {}. About {} KB smaller.",
        pages.join("; "),
        bytes.div_ceil(1024)
    )
}

/// The pages whose lines were smoothed; the engine words a page as
/// `page 1: 120 line segments into 6 curves (max deviation 0.031 pt)`.
fn smoothed(of: &[&ObjectDiscard], bytes: u64) -> String {
    let pages: Vec<String> = of
        .iter()
        .map(|o| o.location.replacen(": ", ", ", 1))
        .collect();
    format!(
        "Lines smoothed into curves: {}. About {} KB smaller.",
        pages.join("; "),
        bytes.div_ceil(1024)
    )
}

/// What the clean-ups removed, one sentence per kind; kinds with nothing
/// removed are left out.
#[must_use]
pub fn cleaned(plan: &CleanupPlan) -> Vec<String> {
    let mut lines = Vec::new();
    if !plan.links.is_empty() {
        lines.push(format!(
            "{} link(s) that went nowhere removed.",
            plan.links.len()
        ));
    }
    if !plan.bookmarks.is_empty() {
        let titles: Vec<&str> = plan.bookmarks.iter().map(|b| b.title.as_str()).collect();
        let under: usize = plan.bookmarks.iter().map(|b| b.descendants).sum();
        lines.push(format!(
            "{} bookmark(s) that went nowhere removed{}: {}.",
            plan.bookmarks.len(),
            if under > 0 {
                format!(", with the {under} under them")
            } else {
                String::new()
            },
            titles.join(", ")
        ));
    }
    if !plan.destinations.is_empty() {
        lines.push(format!(
            "{} named place(s) nothing linked to removed.",
            plan.destinations.len()
        ));
    }
    lines
}

/// How much was recompressed.
#[must_use]
pub fn recompressed(changed: usize) -> String {
    format!("{changed} part(s) of the file were recompressed.")
}

/// Parts the recompression left as stored, for one reason.
#[must_use]
pub fn left_line(reason: &str, count: usize) -> String {
    format!("{count} part(s) left as they were: {reason}.")
}

/// Why a part was left as stored, in the operator's words.
#[must_use]
pub fn left_because(reason: &SkipReason) -> String {
    match reason {
        SkipReason::NotSmaller { .. } => "re-encoding them was not smaller".to_owned(),
        SkipReason::UnsupportedFilter(name) => format!("they use {name}, which is not re-encoded"),
        SkipReason::Undecodable(_) => "they could not be read".to_owned(),
        SkipReason::Protected(what) => format!("{what} is never rewritten"),
        SkipReason::Unplaced => {
            "they are pictures drawn on no page, so they were not scaled".to_owned()
        }
        SkipReason::BelowMinSaving { pct, .. } => {
            format!("re-encoding them saved less than {pct}%")
        }
        SkipReason::ImageUnsupported(why) => super::compact_images::picture_left_because(why),
        SkipReason::Content(why) => content_left_because(why),
        SkipReason::AboveCompatibility {
            what,
            needs,
            target,
        } => super::compact_version::above_target(what, needs, target),
        other => other.to_string(),
    }
}

/// Hover on the fold.
#[must_use]
pub const fn space_tooltip() -> &'static str {
    "Every byte of the file now and of the compacted copy, sorted into what it is for. The \
     columns each add up to the whole file."
}

/// A byte count in a breakdown cell; small counts stay exact so a 300-byte
/// category does not read as "0 KB".
#[must_use]
pub fn space_bytes(n: u64) -> String {
    if n < 1024 {
        format!("{n} bytes")
    } else {
        bytes(n)
    }
}

/// The engine refused to rewrite this file.
#[must_use]
pub fn refused(detail: &str) -> String {
    format!("pdfcer cannot rewrite this file: {detail}. Save a copy the ordinary way instead.")
}

/// The operating system refused the write.
#[must_use]
pub fn write_failed(detail: &str) -> String {
    format!("pdfcer could not write the compacted copy: {detail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The signature sentence says the loss cannot be repaired.**
    #[test]
    fn the_signature_warning_says_it_is_irreversible() {
        let line = signature_line(2);
        assert!(line.contains("CANNOT keep"), "{line}");
        assert!(line.contains("repair"), "{line}");
        assert!(line.contains("original file keeps"), "{line}");
    }

    /// **The written disclosure names the file and the outcome.**
    #[test]
    fn the_result_names_where_it_went() {
        let line = written("C:/out/plan.pdf", 4 * 1024 * 1024, 1024 * 1024);
        assert!(line.contains("C:/out/plan.pdf"), "{line}");
        assert!(line.contains("1.0 MB"), "{line}");
        assert!(written("C:/out/p.pdf", 100, 100).contains("no smaller"));
    }
}
