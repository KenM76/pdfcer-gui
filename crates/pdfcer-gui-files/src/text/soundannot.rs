//! # `text::soundannot` — the words for attaching a sound to a page

use pdfcer_3d_annot::sound::{SoundConversion, SoundData};

/// The line naming the chosen recording.
#[must_use]
pub fn file_line(name: &str, bytes: u64) -> String {
    format!(
        "Recording: {name} ({})",
        pdfcer_gui_base::text::panels::byte_size(usize::try_from(bytes).unwrap_or(usize::MAX))
    )
}

/// One conversion the import made, as a clause.
#[must_use]
pub fn conversion(c: &SoundConversion) -> String {
    match c {
        SoundConversion::FloatToSigned16 { from_bits } => {
            format!("{from_bits}-bit floating-point samples became 16-bit")
        }
        SoundConversion::Resampled { from, to } => format!("resampled from {from} Hz to {to} Hz"),
        SoundConversion::Downmixed { from_channels } => {
            format!("{from_channels} channels mixed down to mono")
        }
        _ => "converted".to_owned(),
    }
}

/// The disclosure after a sound is attached to a page, naming every
/// conversion the import made.
#[must_use]
pub fn placed(
    name: &str,
    page: usize,
    sound: &SoundData,
    conversions: &[SoundConversion],
) -> String {
    let mut line = format!(
        "{name} is now stored in this PDF, on page {} ({} Hz, {} channel{}, {} bytes of sound).",
        page + 1,
        sound.rate,
        sound.channels,
        if sound.channels == 1 { "" } else { "s" },
        sound.samples.len()
    );
    if !conversions.is_empty() {
        let list: Vec<String> = conversions.iter().map(conversion).collect();
        line.push_str(&format!(" Changed on the way in: {}.", list.join("; ")));
    }
    line
}

/// The refusal when the recording cannot be imported.
#[must_use]
pub fn refused(detail: &str) -> String {
    format!("pdfcer could not use that recording, so no sound was attached: {detail}")
}

/// The refusal when the picked file cannot be read.
#[must_use]
pub fn unreadable(detail: &str) -> String {
    format!("pdfcer could not read that file, so no sound was attached: {detail}")
}

/// The picker's title.
#[must_use]
pub const fn pick_title() -> &'static str {
    "Choose a recording to attach"
}

/// The picker's filter name.
#[must_use]
pub const fn filter_wav() -> &'static str {
    "WAV recordings"
}
