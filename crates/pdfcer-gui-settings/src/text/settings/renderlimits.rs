//! # `text::settings::renderlimits` — the words of the page-work limits
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/text/settings/renderlimits.md`.

use pdfcer_settings::{LimitSetting, format_limit_setting};

/// The page's heading in the list.
#[must_use]
pub const fn group_limits() -> &'static str {
    "Slow or incomplete pages"
}

/// What it is.
#[must_use]
pub const fn render_limits_title() -> &'static str {
    "How much work one page may take"
}

/// What happens if you never touch it.
#[must_use]
pub const fn render_limits_silence() -> &'static str {
    "pdfcer stops at a set amount of work, so one damaged or enormous page cannot freeze the program or use up the memory. When a page reaches a limit, the part past it is left out or drawn more coarsely, and the notes on what was drawn say so."
}

/// What changing it affects.
#[must_use]
pub const fn render_limits_radius() -> &'static str {
    "Affects what is drawn, printed and exported. Does not change the file."
}

/// The first master choice.
#[must_use]
pub const fn render_limits_keep_label() -> &'static str {
    "Keep the limits"
}

/// The first master choice's note.
#[must_use]
pub const fn render_limits_keep_note() -> &'static str {
    "Each limit below applies. Ordinary documents never reach one. Lower one if a page is too slow; raise one if part of a page is missing."
}

/// The second master choice.
#[must_use]
pub const fn render_limits_lift_label() -> &'static str {
    "Lift every limit"
}

/// The second master choice's note.
#[must_use]
pub const fn render_limits_lift_note() -> &'static str {
    "Draws everything the page asks for, however long it takes. A bad page can then be very slow, or use enough memory to close pdfcer. A value of your own below still applies."
}

/// The reset button.
#[must_use]
pub const fn render_limits_reset() -> &'static str {
    "Put these limits back to normal"
}

/// The reset button's hover.
#[must_use]
pub const fn render_limits_reset_hover() -> &'static str {
    "Returns every limit on this page to pdfcer's own value. Nothing is kept until you save."
}

/// Why the reset button is grey.
#[must_use]
pub const fn render_limits_reset_disabled() -> &'static str {
    "Every limit is already at pdfcer's own value."
}

/// The answer that keeps pdfcer's own value.
#[must_use]
pub fn render_limit_default(amount: &str) -> String {
    format!("Normal ({amount})")
}

/// The same answer while every limit is lifted.
#[must_use]
pub const fn render_limit_lifted() -> &'static str {
    "No limit, from the choice above"
}

/// The answer that takes the operator's value.
#[must_use]
pub const fn render_limit_own() -> &'static str {
    "My own:"
}

/// The answer that lifts one limit.
#[must_use]
pub const fn render_limit_none() -> &'static str {
    "No limit"
}

/// Why that answer is grey.
#[must_use]
pub const fn render_limit_none_disabled() -> &'static str {
    "Every limit is already lifted by the choice at the top of this page."
}

/// Why the value box is grey.
#[must_use]
pub const fn render_limit_field_disabled() -> &'static str {
    "Choose \"My own\" to type a value."
}

/// Shown while the box holds something that is not a value.
#[must_use]
pub const fn render_limit_unparsed() -> &'static str {
    "Not a value yet, so the last one stands. Type a whole number, or for memory a size such as 256 MiB."
}

/// One limit's name, by its store key.
#[must_use]
pub fn render_limit_name(key: &str) -> &'static str {
    match key {
        "max_page_content" => "Drawing instructions read for one page",
        "max_nested_paints" => "Drawings nested inside other drawings",
        "max_coverage" => "Times the page may be painted over",
        "max_tile_copies" => "Copies of a repeating pattern",
        "max_tile_cell_bytes" => "Memory for one pattern tile",
        "max_mesh_records" => "Points read from one colour mesh",
        "max_mesh_triangles" => "Triangles drawn for one colour mesh",
        "max_function_work" => "Work to colour one gradient",
        "max_ps_steps" => "Steps to work out one gradient colour",
        _ => "",
    }
}

/// What happens at one limit, and what raising it costs.
#[must_use]
pub fn render_limit_note(key: &str) -> &'static str {
    match key {
        "max_page_content" => {
            "Past this size the rest of the page is not drawn. Raising it uses more memory."
        }
        "max_nested_paints" => {
            "Past this count, further nested drawings and patterns are left out. Raising it can be slow."
        }
        "max_coverage" => {
            "Past this many full layers, edges lose their smoothing; past twice as many, shapes are left out. Raising it can be slow."
        }
        "max_tile_copies" => {
            "A pattern needing more copies in one direction is not painted. Raising it can be slow."
        }
        "max_tile_cell_bytes" => {
            "A larger tile is drawn less sharply. Raising it uses more memory."
        }
        "max_mesh_records" => {
            "A mesh with more points is cut short or thinned out. Raising it uses more memory."
        }
        "max_mesh_triangles" => {
            "A mesh needing more triangles is drawn more coarsely. Raising it uses more memory."
        }
        "max_function_work" => {
            "A gradient needing more work is drawn in coarser steps. Raising it can be slow."
        }
        "max_ps_steps" => {
            "A gradient needing more steps for one colour is not drawn. Raising it can be slow."
        }
        _ => "",
    }
}

/// A limit's value as the page shows it and as its box reads it back:
/// `512 MiB` for a size, `1,000,000` for a count.
#[must_use]
pub fn render_limit_amount(key: &str, value: u64) -> String {
    let stored = format_limit_setting(key, LimitSetting::At(value));
    for (suffix, unit) in [("gib", "GiB"), ("mib", "MiB")] {
        if let Some(number) = stored.strip_suffix(suffix) {
            return format!("{number} {unit}");
        }
    }
    if is_size(key) {
        return format!("{stored} B");
    }
    let mut out = String::new();
    for (i, digit) in stored.chars().enumerate() {
        if i > 0 && (stored.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Whether the limit stored as `key` is a size in bytes rather than a count.
fn is_size(key: &str) -> bool {
    format_limit_setting(key, LimitSetting::At(1 << 20)).ends_with("mib")
}
