//! # `prefs::file` — the on-disk format
//!
//!
//! ## Why these two and not some other seam
//!
//! [`Prefs::parse`] and [`Prefs::write_to_string`] are **two spellings of one
//! vocabulary**. Every key exists twice: once as an arm of the parser's match
//! and once as a `push_str` in the writer, and the pair has to agree about the
//! key's name, its spelling of each value, and its default. The crate already
//! treats them as one subject — `the_writer_emits_no_key_the_parser_rejects`
//! and `every_preference_round_trips_through_the_file` each assert a property
//! of the *pair*, not of either half — so the file boundary now says what the
//! tests already said.
//!
//! The practical consequence, and the reason to prefer this seam over "move
//! the writer only": **adding a preference is one edit to one file.** A split
//! that put the two halves in different files would make the commonest change
//! to this module a two-file change, and a two-file change is how a writer
//! comes to emit a key its own parser rejects.
//!
//! ## What stayed in `mod.rs`
//!
//! The [`Prefs`](super::Prefs) struct itself, its `Default`, the nested
//! preference groups, [`PrefNote`](super::PrefNote), `load`, `save` and
//! `ViewState::seed_from_prefs`. Those are the *model* and the *lifecycle*; this file is only
//! the transcription between the model and a text file.
//!
//! A second inherent `impl Prefs` block here is legal because this module is
//! in the same crate as the type — the methods are the same public API at the
//! same paths they were at before the split, and no caller changed.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/file.md`.

use super::*;

impl Prefs {
    /// Parse, with per-key recovery.
    #[must_use]
    pub fn parse(text: &str) -> (Self, Vec<PrefNote>) {
        let mut prefs = Self::default();
        let mut notes = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, value)) = trimmed.split_once('=') else {
                notes.push(PrefNote::Malformed { line });
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if key.is_empty() {
                notes.push(PrefNote::Malformed { line });
                continue;
            }
            match key {
                // ui-text-exempt: a file KEY, parsed out of preferences.txt.
                "page_cache" => match PageCache::from_key(value) {
                    Some(c) => prefs.page_cache = c,
                    None => notes.push(PrefNote::BadValue {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    }),
                },
                "render_quality" => match RenderQuality::from_key(value) {
                    Some(q) => prefs.render_quality = q,
                    None => notes.push(PrefNote::BadValue {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    }),
                },
                // ui-text-exempt: a file KEY, parsed out of preferences.txt.
                //
                // A value this build cannot read falls back to the shipped
                // answer for this key alone and is reported — which matters
                // more here than on any other key in this file, because the
                // shipped answer is the middle of three and a typo therefore
                // cannot widen a redaction to the destructive end of the scale.
                "redaction_reach" => match RedactionReach::from_key(value) {
                    Some(reach) => prefs.redaction_reach = reach,
                    None => notes.push(PrefNote::BadValue {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    }),
                },
                // ui-text-exempt: a file KEY, matched literally.
                //
                // Taken verbatim, with no validation against the engine's
                // standard list. A hand-edited or newer-pdfcer id that this
                // build does not know is not an error: `preset::live_choice`
                // asks `still_holds`, which answers `false` for an unknown id
                // and falls back to the derived reading. Rejecting it here
                // would turn "a standard this build has not heard of" into a
                // parse note, which is the wrong report — nothing is wrong with
                // the file.
                //
                // Empty means "none chosen", so a file written by a build that
                // had no choice to record round-trips to `None` rather than to
                // `Some("")`.
                "chosen_standard" => {
                    prefs.chosen_standard =
                        (!value.trim().is_empty()).then(|| value.trim().to_owned());
                }
                // ui-text-exempt: a file KEY, matched literally.
                // Trimmed, and an all-whitespace value is the same as
                // absent: a name of three spaces would write a `/T` that
                // renders as an empty author column in every reviewer UI,
                // which is worse than no key at all because it claims one.
                "author_name" => prefs.author_name = value.trim().to_owned(),
                _ => fileread::parse_keys_2(&mut prefs, key, value, line, &mut notes),
            }
        }
        (prefs, notes)
    }

    /// The file's whole text.
    #[must_use]
    pub fn write_to_string(&self) -> String {
        let mut out = String::new();
        self.write_part_1(&mut out);
        self.write_part_2(&mut out);
        self.write_part_3(&mut out);
        self.write_part_4(&mut out);
        self.write_part_5(&mut out);
        self.write_part_6(&mut out);
        self.write_part_7(&mut out);
        self.write_part_8(&mut out);

        out
    }
}
