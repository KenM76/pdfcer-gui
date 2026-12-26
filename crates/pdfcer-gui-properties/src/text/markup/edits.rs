//! # `text::markup::edits` — this crate's part of it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/markup/edits.md`.

/// **What deleting the selected annotation would take with it**, said
/// *before* the click — `EditSession::annotation_deletion_preview`.
#[must_use]
pub fn deletion_would_take(
    popup_removed: bool,
    parent_popup_cleared: bool,
    replies_orphaned: usize,
    group_members_promoted: usize,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if popup_removed {
        parts.push(
            "its pop-up note will go with it, which the PDF specification requires".to_owned(),
        );
    }
    if parent_popup_cleared {
        parts.push("the annotation it belongs to will stop referring to it".to_owned());
    }
    if replies_orphaned == 1 {
        parts.push("1 reply will be left without the comment it replied to".to_owned());
    } else if replies_orphaned > 1 {
        parts.push(format!(
            "{replies_orphaned} replies will be left without the comment they replied to"
        ));
    }
    if group_members_promoted == 1 {
        parts.push("1 grouped annotation will be on its own".to_owned());
    } else if group_members_promoted > 1 {
        parts.push(format!(
            "{group_members_promoted} grouped annotations will be on their own"
        ));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("If you delete this — {}.", parts.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Nothing to say says nothing.**
    #[test]
    fn a_delete_with_no_collateral_produces_no_sentence() {
        assert_eq!(deletion_would_take(false, false, 0, 0), None);
    }

    /// Singular and plural are separate sentences, in both tenses.
    ///
    /// *"1 replies"* is the kind of thing that gets noticed and remembered as
    /// evidence that nobody read the output.
    #[test]
    fn one_is_not_pluralised() {
        let one = deletion_would_take(false, false, 1, 1).expect("collateral");
        assert!(one.contains("1 reply will be"), "{one}");
        assert!(one.contains("1 grouped annotation will be"), "{one}");
        let two = deletion_would_take(false, false, 2, 2).expect("collateral");
        assert!(two.contains("2 replies will be"), "{two}");
        assert!(two.contains("2 grouped annotations will be"), "{two}");
    }
}
