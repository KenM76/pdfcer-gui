//! # `text::grouping` — this crate's `grouping` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/text/grouping.md`.

pub use pdfcer_gui_base::text::grouping::*;

/// **The group took the depth of its front-most member**, so a member that was
/// behind an unselected object in between now draws over it. Owed only when
/// the members were not next to each other in paint order.
#[must_use]
pub const fn group_gathered_at_the_front() -> &'static str {
    "The group sits where its front-most object was, so any object that was between its \
     members is now drawn under all of them."
}

/// **The drawing's frame was kept as a clip around its pieces.**
#[must_use]
pub const fn ungrouped_keeps_its_frame() -> &'static str {
    "The drawing's frame was kept as a clipping region around its pieces, so they draw exactly \
     as the drawing did."
}

/// **Resources that clashed with the page's took a new name.**
#[must_use]
pub fn ungrouped_renamed(count: usize) -> String {
    if count == 1 {
        "One font or other resource the drawing used shares its name with a different one on \
         this page, so it was given a new name here. Nothing looks different."
            .to_owned()
    } else {
        format!(
            "{count} fonts or other resources the drawing used share their names with different \
             ones on this page, so they were given new names here. Nothing looks different."
        )
    }
}

/// **What other readers do with a markup group**: the comment, author and
/// colour shown for the group are the primary's.
#[must_use]
pub fn markups_grouped(count: usize) -> String {
    format!(
        "{count} markups are now one group. Other PDF readers show the group's comment and \
         author from the markup you selected last; the others keep their own in the file and \
         get them back when ungrouped."
    )
}

/// **Markups and the groups they were in became one group**, the earlier
/// groups recorded so Ungroup puts them back.
#[must_use]
pub const fn markups_merged() -> &'static str {
    "The selected markups and the groups they were in are now one group. Ungroup takes it \
     apart one level and puts those groups back."
}

/// **Group changed nothing**: every selected markup is in one group already.
#[must_use]
pub const fn markups_already_one_group() -> &'static str {
    "The selected markups are already one group. Nothing changed."
}

/// **A group came apart one level**: `restored` earlier groups are back.
#[must_use]
pub fn markups_ungrouped_one_level(restored: usize) -> String {
    if restored == 1 {
        "The group came apart one level: the group it was made from is back. Ungroup again to \
         take that one apart too."
            .to_owned()
    } else {
        format!(
            "The group came apart one level: the {restored} groups it was made from are back. \
             Ungroup again to take those apart too."
        )
    }
}

/// **Parts inside a placed drawing became a group within it.**
#[must_use]
pub fn grouped_in_drawing(members: usize) -> String {
    format!("{members} parts of the placed drawing are now a group inside it.")
}

/// **A group inside a placed drawing was taken apart.**
#[must_use]
pub const fn ungrouped_in_drawing() -> &'static str {
    "The group was taken apart; its parts stay inside the placed drawing that held it."
}

/// **A part's own placed drawing was taken apart onto the page.**
#[must_use]
pub const fn ungrouped_out_of_drawing() -> &'static str {
    "The placed drawing was taken apart; its parts are objects on the page now."
}

/// **A markup group was dissolved**; each member's own comment is in force
/// again.
#[must_use]
pub fn markups_ungrouped(count: usize) -> String {
    if count == 1 {
        "One markup left the group and shows its own comment and author again.".to_owned()
    } else {
        format!("{count} markups left the group and show their own comments and authors again.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Counts read as numbers, and one reads as a word.**
    #[test]
    fn counts_are_worded() {
        assert!(ungrouped_renamed(1).starts_with("One "));
        assert!(ungrouped_renamed(3).starts_with("3 "));
        assert!(markups_ungrouped(1).starts_with("One "));
        assert!(markups_grouped(4).starts_with("4 "));
        assert!(markups_ungrouped_one_level(1).contains("the group it was made from is back"));
        assert!(markups_ungrouped_one_level(2).contains("the 2 groups"));
        assert!(grouped_in_drawing(2).starts_with("2 "));
    }
}
