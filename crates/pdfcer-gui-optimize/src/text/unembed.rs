//! # `text::unembed` — this crate's share of the `unembed` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-optimize/text/unembed.md`.

pub use pdfcer_gui_base::text::unembed::*;

/// How many fonts will be removed.
#[must_use]
pub fn will_remove(count: usize) -> String {
    format!("{count} embedded font(s) will be removed:")
}

/// One font that will lose its program.
#[must_use]
pub fn remove_row(face: &str, bytes: usize, freed: bool, renamed: Option<&str>) -> String {
    let mut line = format!("{face} — {}", bytes_phrase(bytes as u64));
    if !freed {
        line.push_str(
            ", which stay in the file: another font that is not being changed uses the same \
             outlines",
        );
    }
    if let Some(new_name) = renamed {
        // The rename is the third of the four invisible consequences. A
        // §9.6.4 subset tag says *"this is part of a face"*, and once the
        // program is gone the claim is false — so the tag comes off and the
        // font's name in the file changes. Nothing on the page shows it, and a
        // tool comparing font names across two revisions will see it.
        line.push_str(&format!(", and it will be renamed to {new_name}"));
    }
    line
}

/// The heading over the fonts that will not be removed.
#[must_use]
pub fn cannot_remove(count: usize) -> String {
    format!("{count} embedded font(s) will be left alone:")
}

/// Why the Remove button is dead.
#[must_use]
pub const fn nothing_to_remove() -> &'static str {
    "None of these fonts can be removed. Each one below says why."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A shared program is disclosed on the row.**
    ///
    /// The case an operator cannot infer: the font is unembedded, the bytes
    /// stay, and from outside that looks like the removal not working.
    #[test]
    fn a_shared_program_says_the_bytes_stay() {
        let freed = remove_row("ArialMT", 400_000, true, None);
        let shared = remove_row("ArialMT", 400_000, false, None);
        assert!(!freed.contains("stay in the file"), "{freed}");
        assert!(shared.contains("stay in the file"), "{shared}");
    }

    /// **A rename is disclosed and only when there is one.**
    #[test]
    fn a_rename_is_named() {
        let plain = remove_row("ABCDEF+ArialMT", 1000, true, None);
        let renamed = remove_row("ABCDEF+ArialMT", 1000, true, Some("ArialMT"));
        assert!(!plain.contains("renamed"), "{plain}");
        assert!(renamed.contains("renamed to ArialMT"), "{renamed}");
    }
}
