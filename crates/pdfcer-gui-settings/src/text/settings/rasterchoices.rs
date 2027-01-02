//! # `text::settings::rasterchoices` — the words of the drawing choices
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/text/settings/rasterchoices.md`.

/// One answer: the value the settings file holds, whether it is what applies
/// with nothing chosen, its label and its note.
pub type RasterAnswer = (&'static str, bool, &'static str, &'static str);

/// The page's heading in the list.
#[must_use]
pub const fn group_raster() -> &'static str {
    "How pages are drawn"
}

/// What changing any of the four affects.
#[must_use]
pub const fn raster_radius() -> &'static str {
    "Affects what is drawn, printed as a picture and exported as a picture. Does not change the file."
}

/// The first question.
#[must_use]
pub const fn picture_edges_title() -> &'static str {
    "Edges of pictures"
}

/// What happens if you never touch it.
#[must_use]
pub const fn picture_edges_silence() -> &'static str {
    "A picture rarely starts and ends exactly on a pixel of your screen, and the file does not say what to do about it. Normally pdfcer squares each picture to whole pixels."
}

/// The first question's answers.
#[must_use]
pub const fn picture_edges() -> [RasterAnswer; 2] {
    [
        (
            "snapped", // ui-text-exempt: a settings-file value, never displayed
            true,
            "Square to whole pixels (normal)",
            "Edges are sharp, pictures laid side by side meet without a seam, and a very thin picture never disappears.",
        ),
        (
            "antialiased", // ui-text-exempt: a settings-file value, never displayed
            false,
            "Blend the edges",
            "Edges fall exactly where the file puts them and are softened. A faint seam can show between pictures laid side by side, and a very thin picture can fade.",
        ),
    ]
}

/// The second question.
#[must_use]
pub const fn thin_letters_title() -> &'static str {
    "Thin outlines on letters"
}

/// What happens if you never touch it.
#[must_use]
pub const fn thin_letters_silence() -> &'static str {
    "Some files draw a hairline around each letter to make it bolder. Normally pdfcer draws that line at its real width, however thin."
}

/// The second question's answers.
#[must_use]
pub const fn thin_letters() -> [RasterAnswer; 2] {
    [
        (
            "true_width", // ui-text-exempt: a settings-file value, never displayed
            true,
            "At their real width (normal)",
            "Small text keeps its weight when you zoom out.",
        ),
        (
            "one_pixel_floor", // ui-text-exempt: a settings-file value, never displayed
            false,
            "At least one pixel wide",
            "The outline always shows, but small outlined text looks heavier and its openings can fill in.",
        ),
    ]
}

/// The third question.
#[must_use]
pub const fn tiny_shapes_title() -> &'static str {
    "Shapes smaller than a pixel"
}

/// What happens if you never touch it.
#[must_use]
pub const fn tiny_shapes_silence() -> &'static str {
    "A filled shape can be thinner than one pixel, such as a ruled line drawn as a narrow box. Normally pdfcer paints every pixel it touches, so it never disappears."
}

/// The third question's answers.
#[must_use]
pub const fn tiny_shapes() -> [RasterAnswer; 2] {
    [
        (
            "touched", // ui-text-exempt: a settings-file value, never displayed
            true,
            "Always show them (normal)",
            "Every pixel the shape touches is painted in full, so a fine line stays visible at any zoom.",
        ),
        (
            "coverage", // ui-text-exempt: a settings-file value, never displayed
            false,
            "Fade them by size",
            "Each pixel is tinted by how much of it the shape covers. Dense fine detail looks lighter, and a very thin line can almost vanish.",
        ),
    ]
}

/// The fourth question.
#[must_use]
pub const fn letter_shapes_title() -> &'static str {
    "How letters are drawn"
}

/// What happens if you never touch it.
#[must_use]
pub const fn letter_shapes_silence() -> &'static str {
    "Drawing each letter once and reusing it is faster, and places it to the nearest quarter of a pixel. Normally pdfcer does that on screen, and draws every letter from its exact outline when it prints or exports a picture."
}

/// The fourth question's answers.
#[must_use]
pub const fn letter_shapes() -> [RasterAnswer; 4] {
    [
        (
            "default", // ui-text-exempt: a settings-file value, never displayed
            true,
            "Quick on screen, exact in prints and exports (normal)",
            "The best choice for nearly everyone.",
        ),
        (
            "exact", // ui-text-exempt: a settings-file value, never displayed
            false,
            "Exact everywhere",
            "Every letter is drawn from its outline, in its exact place. Pages full of text take longer to appear.",
        ),
        (
            "area", // ui-text-exempt: a settings-file value, never displayed
            false,
            "Quick everywhere",
            "Prints and exported pictures use the same reused letters as the screen.",
        ),
        (
            "fast", // ui-text-exempt: a settings-file value, never displayed
            false,
            "Quick everywhere, with coarser shading",
            "As above, with the edges of each letter shaded by sampling instead of by exact measure. Try it if letters look different from another version of pdfcer.",
        ),
    ]
}
