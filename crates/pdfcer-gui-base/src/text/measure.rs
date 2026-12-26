//! # `text::measure` — what the measure tools say about what they inferred
//!
//! ## Rule 15
//!
//! What these tools author is a **ce dimension** — one pdfcer writes. A **pdf
//! dimension** is CAD-exported page content pdfcer reads and must not alter.
//! This catalog avoids the bare word, exactly as [`crate::text::scale`] and
//! [`crate::text::dimension_groups`] do.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/measure.md`.

use pdfcer_dimension::Resolved;

/// One sentence per ce dimension the last edit changed without its being
/// selected: it followed the centre geometry it is anchored to, or let go of
/// a target that was deleted.
#[must_use]
pub fn anchors_followed(report: &[Resolved]) -> Vec<String> {
    report
        .iter()
        .map(|r| {
            let named = if r.after_label.is_empty() {
                "A ce dimension".to_owned()
            } else {
                format!("The ce dimension {}", r.after_label)
            };
            if r.detached {
                format!(
                    "{named} was anchored to the geometry just deleted; it stays where it was and no longer follows anything."
                )
            } else if r.before_label == r.after_label || r.before_label.is_empty() {
                format!("{named} moved with the geometry it is anchored to.")
            } else {
                format!(
                    "The ce dimension {} moved with the geometry it is anchored to and now reads {}.",
                    r.before_label, r.after_label
                )
            }
        })
        .collect()
}

/// **The disclosure an ADDED corner owes** — 2026-09-05.
#[must_use]
pub fn vertex_inserted(corners: usize, previous: &str, current: &str) -> String {
    format!("A corner was added — {corners} corners now, and {previous} is now {current}.")
}

/// **The disclosure a REMOVED corner owes** — [`vertex_inserted`]'s twin,
/// and the sentence the operator's own report of 2026-09-05 was about:
#[must_use]
pub fn vertex_removed(corners: usize, previous: &str, current: &str) -> String {
    format!("A corner was removed — {corners} corners now, and {previous} is now {current}.")
}

/// **Why a corner could not be added or taken away** — the shell's own reading
/// of the engine's refusals, 2026-09-05.
///
/// # A `Copy` enum rather than a `String`, and the reason is structural
///
/// `pdfcer_gui::app::status::decline::Declined` is `Copy` and its `line()` returns
/// `&'static str`. Both properties are load-bearing there — see that type — and
/// carrying the engine's own `Display` prose would break the second and would
/// also violate `check-ui-strings.sh`' exclusion 3, which says in as many words
/// that an error type's `Display` being exempt *"is not permission to route UI
/// text through an error type"*. This is [`crate::text::status::TextStyleRefusal`]'s
/// shape, adopted rather than re-argued.
///
/// # Why every one of these is worded, including the two that should be
/// unreachable
///
/// Because a corner handle is a **grip**, and this project's founding defect
/// shape is a grip that is dragged, released and does nothing with no
/// explanation. The operator's report that produced this whole surface was
/// exactly that shape one level up: he could not delete a node and nothing
/// anywhere said why. A refusal with a sentence is a limitation; a refusal
/// without one is a broken program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexEditRefusal {
    /// `EditError::PerimeterWouldBeDegenerate` — the shape has the fewest
    /// corners it can have.
    ///
    /// The reachable one, and the one an operator meets by doing something
    /// perfectly reasonable: a triangle they want to make into a line. The
    /// minimums are the engine's and they differ by shape — an open path keeps
    /// **two**, because one corner has no segment and therefore no length; a
    /// closed one keeps **three**, because two closed corners trace a line
    /// there and back and would print twice the distance between two points,
    /// attached to something that does not look like it.
    WouldLeaveTooFew,
    /// `EditError::DimensionVertexCountFixed` — a **linear** ce dimension is
    /// structurally two points.
    ///
    /// Its ends can be moved and their number cannot change: a length between
    /// three points is not a length. Reachable the moment a linear ce
    /// dimension grows corner handles, which it has not yet — see this
    /// module's note and `canvas::dimdrag::vertices`.
    CountFixed,
    /// `EditError::VertexNotPlaceable` — the coordinate is not a usable page
    /// value.
    ///
    /// A non-finite or absurd number, which on this canvas means the
    /// page-space conversion produced something the format cannot hold. Not an
    /// operator mistake, and the sentence does not imply one.
    Unplaceable,
    /// Everything else the engine can say no with: an unknown record, a stale
    /// group id, an index that names nothing, an encrypted document, an
    /// enforced certification, a sidecar written by a newer build.
    ///
    /// One sentence for all of them rather than six, because they divide into
    /// *cannot happen from a handle this shell drew* and *is a property of the
    /// file that no wording about corners would help with*, and neither class
    /// gives the operator a next act about corners. What they do get is the
    /// knowledge that the press was heard.
    Refused,
}

impl VertexEditRefusal {
    /// The sentence, for `Declined::line`.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::WouldLeaveTooFew => {
                "That shape has as few corners as it can have. Delete the whole \
                 measurement instead, or add a corner before taking one away."
            }
            Self::CountFixed => {
                "A straight measurement is two points. You can move either end, \
                 but not add or remove one."
            }
            Self::Unplaceable => {
                "That corner cannot go there — the position is off the page's \
                 usable range."
            }
            Self::Refused => "The corner could not be changed. The drawing is unchanged.",
        }
    }
}

#[cfg(test)]
mod tests {}
