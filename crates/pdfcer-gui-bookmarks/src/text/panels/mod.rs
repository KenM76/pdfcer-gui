//! # `text::panels` — the Bookmarks panel's wording, over the shared panel catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-bookmarks/text/panels/mod.md`.

pub use pdfcer_gui_base::text::panels::*;

/// The collapsed footer holding every control that changes the outline.
#[must_use]
pub fn bookmarks_tools() -> &'static str {
    "Add and edit bookmarks"
}

/// Summary line above the tree.
#[must_use]
pub fn bookmarks_count(total: usize) -> String {
    if total == 1 {
        "1 bookmark.".to_owned()
    } else {
        format!("{total} bookmarks.")
    }
}

/// Shown when the document has an outline but no items pdfcer could read.
#[must_use]
pub fn bookmarks_empty() -> &'static str {
    "This document has no bookmarks."
}

// ---------------------------------------------------------------------------
// Bookmarks — writing one
// ---------------------------------------------------------------------------

/// The heading over the add-a-bookmark row.
#[must_use]
pub const fn bookmark_add_heading() -> &'static str {
    "Add a bookmark"
}

/// Where a new bookmark will be filed, when a row has been clicked.
#[must_use]
pub fn bookmark_add_under(parent: &str) -> String {
    format!("Under {parent}")
}

/// Where it will be filed when no row has been clicked.
#[must_use]
pub const fn bookmark_add_at_top() -> &'static str {
    "At the top level"
}

/// The control that clears the chosen parent.
#[must_use]
pub const fn bookmark_add_to_top_button() -> &'static str {
    "Move to top level"
}

/// How a parent is chosen.
///
#[must_use]
pub const fn bookmark_add_parent_hint() -> &'static str {
    "Click a bookmark above to file the new one under it. Clicking also jumps \
     there, as it always does."
}

/// The destination the new bookmark will point at.
#[must_use]
pub fn bookmark_add_destination(page_number: usize) -> String {
    format!("It will point at page {page_number}, the one on screen.")
}

/// **The `/Count` trap, turned into a sentence.**
#[must_use]
pub const fn bookmark_add_under_collapsed() -> &'static str {
    "That bookmark is collapsed, so the new one will not appear until you \
     expand it. It will still be in the file."
}

/// The title field's placeholder.
#[must_use]
pub const fn bookmark_add_title_hint() -> &'static str {
    "What to call it"
}

/// The button that writes the bookmark.
#[must_use]
pub const fn bookmark_add_button() -> &'static str {
    "Add"
}

/// Why the button is unavailable with an empty title.
#[must_use]
pub const fn bookmark_add_needs_a_title() -> &'static str {
    "Type a name first. A bookmark with no title still appears in the list, as \
     a blank row nothing distinguishes."
}

// ---------------------------------------------------------------------------
// Bookmarks — renaming one, and removing one with everything under it
//
// The surface for `EditSession::set_outline_title` and
// `EditSession::delete_outline_item`, both `pdfcer-core` `Pass 156.0`. See
// `pdfcer_gui::panels::bookmarks::edit` for the interaction; this block is only the
// words, and two of them are load-bearing in a way the rest of this file's
// entries are not:
//
//   * `bookmark_delete_takes_subtree` is said BEFORE the press, because the
//     verb's blast radius is larger than the row the operator clicked, and
//     they cannot see how much larger when the row is collapsed.
//   * `bookmark_deleted` is said AFTER it, from the number the ENGINE
//     returned, because the shell's own count is a count of what pdfcer could
//     read and the engine's is a count of what it removed.
// ---------------------------------------------------------------------------

/// The heading over the rename-and-remove block.
#[must_use]
pub const fn bookmark_edit_heading() -> &'static str {
    "Selected bookmark"
}

/// Which bookmark the rename and remove controls act on.
#[must_use]
pub fn bookmark_edit_selected(title: &str) -> String {
    format!("Selected: {title}")
}

/// The label beside the rename field.
#[must_use]
pub const fn bookmark_rename_label() -> &'static str {
    "Name"
}

/// The button that writes the new title.
#[must_use]
pub const fn bookmark_rename_button() -> &'static str {
    "Rename"
}

/// The button that removes the bookmark.
#[must_use]
pub fn bookmark_copy_takes_subtree(descendants: usize) -> String {
    if descendants == 1 {
        "Copying this takes the one bookmark filed under it as well.".to_owned()
    } else {
        format!("Copying this takes the {descendants} bookmarks filed under it as well.")
    }
}

/// The Copy button.
#[must_use]
pub const fn bookmark_copy_button() -> &'static str {
    "Copy"
}

/// The Cut button.
#[must_use]
pub const fn bookmark_cut_button() -> &'static str {
    "Cut"
}

/// The engine declined to copy the bookmark, in its own words.
#[must_use]
pub fn bookmark_copy_refused(engine: &str) -> String {
    format!("That bookmark could not be copied. {engine}")
}

/// What is on the clipboard, above the Paste button.
#[must_use]
pub fn bookmark_paste_heading(items: usize) -> String {
    if items == 1 {
        "1 bookmark copied.".to_owned()
    } else {
        format!("{items} bookmarks copied.")
    }
}

/// **The warning that must be read BEFORE the press.**
#[must_use]
pub fn bookmark_paste_destinations_dropped(needs: usize, has: usize) -> String {
    format!(
        "Some of these point at page {needs}, and this document has {has}. Those bookmarks will \
         arrive with no destination \u{2014} they will show in the list and do nothing when \
         clicked. Add the pages first if you want them to work."
    )
}

/// Where the paste will land, when a bookmark is selected.
#[must_use]
pub fn bookmark_paste_under(title: &str) -> String {
    format!("They will go under \u{201c}{title}\u{201d}.")
}

/// Where the paste will land, when nothing is selected.
#[must_use]
pub const fn bookmark_paste_at_top_level() -> &'static str {
    "They will go at the top level. Select a bookmark first to file them under it."
}

/// The Paste button.
#[must_use]
pub const fn bookmark_paste_button() -> &'static str {
    "Paste bookmarks"
}

/// **How many arrived without their destination** — reported after the paste.
#[must_use]
pub fn bookmark_paste_dropped(n: usize) -> String {
    if n == 1 {
        "One pasted bookmark points at a page this document does not have, so it arrived with no \
         destination and does nothing when clicked."
            .to_owned()
    } else {
        format!(
            "{n} pasted bookmarks point at pages this document does not have, so they arrived \
             with no destination and do nothing when clicked."
        )
    }
}

/// invites the reading that the pages go too.
#[must_use]
pub const fn bookmark_delete_button() -> &'static str {
    "Remove"
}

/// **The subtree warning, said before the press.**
#[must_use]
pub fn bookmark_delete_takes_subtree(descendants: usize) -> String {
    if descendants == 1 {
        "Removing this also removes the 1 bookmark filed under it.".to_owned()
    } else {
        format!("Removing this also removes the {descendants} bookmarks filed under it.")
    }
}

/// The reassurance that goes with it, and it is a fact rather than comfort.
#[must_use]
pub const fn bookmark_delete_keeps_pages() -> &'static str {
    "The pages themselves are not touched — only the way of jumping to them."
}

/// **What was actually removed**, reported after the fact from the count the
/// engine returned.
#[must_use]
pub fn bookmark_deleted(removed: usize) -> String {
    if removed <= 1 {
        "Bookmark removed.".to_owned()
    } else {
        format!(
            "Bookmark removed, along with the {} filed under it. Undo puts them all back.",
            removed - 1
        )
    }
}

/// Why the Rename button is not offered for a blank name.
#[must_use]
pub const fn bookmark_rename_needs_a_title() -> &'static str {
    "A bookmark needs a name. One with a blank title still appears in the \
     list, as a blank row nothing distinguishes."
}

/// An outline item with no title of its own.
#[must_use]
pub fn bookmark_untitled() -> &'static str {
    "(untitled)"
}

/// Tooltip on a bookmark row, naming where it goes.
#[must_use]
pub fn bookmark_row_tooltip(page_number: usize) -> String {
    format!("Go to page {page_number}.")
}

/// A heading bookmark: no destination, by design.
#[must_use]
pub fn bookmark_row_heading_tooltip() -> &'static str {
    "A heading. It groups the bookmarks beneath it and does not point at a page of its own."
}

/// Tooltip on a bookmark that points nowhere pdfcer can resolve.
#[must_use]
pub fn bookmark_row_unresolved_tooltip() -> &'static str {
    "This bookmark points somewhere pdfcer could not resolve — it may use a destination form pdfcer does not read yet, or name a page that is not in this document."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The delete disclosure speaks about the SAME quantity, before and
    /// after the press — and the two sentences count differently to do it.**
    #[test]
    fn the_delete_promise_and_the_delete_report_name_the_same_quantity() {
        let under = 11;
        let promised = bookmark_delete_takes_subtree(under);
        assert!(promised.contains("11"), "{promised}");

        // What the engine returns for that same removal: the subtree plus the
        // clicked item.
        let reported = bookmark_deleted(under + 1);
        assert!(
            reported.contains("11"),
            "the report must name the same 11, not the 12 the engine counted: {reported}"
        );
        assert!(
            !reported.contains("12"),
            "the inclusive count must not leak into the sentence: {reported}"
        );
    }

    /// **A leaf reports a removal without a subtree clause.**
    #[test]
    fn a_leaf_removal_says_nothing_about_a_subtree() {
        let leaf = bookmark_deleted(1);
        assert!(!leaf.contains('0'), "{leaf}");
        assert!(!leaf.contains("along with"), "{leaf}");
        assert_ne!(leaf, bookmark_deleted(2));
        // Defensive: a refusal cannot reach this function, but a future verb
        // that reports zero removals must not produce "the -1 filed under it".
        assert_eq!(bookmark_deleted(0), leaf);
    }

    /// **The removal disclosure names the undo**, because that is what
    /// stands in for the confirmation dialog this surface deliberately does
    /// not show.
    #[test]
    fn the_removal_disclosure_names_the_way_back() {
        let said = bookmark_deleted(12);
        assert!(said.to_lowercase().contains("undo"), "{said}");
    }

    /// **The subtree warning is singular for one and plural for the rest.**
    #[test]
    fn the_subtree_warning_agrees_in_number() {
        let one = bookmark_delete_takes_subtree(1);
        assert!(one.contains("1 bookmark "), "{one}");
        assert!(!one.contains("bookmarks"), "{one}");
        assert!(bookmark_delete_takes_subtree(2).contains("2 bookmarks"));
    }

    /// **The pages line says what is NOT being removed.**
    #[test]
    fn the_pages_line_names_the_pages() {
        let said = bookmark_delete_keeps_pages();
        assert!(said.contains("pages"), "{said}");
    }

    /// A bookmark's three destination states read as three different things.
    #[test]
    fn the_three_bookmark_states_are_distinguishable() {
        let go = bookmark_row_tooltip(7);
        let heading = bookmark_row_heading_tooltip();
        let unresolved = bookmark_row_unresolved_tooltip();
        assert!(go.contains('7'), "the destination page must be named: {go}");
        assert_ne!(go, heading);
        assert_ne!(heading, unresolved);
        assert_ne!(go, unresolved);
    }

    /// Counted lines say "1 layer", not "1 layers".
    ///
    /// Cheap to get wrong, immediately visible, and the reason both
    /// functions branch rather than appending an `s`.
    #[test]
    fn bookmark_counts_are_singular_at_one() {
        assert!(bookmarks_count(1).starts_with("1 bookmark."));
        assert!(bookmarks_count(0).starts_with("0 bookmarks"));
    }

    /// **The collapsed-destination sentence names the remedy and does not
    /// read as a failure.**
    #[test]
    fn the_collapsed_destination_sentence_matches_the_add_rows_posture() {
        let said = bookmarks::bookmark_move_into_collapsed();
        assert!(said.contains("collapsed"), "{said}");
        assert!(said.contains("triangle"), "the remedy is named: {said}");
        assert!(
            said.contains("in the document"),
            "the move WORKED, and the sentence must not read as a failure: {said}"
        );
        // The add row's sentence, on the same two counts.
        let add = bookmark_add_under_collapsed();
        assert!(add.contains("collapsed"), "{add}");
        assert!(add.contains("still be in the file"), "{add}");
    }
}
