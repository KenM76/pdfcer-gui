//! # `clock` — the one place this shell reads a wall clock
//!
//! A module header out of proportion to its two functions — because *"what time is it"* is a question with more wrong answers
//! than it looks, and because the crate below this one has **deliberately
//! refused to answer it**.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/clock.md`.

use std::time::{SystemTime, UNIX_EPOCH};

/// **Now, as whole seconds since the Unix epoch.** `None` on a clock before the
/// epoch, for the reason given at [`pdf_date_utc`].
#[must_use]
pub fn unix_now() -> Option<u64> {
    Some(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs())
}

/// **Now, as a PDF date string in UTC** — `D:YYYYMMDDHHmmSSZ`.
///
/// `None` if the system clock is before the Unix epoch, which is the one
/// failure this can have and is not a case to paper over: a machine whose
/// clock says 1969 would otherwise write a comment dated during the Apollo
/// programme, and **no timestamp is better than a false one**. The caller
/// omits `/M` entirely on `None`, which §12.5.6.4 permits.
///
/// # Examples
///
/// ```
/// let stamp = pdfcer_gui_base::clock::pdf_date_utc().expect("a sane clock");
/// assert!(stamp.starts_with("D:20"));
/// assert!(stamp.ends_with('Z'));
/// assert_eq!(stamp.len(), 17);
/// ```
#[must_use]
pub fn pdf_date_utc() -> Option<String> {
    unix_now().map(format_pdf_date)
}

/// **A file's modification time as a PDF date string in UTC**, or `None` when
/// the file system reports none or one before the epoch.
#[must_use]
pub fn pdf_date_of(modified: SystemTime) -> Option<String> {
    Some(format_pdf_date(
        modified.duration_since(UNIX_EPOCH).ok()?.as_secs(),
    ))
}

/// **A moment as `YYYY-MM-DD`, UTC** — the calendar date and nothing else.
///
///
/// # Why a second formatter rather than trimming [`pdf_date_utc`]
///
/// Because they answer different questions and the difference is in the
/// **type**, not the string. `pdf_date_utc` is a PDF date literal — it exists to
/// be written into a document, it carries the `D:` prefix and the `Z` suffix
/// that §7.9.4 requires, and it reads the clock itself because the only moment
/// it can mean is *now*. This one formats a moment the **caller** supplies, for
/// a human to read, and reads no clock at all.
///
/// **Date only, to the day.** The question it answers is *"is this anchor set
/// current?"* — a question about weeks and months, since AATL refreshes are not
/// a daily event — and a timestamp to the second would suggest a precision
/// about staleness that nothing here has.
///
/// Both spellings go through the same [`civil_from_days`], so the two can never
/// disagree about what day a given instant falls on.
///
/// # Examples
///
/// ```
/// assert_eq!(pdfcer_gui_base::clock::iso_date_utc(0), "1970-01-01");
/// // 2024-05-27T00:00:00Z, the date on this operator's own trust store.
/// assert_eq!(pdfcer_gui_base::clock::iso_date_utc(1_716_768_000), "2024-05-27");
/// ```
#[must_use]
pub fn iso_date_utc(unix_secs: u64) -> String {
    let (year, month, day) = civil_from_days(unix_secs / 86_400);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The pure half, so the formatting can be tested without a clock.
#[must_use]
fn format_pdf_date(unix_secs: u64) -> String {
    // Whole days since the epoch, and the seconds within today. Unsigned
    // throughout, so no floor-division subtlety: `unix_secs` is a count of
    // seconds since 1970 and cannot be negative by construction.
    let days = unix_secs / 86_400;
    let rem = unix_secs % 86_400;
    let (hour, minute, second) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (year, month, day) = civil_from_days(days);
    format!("D:{year:04}{month:02}{day:02}{hour:02}{minute:02}{second:02}Z")
}

/// Days since 1970-01-01 → `(year, month, day)`.
#[must_use]
fn civil_from_days(days_since_epoch: u64) -> (u64, u64, u64) {
    let z = days_since_epoch + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097; // day of era, 0..=146_096
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // 0..=399
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 0..=365, March-based
    let mp = (5 * doy + 2) / 153; // 0..=11, March = 0
    let d = doy - (153 * mp + 2) / 5 + 1; // 1..=31
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // March-based back to Jan = 1
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Known instants, formatted exactly.**
    #[test]
    fn known_instants_format_exactly() {
        assert_eq!(format_pdf_date(0), "D:19700101000000Z");
        // 2024-02-29T12:24:56Z — a leap day.
        //
        // The expected string here was written as `123456` and the code was
        // right: the instant is 12:24:56, not 12:34:56. Worth leaving the note
        // because it is the failure mode this test is FOR — the seconds
        // arithmetic and the calendar arithmetic are independent, and a test
        // whose expectation is derived from the same head that wrote the code
        // checks neither. These four are from an independent implementation.
        assert_eq!(format_pdf_date(1_709_209_496), "D:20240229122456Z");
        // 2024-03-01T00:00:00Z — the day after it.
        assert_eq!(format_pdf_date(1_709_251_200), "D:20240301000000Z");
        // 2100-03-01T00:00:00Z. If 2100 were treated as a leap year this
        // would come out as 2100-02-29.
        assert_eq!(format_pdf_date(4_107_542_400), "D:21000301000000Z");
    }

    /// **The string this shell writes is one the ENGINE accepts.**
    #[test]
    fn the_engine_accepts_what_this_module_writes() {
        let stamp = format_pdf_date(1_756_382_400);
        let note = pdfcer_annot::markup_note::MarkupNote::new("x").at(&stamp);
        assert!(
            note.validate().is_ok(),
            "the engine refused a date this shell would write: {stamp}"
        );
    }

    /// A live clock produces a plausible, well-shaped answer.
    #[test]
    fn the_live_clock_is_shaped_like_a_pdf_date() {
        let stamp = pdf_date_utc().expect("the system clock is after 1970");
        assert_eq!(stamp.len(), 17, "{stamp}");
        assert!(stamp.starts_with("D:20"), "{stamp}");
        assert!(stamp.ends_with('Z'), "{stamp}");
        assert!(
            stamp[2..16].bytes().all(|b| b.is_ascii_digit()),
            "every component is digits: {stamp}"
        );
    }
}
