//! # `text::markup` — what the edit verbs disclose about a markup.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/markup.md`.

/// **What went with it** — the collateral of deleting one annotation.
#[must_use]
pub fn deleted_collateral(
    popup_removed: bool,
    parent_popup_cleared: bool,
    replies_orphaned: usize,
    group_members_promoted: usize,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if popup_removed {
        parts.push("its pop-up note went with it, which the PDF specification requires".to_owned());
    }
    if parent_popup_cleared {
        parts.push("the annotation it belonged to no longer refers to it".to_owned());
    }
    if replies_orphaned == 1 {
        parts.push("1 reply is left without the comment it replied to".to_owned());
    } else if replies_orphaned > 1 {
        parts.push(format!(
            "{replies_orphaned} replies are left without the comment they replied to"
        ));
    }
    if group_members_promoted == 1 {
        parts.push("1 grouped annotation is now on its own".to_owned());
    } else if group_members_promoted > 1 {
        parts.push(format!(
            "{group_members_promoted} grouped annotations are now on their own"
        ));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("Deleted — {}.", parts.join("; ")))
}

/// Several annotations deleted, some of the selection kept because it is
/// locked.
#[must_use]
pub fn deleted_kept_locked(deleted: usize, kept: usize) -> String {
    let kept_words = if kept == 1 {
        "1 is locked and was kept".to_owned()
    } else {
        format!("{kept} are locked and were kept")
    };
    format!(
        "Deleted {deleted} of {} annotations; {kept_words}.",
        deleted + kept
    )
}

/// Disclosure: the border width did not scale with the shape.
#[must_use]
pub fn stroke_width_unchanged() -> String {
    "The outline's thickness has not changed. pdfcer treats a line weight as a drawing standard \
     rather than something that scales with the shape."
        .to_owned()
}

/// Disclosure: a foreign appearance was scaled unevenly and its stroke is now
/// anisotropic.
#[must_use]
pub fn appearance_distorted() -> String {
    "This markup was drawn by another program, and scaling it unevenly has made its outline \
     thicker on one side than the other. Hold Shift while dragging a corner to scale it evenly."
        .to_owned()
}

/// **Disclosure: the words this note used to carry, on the case where a save
/// overwrote them.**
#[must_use]
pub fn note_replaced(previous: &str) -> Option<String> {
    let previous = previous.trim();
    if previous.is_empty() {
        return None;
    }
    let chars = previous.chars().count();
    const KEEP: usize = 120;
    if chars > KEEP {
        let head: String = previous.chars().take(KEEP).collect();
        return Some(format!(
            "The note that was there has been replaced. It began “{head}…” and ran to {chars} \
             characters. Ctrl+Z restores it."
        ));
    }
    Some(format!(
        "The note that was there has been replaced: “{previous}”. Ctrl+Z restores it."
    ))
}

/// **Disclosure: a note was removed, and what it said.**
#[must_use]
pub fn note_removed(previous: &str) -> Option<String> {
    let previous = previous.trim();
    if previous.is_empty() {
        return None;
    }
    let chars = previous.chars().count();
    const KEEP: usize = 120;
    let words = if chars > KEEP {
        let head: String = previous.chars().take(KEEP).collect();
        format!("“{head}…”, {chars} characters")
    } else {
        format!("“{previous}”")
    };
    Some(format!(
        "The note has been removed — it said {words}. The markup itself is still on the page, and \
         Ctrl+Z restores the words."
    ))
}

/// Several markups resized (`turned` false) or turned together, some refused
/// by the engine and left as they were.
#[must_use]
pub fn changed_some_of(turned: bool, done: usize, of: usize) -> String {
    let verb = if turned { "Turned" } else { "Resized" };
    format!("{verb} {done} of {of} markups; the others were refused and are as they were.")
}

/// Selected annotations a group resize or turn left out: locked, a ce
/// dimension, or on another page.
#[must_use]
pub fn left_out_of_group(turned: bool, n: usize) -> String {
    let verb = if turned { "turn" } else { "resize" };
    let (count, is) = if n == 1 {
        ("1 selected annotation".to_owned(), "is")
    } else {
        (format!("{n} selected annotations"), "are")
    };
    format!(
        "{count} did not {verb} with the rest and {is} as before: locked, a ce dimension, \
         or on another page."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_properties::text::markup::deletion_would_take;

    /// **The preview and the disclosure describe the SAME act in two
    /// tenses**, and they must not drift into describing two.
    #[test]
    fn the_two_tenses_name_the_same_four_consequences() {
        let before = deletion_would_take(true, true, 2, 3).expect("collateral");
        let after = deleted_collateral(true, true, 2, 3).expect("collateral");
        for fragment in ["pop-up", "no longer refers to it", "2 replies", "3 grouped"] {
            let in_after = after.contains(fragment);
            let in_before = before.contains(match fragment {
                "no longer refers to it" => "will stop referring to it",
                other => other,
            });
            assert!(
                in_after && in_before,
                "`{fragment}` must appear in both tenses: a preview that names a \
                 consequence the disclosure does not, or the reverse, has \
                 described a different act"
            );
        }
    }

    /// **Neither tense says "removed", and neither mentions the file.**
    #[test]
    fn neither_tense_promises_redaction() {
        for line in [
            deletion_would_take(true, true, 1, 1).expect("collateral"),
            deleted_collateral(true, true, 1, 1).expect("collateral"),
        ] {
            let lower = line.to_lowercase();
            assert!(!lower.contains("removed from"), "{line}");
            assert!(!lower.contains("erased"), "{line}");
            assert!(!lower.contains("from the file"), "{line}");
        }
    }
}
