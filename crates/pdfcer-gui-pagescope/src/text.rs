//! What the page-scope radios say.

/// The heading above the scope choices.
#[must_use]
pub fn scope_heading() -> &'static str {
    "Pages"
}

/// Every page of the document — the default.
#[must_use]
pub fn scope_all() -> &'static str {
    "All pages"
}

/// Only the page the dialog opened on. `page` is one-based, for display.
#[must_use]
pub fn scope_current(page: usize) -> String {
    format!("This page only (page {page})")
}

/// **The pages picked in the thumbnail rail** —
/// `OPERATOR_REQUESTS.md` O79.
#[must_use]
pub fn scope_picked(count: usize) -> String {
    if count == 1 {
        "The 1 page picked in the thumbnails".to_owned()
    } else {
        format!("The {count} pages picked in the thumbnails")
    }
}

/// The pages the operator types.
#[must_use]
pub fn scope_range() -> &'static str {
    "Pages"
}

/// The hint beside the range field.
#[must_use]
pub fn scope_range_hint() -> &'static str {
    "e.g. 1-4, 7, 9-12"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The group states which pages, never how well a verb will read them.
    #[test]
    fn no_choice_claims_a_quality() {
        let prose = [
            scope_heading().to_owned(),
            scope_all().to_owned(),
            scope_current(1),
            scope_range().to_owned(),
            scope_range_hint().to_owned(),
        ];
        for line in &prose {
            let lower = line.to_lowercase();
            for word in [
                "accura", "reliabl", "quality", "precise", "correct", "perfect",
            ] {
                assert!(!lower.contains(word), "`{line}` claims {word:?}");
            }
        }
    }
}
