//! # `text::settings::imagelimits` — the words of the image memory limits
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/text/settings/imagelimits.md`.

/// What it is.
#[must_use]
pub const fn image_limits_title() -> &'static str {
    "A picture missing from the page"
}

/// What happens if you never touch it.
#[must_use]
pub const fn image_limits_silence() -> &'static str {
    "A picture that would need more than half this computer's memory to draw is left out, and the status bar says how much it needed. A page with a picture that large is almost always a damaged or deliberately oversized file."
}

/// What changing it affects.
#[must_use]
pub const fn image_limits_radius() -> &'static str {
    "Affects what is drawn, printed and exported. Does not change the file."
}

/// The memory field's label.
#[must_use]
pub const fn image_memory_label() -> &'static str {
    "Most memory one picture may use"
}

/// The memory field's note.
#[must_use]
pub const fn image_memory_note() -> &'static str {
    "Type `auto` for half this computer's memory, or a size such as `8gib` or `512mb`. Raise it to draw a picture the status bar says was too large; a figure this computer cannot supply can stall or close pdfcer while that picture is drawn."
}

/// The pixel cap's label.
#[must_use]
pub const fn image_pixels_label() -> &'static str {
    "Most pixels one picture may have"
}

/// The pixel cap's note.
#[must_use]
pub const fn image_pixels_note() -> &'static str {
    "Type `off` to let memory alone decide, or a whole number such as `100000000`. A picture with more pixels is left out even when memory would allow it, and the status bar says so."
}
