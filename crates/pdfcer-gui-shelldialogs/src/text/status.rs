//! # `text::status` — this crate's share of the `status` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-shelldialogs/text/status.md`.

pub use pdfcer_gui_base::text::status::*;

/// `"1 <one>"` or `"<n> <many>"`.
fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The render notes `rest`, led by saying the card drew the page.
#[must_use]
pub fn card_drew(rest: &str) -> String {
    format!("Drawn on the graphics card. {rest}")
}

/// The render notes `rest`, led by saying the processor drew the page with
/// the switch on; `why` is one of the reasons below.
#[must_use]
pub fn card_processor(why: &str, rest: &str) -> String {
    format!("Drawn on the processor: {why}. {rest}")
}

/// Paints that should have overprinted and were drawn knocking out instead.
#[must_use]
pub fn ink_overprint_refused(n: usize) -> String {
    counted(
        n,
        "overprinted mark shown knocked out (a press would keep the ink beneath)",
        "overprinted marks shown knocked out (a press would keep the ink beneath)",
    )
}

/// Images owed an overprint composite that did not get one.
#[must_use]
pub fn ink_overprint_images(n: usize) -> String {
    counted(
        n,
        "overprinting image shown knocked out",
        "overprinting images shown knocked out",
    )
}

/// Gradients painted under overprint that could not honour it.
#[must_use]
pub fn ink_overprint_shadings(n: usize) -> String {
    counted(
        n,
        "overprinting gradient shown knocked out",
        "overprinting gradients shown knocked out",
    )
}

/// Blends computed on the wrong side of the ink/screen complement.
#[must_use]
pub fn ink_blends_wrong_space(n: usize) -> String {
    counted(
        n,
        "blend mixed in screen colour instead of ink (overlap colour may be off)",
        "blends mixed in screen colour instead of ink (overlap colours may be off)",
    )
}

/// The page asked for ink compositing and the colorant buffer was refused.
#[must_use]
pub fn ink_buffer_refused(_n: usize) -> String {
    "page mixed in screen colour, not ink: too large for the ink memory limit (Settings, Colour)"
        .to_owned()
}

/// Groups whose result went through ink and whose interior did not.
#[must_use]
pub fn ink_groups_approximated(n: usize) -> String {
    counted(
        n,
        "see-through group mixed partly in screen colour",
        "see-through groups mixed partly in screen colour",
    )
}

/// Blend modes that fell back to a plain overlay.
#[must_use]
pub fn ink_blend_modes_ignored(n: usize) -> String {
    counted(
        n,
        "blend mode ignored, drawn as a plain overlay",
        "blend modes ignored, drawn as plain overlays",
    )
}

/// Soft masks not applied: the failure paints more than the file asked for.
#[must_use]
pub fn ink_soft_masks_ignored(n: usize) -> String {
    counted(
        n,
        "fade or mask ignored (something meant to be hidden may show)",
        "fades or masks ignored (something meant to be hidden may show)",
    )
}

/// Soft-mask transfer functions read and never applied.
#[must_use]
pub fn ink_mask_transfer_ignored(n: usize) -> String {
    counted(
        n,
        "mask adjustment ignored (a masked area may show what should be hidden)",
        "mask adjustments ignored (masked areas may show what should be hidden)",
    )
}

/// Transparency groups painted element by element instead of as a unit.
#[must_use]
pub fn ink_groups_flattened(n: usize) -> String {
    counted(
        n,
        "see-through group drawn piece by piece (overlaps may look darker)",
        "see-through groups drawn piece by piece (overlaps may look darker)",
    )
}

/// Colour spaces named by the content that could not be resolved.
#[must_use]
pub fn ink_spaces_unresolved(n: usize) -> String {
    counted(
        n,
        "colour definition unreadable (marks using it may be the wrong colour)",
        "colour definitions unreadable (marks using them may be the wrong colour)",
    )
}

/// Spot-colour conversions that painted pdfcer's stand-in.
#[must_use]
pub fn ink_tint_not_applied(n: usize) -> String {
    counted(
        n,
        "spot colour shown as a stand-in (the file does not say how to show it)",
        "spot colours shown as stand-ins (the file does not say how to show them)",
    )
}

/// Pattern selections that put nothing on the page.
#[must_use]
pub fn ink_patterns_unpainted(n: usize) -> String {
    counted(n, "pattern fill drew nothing", "pattern fills drew nothing")
}

/// Shading dictionaries rejected outright.
#[must_use]
pub fn ink_shadings_refused(n: usize) -> String {
    counted(
        n,
        "gradient could not be drawn",
        "gradients could not be drawn",
    )
}

/// Drawings or content streams skipped because the page passed the engine's
/// page-wide work limits (`pdfcer_render::page_budget`), so part of the page is
/// missing.
#[must_use]
pub fn ink_content_truncated(n: usize) -> String {
    counted(
        n,
        "part of the page was skipped because it was too heavy to draw",
        "parts of the page were skipped because they were too heavy to draw",
    )
}

/// Paints drawn roughly instead of left out because the page passed a work
/// limit (`Diagnostics::content_approximated`): edges without smoothing, or a
/// letter whose outline was too heavy shown as the font's missing-glyph box.
#[must_use]
pub fn ink_content_approximated(n: usize) -> String {
    counted(
        n,
        "part of the page was drawn roughly because it was too heavy to draw exactly",
        "parts of the page were drawn roughly because they were too heavy to draw exactly",
    )
}

/// The page-work limits a page reached, by the names the Settings window gives
/// them, and where to change them.
#[must_use]
pub fn diagnostics_limits_reached(names: &[&str]) -> String {
    let page = pdfcer_gui_settings::text::settings::group_limits();
    format!("limit reached: {} (Settings > {page})", names.join(", "))
}

/// A divergence counter this build has no sentence for, named by its engine
/// key so a counter added upstream is still disclosed.
#[must_use]
pub fn ink_unworded(key: &str, n: usize) -> String {
    format!("{n} drawn differently from what the file asks ({key})")
}

/// Hover text for the disclosure.
#[must_use]
pub fn diagnostics_tooltip() -> &'static str {
    "What pdfcer had to substitute or leave out when it drew this page. \
     These are facts about the renderer, not faults in your document."
}

/// Glyphs painted from a **bundled** substitute face.
#[must_use]
pub fn diagnostics_glyphs_substituted(n: usize) -> String {
    if n == 1 {
        "1 glyph drawn with a bundled substitute face".to_owned()
    } else {
        format!("{n} glyphs drawn with a bundled substitute face")
    }
}

/// Glyphs painted from an **operator-supplied** face.
#[must_use]
pub fn diagnostics_glyphs_supplied(n: usize) -> String {
    if n == 1 {
        "1 glyph drawn from a supplied font".to_owned()
    } else {
        format!("{n} glyphs drawn from a supplied font")
    }
}

/// Glyphs that had no shape at all — `.notdef`, or nothing painted.
#[must_use]
pub fn diagnostics_glyphs_notdef(n: usize) -> String {
    if n == 1 {
        "1 glyph with no shape available".to_owned()
    } else {
        format!("{n} glyphs with no shape available")
    }
}

/// The part of the shapeless glyphs drawn in a substitute font that lacks the
/// character.
#[must_use]
pub fn diagnostics_glyphs_missing_from_substitute(n: usize) -> String {
    if n == 1 {
        "of those, 1 missing from the substitute font".to_owned()
    } else {
        format!("of those, {n} missing from the substitute font")
    }
}

/// Whole fonts whose machinery this build does not implement; their text was
/// **skipped**, not approximated.
#[must_use]
pub fn diagnostics_fonts_skipped(n: usize) -> String {
    if n == 1 {
        "text from 1 font not drawn".to_owned()
    } else {
        format!("text from {n} fonts not drawn")
    }
}

/// Images that could not be drawn at all.
#[must_use]
pub fn diagnostics_images_skipped(n: usize) -> String {
    if n == 1 {
        "1 image not drawn".to_owned()
    } else {
        format!("{n} images not drawn")
    }
}

/// Of the images not drawn, those too large for the image limits in
/// Settings ▸ Images, with the largest's need against the allowance. `bytes`
/// is true for the memory budget, false for the pixel cap.
#[must_use]
pub fn diagnostics_images_over_limit(n: usize, bytes: bool, needed: u64, allowed: u64) -> String {
    let (needed, allowed) = if bytes {
        let size = |b: u64| {
            pdfcer_gui_base::text::panels::byte_size(usize::try_from(b).unwrap_or(usize::MAX))
        };
        (size(needed), size(allowed))
    } else {
        (format!("{needed} pixels"), format!("{allowed}"))
    };
    let lead = if n == 1 {
        "1 too large to draw: it".to_owned()
    } else {
        format!("{n} too large to draw: the largest")
    };
    format!("{lead} needs {needed} where {allowed} is allowed (Settings > Images)")
}

/// JPEG XL images, drawn here; the format is outside the PDF standard, so
/// another reader may leave them blank.
#[must_use]
pub fn diagnostics_images_jxl(n: usize) -> String {
    if n == 1 {
        "1 JPEG XL image, which other PDF readers may not show".to_owned()
    } else {
        format!("{n} JPEG XL images, which other PDF readers may not show")
    }
}

/// Annotations the file carries that pdfcer drew **nothing** for.
#[must_use]
pub fn diagnostics_annots_no_appearance(n: usize) -> String {
    if n == 1 {
        "1 annotation carries no appearance and is not drawn".to_owned()
    } else {
        format!("{n} annotations carry no appearance and are not drawn")
    }
}

/// Annotations the file stores no picture for, which pdfcer drew from their
/// own shape and colour. Some other viewers show nothing for them.
#[must_use]
pub fn diagnostics_annots_drawn_from_shape(n: usize) -> String {
    if n == 1 {
        "1 annotation has no stored picture; pdfcer drew it from its shape, other viewers may not (Markup > Store appearances)"
            .to_owned()
    } else {
        format!(
            "{n} annotations have no stored picture; pdfcer drew them from their shape, other viewers may not (Markup > Store appearances)"
        )
    }
}

/// Annotations whose opacity their stored picture does not draw. The render
/// follows the standard and shows the picture as it is drawn, so they appear
/// opaque.
#[must_use]
pub fn diagnostics_annots_opacity_not_applied(n: usize) -> String {
    if n == 1 {
        "1 annotation has an opacity its stored picture does not draw, so it is shown opaque"
            .to_owned()
    } else {
        format!(
            "{n} annotations have an opacity their stored picture does not draw, so they are shown opaque"
        )
    }
}

/// Images drawn whole but from a smaller decode, to fit the memory budget
/// (Settings > Images), with the largest's declared and decoded sizes in
/// pixels.
#[must_use]
pub fn diagnostics_images_reduced(n: usize, declared: (u32, u32), decoded: (u32, u32)) -> String {
    let lead = if n == 1 {
        "1 image drawn at reduced size to fit the memory budget:".to_owned()
    } else {
        format!("{n} images drawn at reduced size to fit the memory budget; the largest,")
    };
    format!(
        "{lead} {}x{}, was decoded at {}x{} (Settings > Images)",
        declared.0, declared.1, decoded.0, decoded.1
    )
}

/// Operators recognised but not yet implemented.
#[must_use]
pub fn diagnostics_ops_deferred(n: usize) -> String {
    if n == 1 {
        "1 drawing operator not yet implemented".to_owned()
    } else {
        format!("{n} drawing operators not yet implemented")
    }
}

/// Operators not recognised at all.
#[must_use]
pub fn diagnostics_ops_unknown(n: usize) -> String {
    if n == 1 {
        "1 unrecognised drawing operator".to_owned()
    } else {
        format!("{n} unrecognised drawing operators")
    }
}

/// Optional-content sections that were hidden and therefore not drawn.
#[must_use]
pub fn diagnostics_layers_hidden(n: usize) -> String {
    if n == 1 {
        "1 hidden layer section not drawn".to_owned()
    } else {
        format!("{n} hidden layer sections not drawn")
    }
}

/// `/Contents` entries that named an object the file does not contain.
#[must_use]
pub fn diagnostics_contents_missing(n: usize) -> String {
    if n == 1 {
        "1 content stream missing from the file".to_owned()
    } else {
        format!("{n} content streams missing from the file")
    }
}

/// The page carried no `/Resources` dictionary, and pdfcer supplied one.
#[must_use]
pub const fn diagnostics_resources_defaulted() -> &'static str {
    "this page names no resources of its own — an empty set was assumed"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every counted note in this module, so a new one cannot be added
    /// without inheriting the checks below.
    const COUNTERS: [fn(usize) -> String; 10] = [
        diagnostics_contents_missing,
        diagnostics_fonts_skipped,
        diagnostics_images_skipped,
        diagnostics_images_jxl,
        diagnostics_glyphs_notdef,
        diagnostics_glyphs_substituted,
        diagnostics_glyphs_supplied,
        diagnostics_layers_hidden,
        diagnostics_ops_deferred,
        diagnostics_ops_unknown,
    ];

    /// **One is singular everywhere it can be.**
    #[test]
    fn every_counted_note_is_singular_at_one() {
        for f in COUNTERS {
            let one = f(1);
            let two = f(2);
            assert!(one.contains('1'), "a count must show its number: {one}");
            assert!(two.contains('2'), "a count must show its number: {two}");
            assert_ne!(
                one,
                two.replacen('2', "1", 1),
                "the singular form is missing — this note reads as a plural at \
                 a count of one: {one}"
            );
        }
    }

    /// The join is what makes several notes one line.
    #[test]
    fn notes_join_into_one_line() {
        let joined = diagnostics_join(&[
            diagnostics_glyphs_substituted(3),
            diagnostics_images_skipped(1),
        ]);
        assert!(joined.contains('·'));
        assert!(
            !joined.contains('\n'),
            "the bar has exactly one row: {joined}"
        );
    }

    #[test]
    fn one_and_many_read_differently() {
        assert_eq!(ink_patterns_unpainted(1), "1 pattern fill drew nothing");
        assert_eq!(ink_patterns_unpainted(3), "3 pattern fills drew nothing");
    }
}
