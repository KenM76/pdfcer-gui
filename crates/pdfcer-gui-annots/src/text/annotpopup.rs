//! # `text::annotpopup` — this crate's `annotpopup` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/annotpopup.md`.

pub use pdfcer_gui_base::text::annotpopup::*;

/// **What the engine actually wrote**, for the case where it wrote
/// nothing.
#[must_use]
pub fn open_state_written(annotation: bool, popup: bool) -> Option<&'static str> {
    (!annotation && !popup).then_some(
        "This markup has no pop-up window, so there was nothing to record. The document was not changed.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Rule 15: no string here says a bare "dimension".**
    #[test]
    fn no_string_here_says_a_bare_dimension() {
        let strings = [
            popup_heading("Text"),
            popup_ce_dimension_heading("Line"),
            popup_no_note().to_owned(),
            popup_ce_dimension_note().to_owned(),
            popup_close_tooltip().to_owned(),
            popup_edit().to_owned(),
            popup_add().to_owned(),
            popup_save().to_owned(),
            popup_cancel().to_owned(),
            popup_remove().to_owned(),
            popup_remove_tooltip().to_owned(),
            popup_delete().to_owned(),
            popup_delete_tooltip().to_owned(),
            popup_replies(2),
            popup_reply_is_group_member().to_owned(),
            popup_reply_no_note().to_owned(),
            popup_read_only().to_owned(),
            popup_locked().to_owned(),
            popup_note_hint().to_owned(),
            popup_open_default().to_owned(),
            popup_open_default_tooltip().to_owned(),
            open_state_written(false, false)
                .expect("the no-op case has a sentence")
                .to_owned(),
        ];
        for s in &strings {
            let lower = s.to_lowercase();
            for (at, _) in lower.match_indices("dimension") {
                let before = lower[..at].trim_end();
                assert!(
                    before.ends_with("ce") || before.ends_with("pdf"),
                    "rule 15: `{s}` says a bare \"dimension\". Write `ce dimension` \
                     (the ones pdfcer authors) or `pdf dimension` (CAD-exported \
                     page content) — never the bare noun."
                );
            }
        }
    }

    /// **The no-op sentence fires only when the engine wrote nothing.**
    #[test]
    fn only_a_write_that_reached_nothing_says_so() {
        // Neither object carried the key: the call succeeded, changed nothing
        // and pushed no undo entry. The operator is owed the sentence, because
        // a control that did nothing and said nothing is indistinguishable
        // from a broken build.
        let nothing = open_state_written(false, false).expect("the no-op case has a sentence");
        assert!(
            nothing.contains("not changed"),
            "the no-op sentence must say the document was not changed: {nothing}"
        );
        assert!(
            !nothing.to_lowercase().contains("error") && !nothing.to_lowercase().contains("fail"),
            "a shape with no pop-up is an ordinary document, not a fault: {nothing}"
        );

        // The three shapes of success say nothing at all.
        assert_eq!(open_state_written(true, true), None);
        assert_eq!(open_state_written(true, false), None);
        assert_eq!(open_state_written(false, true), None);
    }
}
