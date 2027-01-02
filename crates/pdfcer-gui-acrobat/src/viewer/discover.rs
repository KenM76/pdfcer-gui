//! # `viewer::discover` — turning what the registry says into a path, and
//! deciding whether the path is an Acrobat at all
//!
//! Design and rationale: `docs/modules/pdfcer-gui-acrobat/viewer/discover.md`.

use std::path::{Path, PathBuf};

use super::Edition;

/// Which Acrobat an executable path names, or `None` if it names something
/// else.
#[must_use]
pub fn edition_of(path: &Path) -> Option<Edition> {
    let name = path.file_name()?.to_str()?;
    [Edition::Pro, Edition::Reader]
        .into_iter()
        .find(|edition| name.eq_ignore_ascii_case(edition.executable()))
}

/// Clean an `App Paths` default value into a path.
#[must_use]
pub fn executable_from_registration(raw: &str) -> Option<PathBuf> {
    let cleaned = clean(raw);
    (!cleaned.is_empty()).then(|| PathBuf::from(cleaned))
}

/// Pull the executable out of a registered `shell\open\command`.
#[must_use]
pub fn executable_from_command(raw: &str) -> Option<PathBuf> {
    let raw = raw.trim().trim_matches('\0');

    if let Some(rest) = raw.strip_prefix('"') {
        let (quoted, _) = rest.split_once('"')?;
        let quoted = quoted.trim();
        return (!quoted.is_empty()).then(|| PathBuf::from(quoted));
    }

    // Unquoted. Find the end of the first `.exe`, whatever its case.
    let lower = raw.to_ascii_lowercase();
    let end = lower.find(".exe")? + ".exe".len();
    let path = raw[..end].trim();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// Strip quotes, whitespace and stray NULs off a registry string.
fn clean(raw: &str) -> &str {
    raw.trim()
        .trim_matches('\0')
        .trim()
        .trim_matches('"')
        .trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The `.pdf` handler is filtered by file name, and this is the
    /// case that proves the filter earns its keep.**
    ///
    #[test]
    fn only_an_acrobat_executable_is_recognised_as_one() {
        assert_eq!(
            edition_of(Path::new(
                r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"
            )),
            Some(Edition::Pro)
        );
        assert_eq!(
            edition_of(Path::new(
                r"C:\Program Files (x86)\Adobe\Reader\AcroRd32.exe"
            )),
            Some(Edition::Reader)
        );
        // Case is not a distinction Windows makes about a file name, and an
        // installer that wrote `ACROBAT.EXE` has still installed Acrobat.
        assert_eq!(
            edition_of(Path::new(r"D:\Apps\ACROBAT.EXE")),
            Some(Edition::Pro)
        );

        // The one that matters.
        assert_eq!(
            edition_of(Path::new(r"C:\Program Files\PDF Studio\PDFStudio.exe")),
            None,
            "a different vendor's PDF editor must not answer to `Open in Acrobat`"
        );
        assert_eq!(edition_of(Path::new(r"C:\Windows\notepad.exe")), None);
        assert_eq!(edition_of(Path::new("")), None, "no file name, no answer");
        assert_eq!(edition_of(Path::new(r"C:\")), None);
    }

    /// **A `Program Files` path survives parsing.**
    #[test]
    fn a_command_line_yields_the_executable_and_not_its_first_word() {
        assert_eq!(
            executable_from_command(
                r#""C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe" "%1""#
            ),
            Some(PathBuf::from(
                r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"
            )),
            "the quoted form, which is what this machine actually holds"
        );
        assert_eq!(
            executable_from_command(r"C:\Program Files\Adobe\Acrobat.exe %1"),
            Some(PathBuf::from(r"C:\Program Files\Adobe\Acrobat.exe")),
            "the unquoted form: split after `.exe`, never on whitespace"
        );
        assert_eq!(
            executable_from_command(r"D:\apps\ACRORD32.EXE /A page=1 %1"),
            Some(PathBuf::from(r"D:\apps\ACRORD32.EXE")),
            "`.exe` is matched case-insensitively"
        );

        // Nothing usable is `None`, never a guess.
        assert_eq!(executable_from_command(""), None);
        assert_eq!(executable_from_command("   "), None);
        assert_eq!(executable_from_command("%1"), None, "no executable named");
        assert_eq!(
            executable_from_command(r#""" "%1""#),
            None,
            "an empty quoted path is not a location"
        );
    }

    /// An `App Paths` value is cleaned of the three things an installer may
    /// have left on it, and an empty one is refused.
    #[test]
    fn a_registration_value_is_unquoted_trimmed_and_denulled() {
        let want = PathBuf::from(r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe");
        assert_eq!(
            executable_from_registration(r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"),
            Some(want.clone())
        );
        assert_eq!(
            executable_from_registration(
                "  \"C:\\Program Files\\Adobe\\Acrobat DC\\Acrobat\\Acrobat.exe\"  \0"
            ),
            Some(want),
            "quotes, surrounding whitespace and a trailing NUL all come off"
        );
        assert_eq!(executable_from_registration(""), None);
        assert_eq!(executable_from_registration("  \0  "), None);
        assert_eq!(
            executable_from_registration("\"\""),
            None,
            "a value that is only quotes names nothing"
        );
    }
}
