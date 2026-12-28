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

/// The Scale pages question, shown when the scaled sheets share `scales`
/// measurement scales with `outside` sheets left alone.
#[must_use]
pub fn shared_question(scales: usize, outside: usize) -> String {
    format!(
        "The sheets being scaled share {} with {} that will not be scaled. Those keep it as it is; the scaled sheets need:",
        plural(scales, "measurement scale", "measurement scales"),
        plural(outside, "other sheet", "other sheets"),
    )
}

/// The default answer: a rescaled copy for the scaled sheets.
#[must_use]
pub const fn shared_new_copy() -> &'static str {
    "Their own copy of the scale, rescaled (default)"
}

/// Reuse an existing scale whose factor already matches, used on `pages`
/// (1-based).
#[must_use]
pub fn shared_reuse(unit: Option<&str>, pages: &[usize]) -> String {
    let unit = unit.map_or_else(String::new, |u| format!(" ({u})"));
    let pages: Vec<String> = pages.iter().map(ToString::to_string).collect();
    if pages.is_empty() {
        format!("The matching scale{unit} already in the file")
    } else {
        format!(
            "The matching scale{unit} already used on {} {}",
            if pages.len() == 1 { "sheet" } else { "sheets" },
            pages.join(", ")
        )
    }
}

/// Why no reuse choice is offered.
#[must_use]
pub const fn shared_no_match() -> &'static str {
    "No scale already in the file has the factor the scaled sheets need, so they get their own copy."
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
