//! # `text::embed` — this crate's share of the `embed` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-optimize/text/embed.md`.

pub use pdfcer_gui_base::text::embed::*;

/// How many fonts will be embedded, and from where.
#[must_use]
pub fn will_embed(count: usize) -> String {
    format!("{count} font(s) will be embedded:")
}

/// One font that will be embedded, and where it comes from.
#[must_use]
pub fn embed_row(face: &str, source: &str, matched: pdfcer_gui_base::fontlibrary::Match) -> String {
    use pdfcer_gui_base::fontlibrary::Match;
    match matched {
        Match::Exact => format!("{face} — from {source}"),
        // The weaker file match, said plainly. A stem match is this shell
        // deciding that a file called `Helv.ttf` is the face the document calls
        // `Helvetica` — an inference, and Rule 4's surviving half says an
        // inference the operator cannot see owes them a report.
        Match::Stem => {
            format!("{face} — from {source}, matched on the file's name rather than the font's")
        }
        // A documented family equivalence, and the sentence says the
        // letterforms differ. `Helvetica` → `Arial` is metric-compatible by
        // design and the advances come from `/Widths` regardless, so the page
        // does not reflow — what changes is the shape of every letter, which is
        // exactly the part a screenshot would not tell them either.
        Match::Alias => format!(
            "{face} — from {source}, a different face of the same metrics. The letters \
             will look different."
        ),
        // The loud one, and O47's answer was "always, DISCLOSED LOUDLY".
        // It says three things in order: that nothing of theirs answered, that
        // pdfcer supplied one of its own, and that the result is a stand-in.
        // Dropping any of the three leaves a row that reads like the others.
        Match::Bundled => format!(
            "{face} — none of your fonts matched, so pdfcer used {source}. It is a \
             stand-in, not the font the document asks for."
        ),
    }
}

/// The heading over the fonts that cannot be embedded.
#[must_use]
pub fn cannot_embed(count: usize) -> String {
    format!("{count} font(s) cannot be embedded:")
}

/// The heading over names that matched nothing at all.
#[must_use]
pub fn own_fonts_offer(faces: &[String]) -> String {
    format!(
        "pdfcer carries its own copy of {}: {}.",
        if faces.len() == 1 {
            "one font this document is missing".to_owned()
        } else {
            format!("{} of the fonts this document is missing", faces.len())
        },
        faces.join(", ")
    )
}

/// **What using them costs, in his terms** — the two things the list does not
/// say.
#[must_use]
pub const fn own_fonts_consequence() -> &'static str {
    "Those letters will look different on the screen of whoever you send this to. pdfcer's \
     copies also come with a licence that asks to be credited wherever the file goes, which \
     is why this is your choice and not something pdfcer does on its own."
}

/// The checkbox itself.
#[must_use]
pub const fn own_fonts_checkbox() -> &'static str {
    "Use pdfcer's own copies where none of yours match"
}

/// The button that performs the embed.
#[must_use]
pub const fn embed_button() -> &'static str {
    "Embed"
}

/// The most the file can grow by, in the operator's units.
#[must_use]
pub fn size_ceiling(bytes: u64) -> String {
    let mib = bytes as f64 / (1024.0 * 1024.0);
    if mib >= 0.1 {
        format!("This will add at most {mib:.1} MB to the file.")
    } else {
        let kib = bytes as f64 / 1024.0;
        format!("This will add at most {kib:.0} KB to the file.")
    }
}

/// The same sentence when some of those fonts are **not** listed below.
#[must_use]
pub fn still_missing_partly_unexplained(count: usize, unexplained: usize) -> String {
    format!(
        "{count} font(s) will still have no program afterwards, and {unexplained} of them are not \
         listed below — they were not part of this request."
    )
}

/// Why the Embed button is dead.
#[must_use]
pub const fn nothing_to_embed() -> &'static str {
    "None of these fonts can be embedded. Each one below says what stopped it."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The offer names the fonts**, and does not merely count them.
    #[test]
    fn the_offer_names_every_font_it_would_stand_in_for() {
        let faces = vec![
            "Helvetica".to_owned(),
            "Helvetica-Bold".to_owned(),
            "Times-Roman".to_owned(),
        ];
        let line = own_fonts_offer(&faces);
        for face in &faces {
            assert!(
                line.contains(face.as_str()),
                "the offer must name {face}, and it said: {line}"
            );
        }
    }

    /// **The consequence states BOTH costs**, and the licence is the one that
    /// gets forgotten.
    #[test]
    fn the_consequence_states_the_look_and_the_licence() {
        let line = own_fonts_consequence();
        assert!(
            line.contains("look different"),
            "the letters change on the recipient's screen, and it must say so: {line}"
        );
        assert!(
            line.contains("licence"),
            "embedding pdfcer's own face carries its licence into a file the operator sends \
             out, and that is the half that binds him rather than his reader: {line}"
        );
    }

    /// **The size is stated as a CEILING, in both branches.**
    #[test]
    fn the_size_is_a_bound_and_never_a_prediction() {
        for bytes in [512_u64, 40_000, 3_000_000] {
            let line = size_ceiling(bytes);
            assert!(line.contains("at most"), "{line}");
        }
    }

    /// **Each of the four rungs reads as a different sentence, and the
    /// bundled one is the loudest.**
    #[test]
    fn every_rung_says_something_different_and_bundled_says_the_most() {
        use pdfcer_gui_base::fontlibrary::Match;
        let exact = embed_row("ArialMT", "C:/f/Arial.ttf", Match::Exact);
        let stem = embed_row("Helvetica", "C:/f/Helv.ttf", Match::Stem);
        let alias = embed_row("Helvetica", "C:/f/Arial.ttf", Match::Alias);
        let bundled = embed_row(
            "Helvetica",
            "pdfcer's own copy of FoxitSans",
            Match::Bundled,
        );

        assert!(!exact.contains("matched on"), "{exact}");
        assert!(!exact.contains("look different"), "{exact}");
        assert!(stem.contains("matched on the file's name"), "{stem}");
        assert!(alias.contains("look different"), "{alias}");

        // The three clauses the loud row must carry, asserted one at a time
        // so a rewrite that drops one fails naming which.
        assert!(
            bundled.contains("none of your fonts matched"),
            "it does not say nothing of theirs answered: {bundled}"
        );
        assert!(
            bundled.contains("pdfcer used"),
            "it does not say pdfcer supplied one: {bundled}"
        );
        assert!(
            bundled.contains("stand-in"),
            "it does not say the result is a stand-in: {bundled}"
        );

        // Four rungs, four distinct sentences.
        let all = [&exact, &stem, &alias, &bundled];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "two rungs render identically");
            }
        }
    }
}
