//! # `text::panels` — the Layers panel's wording, over the shared panel catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-layers/text/panels/mod.md`.

pub use pdfcer_gui_base::text::panels::*;

/// What Properties and Move to layer say when the selection changes layer.
pub mod layerassign;

/// What the Layers panel says when it creates, renames, moves, merges or
/// deletes a layer or folder.
pub mod layeredit;

/// **The Layers panel's search field**, and the two lines that describe
/// what it did to the list. Its own module because these four are the only
/// strings here that describe a FILTER'S EFFECT on a list, and the wording
/// rules for that job are written down with them.
pub mod layersearch;

pub mod drawlayer;

/// Shown when the document declares no optional content at all.
///
/// Distinct from "no layers I could read": most PDFs simply have none, and
/// saying so plainly stops an operator hunting for a panel fault.
#[must_use]
pub fn layers_none() -> &'static str {
    "This document has no layers."
}

/// Count above the list.
#[must_use]
pub fn layers_count(total: usize) -> String {
    if total == 1 {
        "1 layer.".to_owned()
    } else {
        format!("{total} layers.")
    }
}

/// How many layers currently differ from the document's own configuration.
#[must_use]
pub fn layers_overridden(n: usize) -> String {
    if n == 1 {
        "1 layer differs from the document.".to_owned()
    } else {
        format!("{n} layers differ from the document.")
    }
}

/// Label on the control that drops the operator's layer changes.
#[must_use]
pub fn layers_reset_label() -> &'static str {
    "Reset"
}

/// Tooltip on that control.
#[must_use]
pub fn layers_reset_tooltip() -> &'static str {
    "Go back to the layer states the document itself specifies. This shows hidden layers as hidden again."
}

/// Tooltip on a layer's visibility control.
#[must_use]
pub fn layer_toggle_tooltip() -> &'static str {
    "Show or hide this layer on screen. The document is not changed."
}

/// Tooltip on a layer whose state the operator has changed.
#[must_use]
pub fn layer_overridden_tooltip(document_wanted_visible: bool) -> &'static str {
    if document_wanted_visible {
        "You have hidden this layer. The document shows it."
    } else {
        "You have shown this layer. The document hides it."
    }
}

/// Some layers' states are managed automatically (§8.11.4.4).
#[must_use]
pub fn layers_auto_managed(n: usize) -> String {
    if n == 1 {
        "1 layer switches itself on or off as you zoom. The state shown here is the one the document opens in.".to_owned()
    } else {
        format!(
            "{n} layers switch themselves on or off as you zoom. The states shown here are the ones the document opens in."
        )
    }
}

/// Tooltip on a layer whose `/Intent` excludes viewing (§8.11.2.3).
#[must_use]
pub fn layer_design_intent_tooltip() -> &'static str {
    "This layer is marked for design use, not viewing, so the document's own on or off setting for it does not affect what is drawn. Switching it here does: your choice replaces the document's whole layer configuration for as long as this document is open."
}

/// Text marker for a layer drawn by default. TEXT, never colour alone.
#[must_use]
pub fn layer_visible_marker() -> &'static str {
    "shown"
}

/// Text marker for a layer hidden by default.
#[must_use]
pub fn layer_hidden_marker() -> &'static str {
    "hidden"
}

/// Tooltip on a locked layer.
#[must_use]
pub fn layer_locked_tooltip() -> &'static str {
    "The document marks this layer locked, so a viewer should not offer to switch it. It is an interface lock, not a guarantee — the document's own scripts can still change it."
}

/// Tooltip on a layer that content references but the default configuration
/// never registered.
#[must_use]
pub fn layer_unregistered_tooltip() -> &'static str {
    "Page content uses this layer, but the document never listed it in its layer configuration. Some readers will not show it in their own layer panel at all."
}

/// Tooltip on a layer in a radio-button group.
#[must_use]
pub fn layer_radio_tooltip() -> &'static str {
    "One of a group where switching this layer on switches the others off."
}

/// Tooltip on a radio-group member whose group also contains a locked layer.
#[must_use]
pub fn layer_radio_locked_sibling_tooltip() -> &'static str {
    "Another layer in this group is locked, so pdfcer will not switch it off for you. Switching this layer on can leave two of the group showing at once, which the document says should not happen."
}

/// The collapsed footer holding every control that changes the layers.
#[must_use]
pub fn layers_tools() -> &'static str {
    "Add and edit layers"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Reset says what it returns TO, not merely that it resets.**
    #[test]
    fn the_reset_control_names_what_it_returns_to() {
        let label = layers_reset_label();
        assert!(!label.trim().is_empty());
        assert!(
            !label.ends_with('.'),
            "a label is a name and takes no trailing period: {label}"
        );

        let tip = layers_reset_tooltip();
        assert!(
            tip.contains("the document"),
            "reset must name the state it returns to, or it reads as 'turn \
             everything on': {tip}"
        );
        assert!(
            tip.contains("hidden"),
            "the tooltip has to say that hidden layers go back to hidden — that \
             is the half an operator would otherwise get wrong: {tip}"
        );
    }

    /// **The overridden count is a count of layers, and it is singular at
    /// one.**
    #[test]
    fn the_overridden_count_agrees_with_itself_about_number() {
        assert!(
            layers_overridden(1).starts_with("1 layer "),
            "{}",
            layers_overridden(1)
        );
        assert!(
            layers_overridden(3).starts_with("3 layers "),
            "{}",
            layers_overridden(3)
        );
        for n in [1_usize, 3] {
            assert!(
                layers_overridden(n).contains("the document"),
                "the count is only meaningful against what it differs FROM: {}",
                layers_overridden(n)
            );
        }
    }

    /// **The two override tooltips name the document's own state, and say
    /// opposite things.**
    #[test]
    fn an_overridden_layer_says_which_way_the_document_asked() {
        let doc_shows = layer_overridden_tooltip(true);
        let doc_hides = layer_overridden_tooltip(false);
        assert_ne!(doc_shows, doc_hides);
        assert!(doc_shows.contains("hidden"), "{doc_shows}");
        assert!(doc_hides.contains("shown"), "{doc_hides}");
    }

    /// Counted lines say "1 layer", not "1 layers".
    ///
    /// Cheap to get wrong, immediately visible, and the reason both
    /// functions branch rather than appending an `s`.
    #[test]
    fn counted_lines_are_singular_at_one() {
        assert!(layers_count(1).starts_with("1 layer."));
        assert!(layers_count(2).starts_with("2 layers"));
        assert!(layers_auto_managed(1).starts_with("1 layer switches"));
        assert!(layers_auto_managed(3).starts_with("3 layers switch"));
    }
}

/// **Every sentence pdfcer says about which layer a selection is on** — the
/// panel's long form and the status bar's short clause, generated from one
/// `crate::layermembership::Membership` so the two surfaces cannot
/// drift. Its own module under R2 and under `DEFECTS.md` D5; the module header
/// argues the seam.
pub mod layers;
