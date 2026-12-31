//! # `text::arrange` — this crate's `arrange` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/text/arrange.md`.

pub use pdfcer_gui_base::text::arrange::*;

/// **Form fields on this page changed their tab order.**
#[must_use]
pub fn tab_order_changed(count: usize) -> String {
    if count == 1 {
        "One form field on this page changed its place in the tab order, because the drawing \
         order and the tab order are the same list."
            .to_owned()
    } else {
        format!(
            "{count} form fields on this page changed their place in the tab order, because \
             the drawing order and the tab order are the same list."
        )
    }
}

/// **The page shared its annotation list, and pdfcer copied it first.**
#[must_use]
pub const fn copied_shared_list() -> &'static str {
    "This page shared its list of annotations with another page. pdfcer copied the list first, \
     so the other page's drawing order is unchanged."
}

/// **A trap network is on this page and has to stay last.**
#[must_use]
pub const fn trap_net_stays_last() -> &'static str {
    "A prepress trap network on this page must stay last of all, so this mark is now in front \
     of everything except that."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **No sentence here names a thing the operator cannot see.**
    #[test]
    fn no_sentence_speaks_in_the_file_formats_vocabulary() {
        let sentences = [
            locked_cannot_move(),
            degenerate_page(),
            already_there(true),
            already_there(false),
            locked_cannot_arrange(),
            copied_shared_list(),
            trap_net_stays_last(),
            pinned(1).leak(),
            pinned(4).leak(),
            tab_order_changed(1).leak(),
            tab_order_changed(4).leak(),
            objects_already_there(true, true),
            objects_already_there(false, true),
            objects_already_there(true, false),
            objects_already_there(false, false),
            objects_held_by_scope(1).leak(),
            objects_held_by_scope(3).leak(),
            objects_not_moved(1).leak(),
            objects_not_moved(3).leak(),
        ];
        for text in sentences {
            for probe in [
                "/Annots",
                "ObjId",
                "indirect",
                "dictionary",
                "subtype",
                "/Rect",
                "matrix",
                "permutation",
                "/F ",
                "flag",
            ] {
                assert!(
                    !text.contains(probe),
                    "`{probe}` is the file format's vocabulary, not the operator's: {text:?}"
                );
            }
        }
    }

    /// **The counted sentences agree in number.**
    #[test]
    fn the_counted_sentences_agree_in_number() {
        assert!(pinned(1).starts_with("One annotation "));
        assert!(pinned(3).starts_with("3 annotations "));
        assert!(tab_order_changed(1).starts_with("One form field "));
        assert!(tab_order_changed(2).starts_with("2 form fields "));
    }
}
