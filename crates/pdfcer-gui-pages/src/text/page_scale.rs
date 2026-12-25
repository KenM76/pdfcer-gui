//! Sentences for what scaling did to objects a scaled sheet shares with
//! sheets left alone (`ScaleReport`'s copy counters).

fn plural(n: usize, one: &'static str, many: &'static str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The shared measurement scales, viewports and annotations copied so the
/// sheets left unscaled keep their own; empty when nothing was shared.
#[must_use]
pub fn disclosure_shared_copied(
    measures: usize,
    viewports: usize,
    annotations: usize,
) -> Option<String> {
    let parts: Vec<String> = [
        (measures, "measurement scale", "measurement scales"),
        (viewports, "viewport", "viewports"),
        (annotations, "annotation", "annotations"),
    ]
    .into_iter()
    .filter(|(n, ..)| *n > 0)
    .map(|(n, one, many)| plural(n, one, many))
    .collect();
    (!parts.is_empty()).then(|| {
        format!(
            "Copied {} shared with pages that were not scaled, so those pages keep theirs.",
            parts.join(", ")
        )
    })
}

/// Shared measurement scales the scaled pages now point at an existing
/// matching scale instead of a copy.
#[must_use]
pub fn disclosure_measures_reused(n: usize) -> String {
    format!(
        "Reused {} already in the file for the scaled pages.",
        plural(
            n,
            "matching measurement scale",
            "matching measurement scales"
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_shared_says_nothing() {
        assert_eq!(disclosure_shared_copied(0, 0, 0), None);
    }

    #[test]
    fn lists_only_what_was_copied() {
        let s = disclosure_shared_copied(1, 0, 3).unwrap();
        assert!(
            s.contains("1 measurement scale,") && s.contains("3 annotations"),
            "{s}"
        );
        assert!(!s.contains("viewport"), "{s}");
    }
}
